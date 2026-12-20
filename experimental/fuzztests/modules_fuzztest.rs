// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/fuzztests/modules-fuzztest.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::v8_callbacks::{ModuleImportPhase, module_import_phase};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{
    Boolean, Int32, Integer, Name, Null, Number, Primitive, String_, String__Utf8Value, Undefined, new_string_type,
};
use crate::include::v8_promise::{Promise, Promise_Resolver};
use crate::include::v8_script::{
    Module, Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask,
    ScriptCompiler_Source,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_b957, __tree_iterator_7924, __tree_iterator_9bf2};
use crate::lib::__utility::pair::{pair_1a71, pair_cca7, pair_const_string_ExportSnapshot, pair_const_string_Global_Module};
use crate::lib::__vector::vector::{
    vector_DriverActionSpec, vector_EdgeSpec, vector_JsType, vector_Local_String_, vector_SourceModuleSpec,
    vector_StmtSpec, vector_string,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator,
    map_string_ExportSnapshot, map_string_Global_Module,
};
use crate::lib::span::span_const_Local_String_;
use crate::lib::sstream::ostringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatSink;
use crate::opaque::{__value_type_string_ExportSnapshot, __value_type_string_Global_Module};
use crate::src::api::api::Utils;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpNEImpl_T_T_425_954ef};
use crate::src::base::macros::Use;
use crate::src::base::platform::platform::Stack;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_31341;
use crate::src::objects::cell::Cell;
use crate::src::objects::hash_table::HashTableBase;
use crate::src::objects::heap_object::IsJSModuleNamespace;
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::union::internal_Union_e13b5;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl_DriverActionKind, ElementOfImpl_EdgeKind, ElementOfImpl_OpKind, ElementOfImpl_SyntheticModuleKind,
    ElementOfImpl_ThenSettleKind, ElementOfImpl_WrapperKind,
};
use crate::test_::unittests::test_utils::WithIsolateScopeMixin_7a61;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    Arbitrary_u8, ElementOf_DefaultExportKind, ElementOf_DriverActionKind, ElementOf_EdgeKind, ElementOf_OpKind,
    ElementOf_SyntheticModuleKind, ElementOf_ThenSettleKind, ElementOf_WrapperKind, InRange_u8,
    StructOf_DriverActionSpec_0600, StructOf_EdgeSpec_4b49, StructOf_ModuleGraphSpec_5663,
    StructOf_SourceModuleSpec_cd3f, StructOf_StmtSpec_cab9, StructOf_ThenExportSpec_bb3d, VectorOf_22e2, VectorOf_4e3b,
    VectorOf_910e, VectorOf_a9e5, VectorOf_b75a,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_ModuleGraphTest_a649, GoogleTestFixtureAdapter_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_DriverActionSpec_3f17, AggregateOfImpl_EdgeSpec_1_4dbe, AggregateOfImpl_ModuleGraphSpec_b23a,
    AggregateOfImpl_SourceModuleSpec_d111, AggregateOfImpl_StmtSpec_1_041e, AggregateOfImpl_ThenExportSpec_1_e32b,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase_2a4c, ContainerOfImplBase_72c1, ContainerOfImplBase_89a0, ContainerOfImplBase_db18,
    ContainerOfImplBase_eb73, SequenceContainerOfImpl_0fef, SequenceContainerOfImpl_4edc, SequenceContainerOfImpl_cccd,
    SequenceContainerOfImpl_vector_EdgeSpec_0b25, SequenceContainerOfImpl_vector_StmtSpec_3667,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixture_vtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    GetRegistrationWithFixture, Registration_168e, Registration_bda9, internal_DefaultRegistrationBase_47789,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;

/// Provide operator<< and AbslStringify for domain structs that implement
/// Print(std::ostream&), matching test/unittests/wasm/*-fuzztest.cc.
pub unsafe fn op_shl_DriverActionSpec(os: *mut ostream, t: *const DriverActionSpec) -> *mut ostream {
    DriverActionSpec::Print(t, os);
    os
}

pub unsafe fn op_shl_SourceModuleSpec(os: *mut ostream, t: *const SourceModuleSpec) -> *mut ostream {
    SourceModuleSpec::Print(t, os);
    os
}

pub unsafe fn AbslStringify_FormatSink_DriverActionSpec(sink: *mut FormatSink, t: *const DriverActionSpec) {
    rt::local!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    DriverActionSpec::Print(t, os as *mut ostream);
    {
        rt::temp!(t_1, basic_string<i8>);
        ostringstream::str__const(t_1.p(), os);
        FormatSink::Append(sink, <basic_string<i8>>::to_string_view(t_1.live()));
    }
}

pub unsafe fn AbslStringify_FormatSink_EdgeSpec(sink: *mut FormatSink, t: *const EdgeSpec) {
    rt::local!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    EdgeSpec::Print(t, os as *mut ostream);
    {
        rt::temp!(t_1, basic_string<i8>);
        ostringstream::str__const(t_1.p(), os);
        FormatSink::Append(sink, <basic_string<i8>>::to_string_view(t_1.live()));
    }
}

pub unsafe fn AbslStringify_FormatSink_ModuleGraphSpec(sink: *mut FormatSink, t: *const ModuleGraphSpec) {
    rt::local!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    ModuleGraphSpec::Print(t, os as *mut ostream);
    {
        rt::temp!(t_1, basic_string<i8>);
        ostringstream::str__const(t_1.p(), os);
        FormatSink::Append(sink, <basic_string<i8>>::to_string_view(t_1.live()));
    }
}

pub unsafe fn AbslStringify_FormatSink_SourceModuleSpec(sink: *mut FormatSink, t: *const SourceModuleSpec) {
    rt::local!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    SourceModuleSpec::Print(t, os as *mut ostream);
    {
        rt::temp!(t_1, basic_string<i8>);
        ostringstream::str__const(t_1.p(), os);
        FormatSink::Append(sink, <basic_string<i8>>::to_string_view(t_1.live()));
    }
}

pub unsafe fn AbslStringify_FormatSink_StmtSpec(sink: *mut FormatSink, t: *const StmtSpec) {
    rt::local!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    StmtSpec::Print(t, os as *mut ostream);
    {
        rt::temp!(t_1, basic_string<i8>);
        ostringstream::str__const(t_1.p(), os);
        FormatSink::Append(sink, <basic_string<i8>>::to_string_view(t_1.live()));
    }
}

pub unsafe fn AbslStringify_FormatSink_ThenExportSpec(sink: *mut FormatSink, t: *const ThenExportSpec) {
    rt::local!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    ThenExportSpec::Print(t, os as *mut ostream);
    {
        rt::temp!(t_1, basic_string<i8>);
        ostringstream::str__const(t_1.p(), os);
        FormatSink::Append(sink, <basic_string<i8>>::to_string_view(t_1.live()));
    }
}

pub type EdgeKind = u8;
pub mod edge_kind {
    pub const kStaticNamed: u8 = 0;
    pub const kStaticLet: u8 = 1;
    pub const kStaticDefault: u8 = 2;
    pub const kStaticNamespace: u8 = 3;
    pub const kStaticDefaultAndNamespace: u8 = 4;
    pub const kStaticDefaultAndNamed: u8 = 5;
    pub const kStaticEmpty: u8 = 6;
    pub const kStaticQuoted: u8 = 7;
    pub const kStaticBare: u8 = 8;
    pub const kDeferNamespace: u8 = 9;
    pub const kSourceStatic: u8 = 10;
    pub const kExportStar: u8 = 11;
    pub const kExportNamed: u8 = 12;
    pub const kExportNamespace: u8 = 13;
    pub const kExportMissing: u8 = 14;
    pub const kExportCircular: u8 = 15;
}

pub unsafe fn EdgeKindName(kind: EdgeKind) -> *const i8 {
    match kind {
        edge_kind::kStaticNamed => return c"import{val}".as_ptr(),
        edge_kind::kStaticLet => return c"import{l_val}".as_ptr(),
        edge_kind::kStaticDefault => return c"import def".as_ptr(),
        edge_kind::kStaticNamespace => return c"import*as ns".as_ptr(),
        edge_kind::kStaticDefaultAndNamespace => return c"import def,*as ns".as_ptr(),
        edge_kind::kStaticDefaultAndNamed => return c"import def,{val}".as_ptr(),
        edge_kind::kStaticEmpty => return c"import{}".as_ptr(),
        edge_kind::kStaticQuoted => return c"import{'quoted name'}".as_ptr(),
        edge_kind::kStaticBare => return c"import".as_ptr(),
        edge_kind::kDeferNamespace => return c"import defer*as ns".as_ptr(),
        edge_kind::kSourceStatic => return c"import source".as_ptr(),
        edge_kind::kExportStar => return c"export*".as_ptr(),
        edge_kind::kExportNamed => return c"export{val}".as_ptr(),
        edge_kind::kExportNamespace => return c"export*as ns".as_ptr(),
        edge_kind::kExportMissing => return c"export{missing}".as_ptr(),
        edge_kind::kExportCircular => return c"export{circular_x}".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EdgeSpec {
    pub target: u8,
    pub kind: EdgeKind,
}

impl EdgeSpec {
    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EdgeKindName((*this).kind)), c"->".as_ptr()),
            (*this).target as i32,
        );
    }
}

pub type DefaultExportKind = u8;
pub mod default_export_kind {
    pub const kFunction: u8 = 0;
    pub const kClass: u8 = 1;
    pub const kAsyncFunction: u8 = 2;
    pub const kGenerator: u8 = 3;
    pub const kIIFE: u8 = 4;
    pub const kConditionalThrowIIFE: u8 = 5;
    pub const kAliasFn: u8 = 6;
    pub const kObjectLiteral: u8 = 7;
}

pub type ExtraExportFlags = u8;
pub const kNoExtraExports: ExtraExportFlags = 0;
pub const kExtraQuotedNames: ExtraExportFlags = 1 << 0;
pub const kExtraHoistedAndClass: ExtraExportFlags = 1 << 1;
pub const kExtraAsyncAndGenerator: ExtraExportFlags = 1 << 2;
pub const kExtraLateLetAndDestructuring: ExtraExportFlags = 1 << 3;
pub const kOmitBaseValExports: ExtraExportFlags = 1 << 4;

/// Orthogonal control-flow / scope wrapper around statements in a module body.
pub type WrapperKind = u8;
pub mod wrapper_kind {
    pub const kNone: u8 = 0;
    pub const kTryCatch: u8 = 1;
    pub const kTryFinally: u8 = 2;
    pub const kTryCatchFinally: u8 = 3;
    pub const kUsing: u8 = 4;
    pub const kAwaitUsing: u8 = 5;
    pub const kMicrotask: u8 = 6;
    pub const kForAwait: u8 = 7;
    pub const kOptimizedFn: u8 = 8;
    pub const kStaticBlock: u8 = 9;
    pub const kEval: u8 = 10;
    pub const kPrepareStackTrace: u8 = 11;
    pub const kObjectProtoThen: u8 = 12;
    pub const kPromiseThenPatch: u8 = 13;
}

pub unsafe fn WrapperKindName(kind: WrapperKind) -> *const i8 {
    match kind {
        wrapper_kind::kNone => return c"bare".as_ptr(),
        wrapper_kind::kTryCatch => return c"try_catch".as_ptr(),
        wrapper_kind::kTryFinally => return c"try_finally".as_ptr(),
        wrapper_kind::kTryCatchFinally => return c"try_catch_finally".as_ptr(),
        wrapper_kind::kUsing => return c"using".as_ptr(),
        wrapper_kind::kAwaitUsing => return c"await_using".as_ptr(),
        wrapper_kind::kMicrotask => return c"microtask".as_ptr(),
        wrapper_kind::kForAwait => return c"for_await".as_ptr(),
        wrapper_kind::kOptimizedFn => return c"opt_fn".as_ptr(),
        wrapper_kind::kStaticBlock => return c"static_block".as_ptr(),
        wrapper_kind::kEval => return c"eval".as_ptr(),
        wrapper_kind::kPrepareStackTrace => return c"prepare_stack_trace".as_ptr(),
        wrapper_kind::kObjectProtoThen => return c"object_proto_then".as_ptr(),
        wrapper_kind::kPromiseThenPatch => return c"promise_then_patch".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// Orthogonal atomic operations that can be placed inside any wrapper, handler,
/// disposer, or thenable export.
pub type OpKind = u8;
pub mod op_kind {
    pub const kNop: u8 = 0;
    pub const kAwaitZero: u8 = 1;
    pub const kAwaitPromiseResolve: u8 = 2;
    pub const kAwaitPromiseReject: u8 = 3;
    pub const kAwaitPending: u8 = 4;
    pub const kAwaitResumable: u8 = 5;
    pub const kAwaitThenable: u8 = 6;
    pub const kAwaitDynamicImport: u8 = 7;
    pub const kAwaitDynamicImportDefer: u8 = 8;
    pub const kThrowError: u8 = 9;
    pub const kThrowDefaultFlag: u8 = 10;
    pub const kTerminate: u8 = 11;
    pub const kStackOverflow: u8 = 12;
    pub const kDynamicImport: u8 = 13;
    pub const kDynamicImportDefer: u8 = 14;
    pub const kDynamicImportSource: u8 = 15;
    pub const kBadDynamicImport: u8 = 16;
    pub const kNsGetVal: u8 = 17;
    pub const kNsReflectAndKeys: u8 = 18;
    pub const kNsMutateAndIntegrity: u8 = 19;
    pub const kNsSpreadAndProxy: u8 = 20;
    pub const kImportMeta: u8 = 21;
    pub const kTriggerGC: u8 = 22;
}

pub unsafe fn OpKindName(kind: OpKind) -> *const i8 {
    match kind {
        op_kind::kNop => return c"nop".as_ptr(),
        op_kind::kAwaitZero => return c"await_0".as_ptr(),
        op_kind::kAwaitPromiseResolve => return c"await_resolve".as_ptr(),
        op_kind::kAwaitPromiseReject => return c"await_reject".as_ptr(),
        op_kind::kAwaitPending => return c"await_pending".as_ptr(),
        op_kind::kAwaitResumable => return c"await_resumable".as_ptr(),
        op_kind::kAwaitThenable => return c"await_thenable".as_ptr(),
        op_kind::kAwaitDynamicImport => return c"await_import".as_ptr(),
        op_kind::kAwaitDynamicImportDefer => return c"await_import_defer".as_ptr(),
        op_kind::kThrowError => return c"throw".as_ptr(),
        op_kind::kThrowDefaultFlag => return c"throw_default_flag".as_ptr(),
        op_kind::kTerminate => return c"terminate".as_ptr(),
        op_kind::kStackOverflow => return c"stack_overflow".as_ptr(),
        op_kind::kDynamicImport => return c"import()".as_ptr(),
        op_kind::kDynamicImportDefer => return c"import.defer()".as_ptr(),
        op_kind::kDynamicImportSource => return c"import.source()".as_ptr(),
        op_kind::kBadDynamicImport => return c"bad_import()".as_ptr(),
        op_kind::kNsGetVal => return c"ns.val".as_ptr(),
        op_kind::kNsReflectAndKeys => return c"ns_keys".as_ptr(),
        op_kind::kNsMutateAndIntegrity => return c"ns_mutate".as_ptr(),
        op_kind::kNsSpreadAndProxy => return c"ns_proxy".as_ptr(),
        op_kind::kImportMeta => return c"import.meta".as_ptr(),
        op_kind::kTriggerGC => return c"gc()".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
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
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(os, WrapperKindName((*this).wrapper)),
                                    c"(".as_ptr(),
                                ),
                                OpKindName((*this).primary_op),
                            ),
                            c", ".as_ptr(),
                        ),
                        OpKindName((*this).secondary_op),
                    ),
                    c", tgt=".as_ptr(),
                ),
                (*this).target as i32,
            ),
            c")".as_ptr(),
        );
    }
}

pub type ThenSettleKind = u8;
pub mod then_settle_kind {
    pub const kNone: u8 = 0;
    pub const kResolve: u8 = 1;
    pub const kReject: u8 = 2;
    pub const kAsyncResolve: u8 = 3;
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
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        if (*this).settle == then_settle_kind::kNone {
            op_shl_char_traits_i8_i8_ptr(os, c"no_then".as_ptr());
            return;
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(os, c"then(settle=".as_ptr()),
                                (*this).settle as i32,
                            ),
                            c", op=".as_ptr(),
                        ),
                        OpKindName((*this).side_effect),
                    ),
                    c", tgt=".as_ptr(),
                ),
                (*this).target as i32,
            ),
            c")".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceModuleSpec {
    pub edges: vector_EdgeSpec,
    pub default_export: DefaultExportKind,
    pub extra_export_flags: u8,
    pub then_export: ThenExportSpec,
    pub statements: vector_StmtSpec,
}

impl rt::Destroy for SourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceModuleSpec) { SourceModuleSpec::dtor(this) }
}

impl SourceModuleSpec {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            edges: vector_EdgeSpec::__Cr_new_T_8c437(&raw mut (*p1).edges),
            default_export: (*p1).default_export,
            extra_export_flags: (*p1).extra_export_flags,
            then_export: (*p1).then_export,
            statements: vector_StmtSpec::__Cr_new_T_8c437(&raw mut (*p1).statements),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_EdgeSpec::__Cr_op_assign_T_3184f(&raw mut (*this).edges, &raw mut (*p1).edges);
        (*this).default_export = (*p1).default_export;
        (*this).extra_export_flags = (*p1).extra_export_flags;
        (*this).then_export = (*p1).then_export;
        vector_StmtSpec::__Cr_op_assign_T_3184f(&raw mut (*this).statements, &raw mut (*p1).statements);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_StmtSpec::__Cr_dtor_6810b(&raw mut (*this).statements);
        vector_EdgeSpec::__Cr_dtor_6810b(&raw mut (*this).edges);
    }

    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"Mod{edges=[".as_ptr());
        let mut i: usize = 0;
        while i < vector_EdgeSpec::size(&raw const (*this).edges) {
            if i > 0 {
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            }
            EdgeSpec::Print(vector_EdgeSpec::op_index_const(&raw const (*this).edges, i), os);
            i += 1;
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"], def=".as_ptr()),
                        (*this).default_export as i32,
                    ),
                    c", extra=".as_ptr(),
                ),
                (*this).extra_export_flags as i32,
            ),
            c", ".as_ptr(),
        );
        ThenExportSpec::Print(&raw const (*this).then_export, os);
        op_shl_char_traits_i8_i8_ptr(os, c", stmts=[".as_ptr());
        let mut i: usize = 0;
        while i < vector_StmtSpec::size(&raw const (*this).statements) {
            if i > 0 {
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            }
            StmtSpec::Print(vector_StmtSpec::op_index_const(&raw const (*this).statements, i), os);
            i += 1;
        }
        op_shl_char_traits_i8_i8_ptr(os, c"]}".as_ptr());
    }
}

pub type SyntheticModuleKind = u8;
pub mod synthetic_module_kind {
    pub const kFulfill: u8 = 0;
    pub const kThrow: u8 = 1;
    pub const kTerminate: u8 = 2;
    pub const kReentrantDeferAccess: u8 = 3;
}

pub type DriverActionKind = u8;
pub mod driver_action_kind {
    pub const kInstantiate: u8 = 0;
    pub const kEvaluate: u8 = 1;
    pub const kEvaluateForImportDefer: u8 = 2;
    pub const kEvaluateWithMicrotaskTerminate: u8 = 3;
    pub const kGetNamespaceAndAccess: u8 = 4;
    pub const kGetDeferNamespaceAndAccess: u8 = 5;
    pub const kGetDeferNamespaceAndAccessWithTerminate: u8 = 6;
    pub const kDynamicImportJS: u8 = 7;
    pub const kDynamicImportDeferJS: u8 = 8;
    pub const kDynamicImportSourceJS: u8 = 9;
    pub const kResumeTla: u8 = 10;
    pub const kDrainMicrotasks: u8 = 11;
    pub const kCheckStalledTlaAndGC: u8 = 12;
}

pub unsafe fn DriverActionKindName(kind: DriverActionKind) -> *const i8 {
    match kind {
        driver_action_kind::kInstantiate => return c"Instantiate".as_ptr(),
        driver_action_kind::kEvaluate => return c"Evaluate".as_ptr(),
        driver_action_kind::kEvaluateForImportDefer => return c"EvaluateForImportDefer".as_ptr(),
        driver_action_kind::kEvaluateWithMicrotaskTerminate => return c"EvaluateWithMicrotaskTerminate".as_ptr(),
        driver_action_kind::kGetNamespaceAndAccess => return c"GetNamespaceAndAccess".as_ptr(),
        driver_action_kind::kGetDeferNamespaceAndAccess => return c"GetDeferNamespaceAndAccess".as_ptr(),
        driver_action_kind::kGetDeferNamespaceAndAccessWithTerminate => {
            return c"GetDeferNamespaceAndAccessWithTerminate".as_ptr();
        }
        driver_action_kind::kDynamicImportJS => return c"DynamicImportJS".as_ptr(),
        driver_action_kind::kDynamicImportDeferJS => return c"DynamicImportDeferJS".as_ptr(),
        driver_action_kind::kDynamicImportSourceJS => return c"DynamicImportSourceJS".as_ptr(),
        driver_action_kind::kResumeTla => return c"ResumeTla".as_ptr(),
        driver_action_kind::kDrainMicrotasks => return c"DrainMicrotasks".as_ptr(),
        driver_action_kind::kCheckStalledTlaAndGC => return c"CheckStalledTlaAndGC".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DriverActionSpec {
    pub kind: DriverActionKind,
    pub target: u8,
}

impl DriverActionSpec {
    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, DriverActionKindName((*this).kind)),
                    c"(".as_ptr(),
                ),
                (*this).target as i32,
            ),
            c")".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphSpec {
    pub source_modules: vector_SourceModuleSpec,
    pub synthetic_modules: vector_JsType,
    pub actions: vector_DriverActionSpec,
}

impl rt::Destroy for ModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModuleGraphSpec) { ModuleGraphSpec::dtor(this) }
}

impl ModuleGraphSpec {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            source_modules: vector_SourceModuleSpec::__Cr_new_T_8c437(&raw mut (*p1).source_modules),
            synthetic_modules: vector_JsType::__Cr_new_T_8c437(&raw mut (*p1).synthetic_modules),
            actions: vector_DriverActionSpec::__Cr_new_T_8c437(&raw mut (*p1).actions),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_DriverActionSpec::__Cr_dtor_6810b(&raw mut (*this).actions);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).synthetic_modules);
        vector_SourceModuleSpec::__Cr_dtor_7d18b(&raw mut (*this).source_modules);
    }

    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"ModuleGraphSpec{\n".as_ptr());
        let mut i: usize = 0;
        while i < vector_SourceModuleSpec::size(&raw const (*this).source_modules) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_SourceModuleSpec(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"  ./m".as_ptr()), i),
                        c".mjs: ".as_ptr(),
                    ),
                    vector_SourceModuleSpec::op_index_const(&raw const (*this).source_modules, i),
                ),
                c"\n".as_ptr(),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < vector_JsType::size(&raw const (*this).synthetic_modules) {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"  ./s".as_ptr()), i),
                        c".syn: kind=".as_ptr(),
                    ),
                    *vector_JsType::op_index_const(&raw const (*this).synthetic_modules, i) as i32,
                ),
                c"\n".as_ptr(),
            );
            i += 1;
        }
        op_shl_char_traits_i8_i8_ptr(os, c"  actions: [".as_ptr());
        let mut i: usize = 0;
        while i < vector_DriverActionSpec::size(&raw const (*this).actions) {
            if i > 0 {
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            }
            op_shl_DriverActionSpec(os, vector_DriverActionSpec::op_index_const(&raw const (*this).actions, i));
            i += 1;
        }
        op_shl_char_traits_i8_i8_ptr(os, c"]\n}".as_ptr());
    }
}

/// Enable required harmony flags before TestWithIsolate initializes the Isolate
/// so Genesis registers the corresponding intrinsics on the context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithModuleFeatureFlagsMixin_Test {
    pub base: Test,
    pub save_flags_: SaveFlags,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithModuleFeatureFlagsMixin_Test_vtable {
    pub destroy: unsafe fn(*mut WithModuleFeatureFlagsMixin_Test),
    pub delete: unsafe fn(*mut WithModuleFeatureFlagsMixin_Test),
    pub SetUp: unsafe fn(*mut WithModuleFeatureFlagsMixin_Test),
    pub TearDown: unsafe fn(*mut WithModuleFeatureFlagsMixin_Test),
    pub TestBody: unsafe fn(*mut WithModuleFeatureFlagsMixin_Test),
    pub Setup: unsafe fn(*mut WithModuleFeatureFlagsMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithModuleFeatureFlagsMixin_Test_VTABLE: rt::Const<(rt::VTable<WithModuleFeatureFlagsMixin_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithModuleFeatureFlagsMixin_Test_vtable {
            destroy: WithModuleFeatureFlagsMixin_Test::dtor,
            delete: |p0| unsafe {
                WithModuleFeatureFlagsMixin_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithModuleFeatureFlagsMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const WithModuleFeatureFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::dtor(&raw mut (*this).save_flags_);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WithModuleFeatureFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::ctor(&raw mut (*this).save_flags_);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).js_defer_import_eval, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).js_source_phase_imports, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).expose_gc, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphTest {
    pub base: WithIsolateScopeMixin_7a61,
    pub allow_terminate_: bool,
    pub dynamic_import_count_: i32,
    pub module_names_: vector_string,
    pub module_map_: map_string_Global_Module,
    pub export_snapshots_: map_string_ExportSnapshot,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphTest_vtable {
    pub destroy: unsafe fn(*mut ModuleGraphTest),
    pub delete: unsafe fn(*mut ModuleGraphTest),
    pub SetUp: unsafe fn(*mut ModuleGraphTest),
    pub TearDown: unsafe fn(*mut ModuleGraphTest),
    pub TestBody: unsafe fn(*mut ModuleGraphTest),
    pub Setup: unsafe fn(*mut ModuleGraphTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleGraphTest_VTABLE: rt::Const<(rt::VTable<ModuleGraphTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ModuleGraphTest_vtable {
        destroy: ModuleGraphTest::dtor,
        delete: |p0| unsafe {
            ModuleGraphTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ModuleGraphTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_7a61::v8_ctor_2b48c(this as *mut WithIsolateScopeMixin_7a61);
        *(this as *mut *const rt::Table) = &raw const ModuleGraphTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).allow_terminate_ = false;
        (*this).dynamic_import_count_ = 0;
        (*this).module_names_ = vector_string::new();
        map_string_Global_Module::ctor(&raw mut (*this).module_map_);
        map_string_ExportSnapshot::ctor(&raw mut (*this).export_snapshots_);
        // Centipede has a default stack limit of 128kB. Lower V8's stack limit so
        // stack overflows are caught by V8's stack guard before Centipede crashes.
        Isolate::SetStackLimit(
            WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
            Stack::GetStackStart().to_usize().wrapping_sub((100 * KB) as usize),
        );
        Isolate::SetHostImportModuleDynamicallyCallback(
            WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
            Some(Self::HostImportModuleDynamicallyCallback_plain),
        );
        Isolate::SetHostImportModuleWithPhaseDynamicallyCallback(
            WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
            Some(Self::HostImportModuleWithPhaseDynamicallyCallback_plain),
        );
        Isolate::SetHostInitializeImportMetaObjectCallback(
            WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
            Some(Self::HostInitializeImportMetaObjectCallback_plain),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const ModuleGraphTest_VTABLE.0.0.slots as *const rt::Table;
        map_string_Global_Module::__Cr_clear_ffd09(&raw mut (*this).module_map_);
        if *ModuleGraphTest_active_instance_.p() == this {
            *ModuleGraphTest_active_instance_.p() = std::ptr::null_mut::<Self>();
        }
        map_string_ExportSnapshot::__Cr_dtor_10063(&raw mut (*this).export_snapshots_);
        map_string_Global_Module::__Cr_dtor_462d2(&raw mut (*this).module_map_);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).module_names_);
        WithIsolateScopeMixin_7a61::v8_dtor_7f76a(this as *mut WithIsolateScopeMixin_7a61);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphTest_ExportSnapshot {
    pub num_elements: i32,
    pub has_eval_ns: bool,
    pub has_defer_ns: bool,
}

impl ModuleGraphTest_ExportSnapshot {
    #[inline]
    pub unsafe fn finalized(self) -> bool { self.has_eval_ns || self.has_defer_ns }
}

impl ModuleGraphTest {
    pub const kMaxDynamicImportsPerIteration: i32 = 16;

    #[inline]
    pub unsafe fn TargetName(ret: *mut basic_string<i8>, this: *const Self, idx: u8) {
        if vector_string::empty(&raw const (*this).module_names_) {
            <basic_string<i8>>::ctor_0(ret, c"./m0.mjs".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            ret,
            vector_string::op_index_const(
                &raw const (*this).module_names_,
                rt::rem(idx as usize, vector_string::size(&raw const (*this).module_names_)),
            ),
        );
    }

    #[inline]
    pub unsafe fn SourceTargetName(ret: *mut basic_string<i8>, this: *const Self, idx: u8, num_source: usize) {
        if num_source == 0 {
            <basic_string<i8>>::ctor_0(ret, c"./m0.mjs".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"./m".as_ptr(), {
                to_string_usize(t_2.p(), idx as usize % num_source);
                t_2.live()
            });
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c".mjs".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn HasUnsupportedImportAttributes(isolate: *mut Isolate, import_attributes: Local<FixedArray>) -> bool {
        if import_attributes.base.base.IsEmpty()
            || FixedArray::Length(Local::<FixedArray>::op_arrow(&raw const import_attributes)) == 0
        {
            return false;
        }
        rt::local!(key, String__Utf8Value);
        String__Utf8Value::ctor(
            key,
            isolate,
            FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const import_attributes), 0)
                .v8_As_const_432_fa655::<Value>(),
        );
        let _key = rt::guard(key);
        rt::local!(val, String__Utf8Value);
        String__Utf8Value::ctor(
            val,
            isolate,
            FixedArray::Get(Local::<FixedArray>::op_arrow(&raw const import_attributes), 1)
                .v8_As_const_432_fa655::<Value>(),
        );
        let _val = rt::guard(val);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            (!String__Utf8Value::op_deref(key).is_null()
                && !op_eq_i8_char_traits_i8_allocator_i8(
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            String__Utf8Value::op_deref(key),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    c"type".as_ptr(),
                ))
                || (!String__Utf8Value::op_deref(val).is_null()
                    && !op_eq_i8_char_traits_i8_allocator_i8(
                        {
                            <basic_string<i8>>::ctor_0(
                                t_2.p(),
                                String__Utf8Value::op_deref(val),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                        c"json".as_ptr(),
                    ))
        }
    }

    #[inline]
    pub unsafe fn TerminateCallback(info: *const FunctionCallbackInfo<Value>) {
        if !(*ModuleGraphTest_active_instance_.p()).is_null()
            && (**ModuleGraphTest_active_instance_.p()).allow_terminate_
        {
            crate::src::execution::isolate::Isolate::TerminateExecution(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)
                as *mut crate::src::execution::isolate::Isolate);
        }
    }

    pub unsafe fn HostInitializeImportMetaObjectCallback_plain(p0: usize, p1: usize, p2: usize) {
        Self::HostInitializeImportMetaObjectCallback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn HostImportModuleDynamicallyCallback_plain(
        p0: usize,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: usize,
    ) -> MaybeLocal<Promise> {
        Self::HostImportModuleDynamicallyCallback(
            rt::same_bytes(p0),
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
        )
    }

    pub unsafe fn HostImportModuleWithPhaseDynamicallyCallback_plain(
        p0: usize,
        p1: usize,
        p2: usize,
        p3: usize,
        p4: ModuleImportPhase,
        p5: usize,
    ) -> MaybeLocal<Promise> {
        Self::HostImportModuleWithPhaseDynamicallyCallback(
            rt::same_bytes(p0),
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            p4,
            rt::same_bytes(p5),
        )
    }
}

pub static ModuleGraphTest_active_instance_: rt::Global<*mut ModuleGraphTest> =
    rt::Global::new(std::ptr::null_mut::<ModuleGraphTest>());

impl ModuleGraphTest {
    pub unsafe fn ResolveModuleCallback(
        context: Local<Context>,
        specifier: Local<String_>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Module> {
        let isolate = Isolate::GetCurrent();
        if (*ModuleGraphTest_active_instance_.p()).is_null() {
            Isolate::ThrowError_i8_array_ref::<19, 19>(isolate, rt::literal(b"No active instance\0"));
            return MaybeLocal::<Module>::new();
        }
        if Self::HasUnsupportedImportAttributes(isolate, import_attributes) {
            Isolate::ThrowError_i8_array_ref::<29, 29>(isolate, rt::literal(b"Unsupported import attribute\0"));
            return MaybeLocal::<Module>::new();
        }
        rt::local!(spec_utf8, String__Utf8Value);
        String__Utf8Value::ctor(spec_utf8, isolate, Local::<Value>::new_T_373::<String_>(specifier));
        let _spec_utf8 = rt::guard(spec_utf8);
        rt::local!(key, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            key,
            if !String__Utf8Value::op_deref(spec_utf8).is_null() {
                String__Utf8Value::op_deref(spec_utf8)
            } else {
                rt::EMPTY.as_ptr()
            },
            rt::zeroed!(allocator<i8>),
        );
        let _key = rt::guard(key);
        let it = map_string_Global_Module::__Cr_find_string_ref_ad113(
            &raw mut (**ModuleGraphTest_active_instance_.p()).module_map_,
            key,
        );
        if __Cr_op_eq_T_T_414b9::<
            basic_string<i8>,
            Global<Module>,
            __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
        >(
            it,
            map_string_Global_Module::end::<
                __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
            >(&raw mut (**ModuleGraphTest_active_instance_.p()).module_map_),
        ) {
            Isolate::ThrowError_i8_array_ref::<17, 17>(isolate, rt::literal(b"Module not found\0"));
            return MaybeLocal::<Module>::new();
        }
        MaybeLocal::<Module>::v8_new_T_741_65e77(PersistentBase::<Module>::Get(
            &raw mut (*__map_iterator::<__tree_iterator_9bf2>::__Cr_op_arrow_const_f7497(&raw const it)).second
                as *const PersistentBase<Module>,
            isolate,
        ))
    }

    pub unsafe fn ResolveModuleCallback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
        Self::ResolveModuleCallback(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn ResolveModuleSourceCallback(
        context: Local<Context>,
        specifier: Local<String_>,
        import_attributes: Local<FixedArray>,
        referrer: Local<Module>,
    ) -> MaybeLocal<Object> {
        let isolate = Isolate::GetCurrent();
        if (*ModuleGraphTest_active_instance_.p()).is_null()
            || Self::HasUnsupportedImportAttributes(isolate, import_attributes)
        {
            Isolate::ThrowError_i8_array_ref::<29, 29>(isolate, rt::literal(b"Unsupported import attribute\0"));
            return MaybeLocal::<Object>::new();
        }
        rt::local!(spec_utf8, String__Utf8Value);
        String__Utf8Value::ctor(spec_utf8, isolate, Local::<Value>::new_T_373::<String_>(specifier));
        let _spec_utf8 = rt::guard(spec_utf8);
        rt::local!(key, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            key,
            if !String__Utf8Value::op_deref(spec_utf8).is_null() {
                String__Utf8Value::op_deref(spec_utf8)
            } else {
                rt::EMPTY.as_ptr()
            },
            rt::zeroed!(allocator<i8>),
        );
        let _key = rt::guard(key);
        if <basic_string<i8>>::find_i8_ptr_usize_const(key, c".syn".as_ptr(), 0) != usize::MAX
            || __Cr_op_eq_T_T_414b9::<
                basic_string<i8>,
                Global<Module>,
                __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
            >(
                map_string_Global_Module::__Cr_find_string_ref_ad113(
                    &raw mut (**ModuleGraphTest_active_instance_.p()).module_map_,
                    key,
                ),
                map_string_Global_Module::end::<
                    __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
                >(&raw mut (**ModuleGraphTest_active_instance_.p()).module_map_),
            )
        {
            Isolate::ThrowException(
                isolate,
                Exception::SyntaxError(
                    String_::NewFromUtf8Literal_i8_array_ref::<27, 27>(
                        isolate,
                        rt::literal(b"Source phase not supported\0"),
                        new_string_type::kNormal,
                    ),
                    Local::<Value>::new(),
                ),
            );
            return MaybeLocal::<Object>::new();
        }
        MaybeLocal::<Object>::v8_new_T_741_65e77(Object::New(isolate))
    }

    pub unsafe fn ResolveModuleSourceCallback_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Object> {
        Self::ResolveModuleSourceCallback(
            rt::same_bytes(p0),
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
        )
    }

    pub unsafe fn HostInitializeImportMetaObjectCallback(
        context: Local<Context>,
        module: Local<Module>,
        meta: Local<Object>,
    ) {
        let isolate = Isolate::GetCurrent();
        let url_key =
            String_::NewFromUtf8Literal_i8_array_ref::<4, 4>(isolate, rt::literal(b"url\0"), new_string_type::kNormal);
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<Maybe<bool>>(&mut Object::CreateDataProperty_Local_Name(
                Local::<Object>::op_arrow(&raw const meta),
                context,
                Local::<Name>::new_T_373::<String_>(url_key),
                Module::GetResourceName(Local::<Module>::op_arrow(&raw const module)),
            ))];
    }

    pub unsafe fn ModuleResolutionSuccessCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::GetCurrentContext(isolate);
        let data = FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)
        .v8_As_const_432_fa655::<Value>()
        .v8_As_const_432_fa655::<Array>();
        let mut resolver_val = Local::<Value>::new();
        let mut ns_val = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const data) as *mut Object, context, 0),
            &raw mut resolver_val,
        ) || !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const data) as *mut Object, context, 1),
            &raw mut ns_val,
        ) {
            return;
        }
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<Maybe<bool>>(&mut Promise_Resolver::Resolve(
            Local::<Promise_Resolver>::op_arrow(&resolver_val.v8_As_const_432_fa655::<Promise_Resolver>()),
            context,
            ns_val,
        ))];
    }

    pub unsafe fn ModuleResolutionFailureCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::GetCurrentContext(isolate);
        let data = FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)
        .v8_As_const_432_fa655::<Value>()
        .v8_As_const_432_fa655::<Array>();
        let mut resolver_val = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const data) as *mut Object, context, 0),
            &raw mut resolver_val,
        ) {
            return;
        }
        let reason: Local<Value> = if FunctionCallbackInfo::<Value>::Length(info) > 0 {
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)
        } else {
            Undefined(isolate).v8_As_const_432_fa655::<Value>()
        };
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<Maybe<bool>>(&mut Promise_Resolver::Reject(
            Local::<Promise_Resolver>::op_arrow(&resolver_val.v8_As_const_432_fa655::<Promise_Resolver>()),
            context,
            reason,
        ))];
    }

    pub unsafe fn DoDynamicImportMicrotask(info: *const FunctionCallbackInfo<Value>) {
        let mut isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if (*ModuleGraphTest_active_instance_.p()).is_null() || Isolate::IsExecutionTerminating(isolate) {
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut context = Isolate::GetCurrentContext(isolate);
        let data = FunctionCallbackInfo::<Value>::DataV2::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)
        .v8_As_const_432_fa655::<Value>()
        .v8_As_const_432_fa655::<Array>();
        let mut spec_val = Local::<Value>::new();
        let mut phase_val = Local::<Value>::new();
        let mut invalid_attrs_val = Local::<Value>::new();
        let mut resolver_val = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const data) as *mut Object, context, 0),
            &raw mut spec_val,
        ) || !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const data) as *mut Object, context, 1),
            &raw mut phase_val,
        ) || !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const data) as *mut Object, context, 2),
            &raw mut invalid_attrs_val,
        ) || !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get(Local::<Array>::op_arrow(&raw const data) as *mut Object, context, 3),
            &raw mut resolver_val,
        ) {
            return;
        }
        let mut resolver = resolver_val.v8_As_const_432_fa655::<Promise_Resolver>();
        let phase = Int32::Value(Local::<Int32>::op_arrow(&phase_val.v8_As_const_432_fa655::<Int32>()));
        let invalid_attrs = Value::BooleanValue(Local::<Value>::op_arrow(&raw const invalid_attrs_val), isolate);
        if invalid_attrs {
            {
                let unused_tmp_array_for_use_macro: [Use; 1] =
                    [Use::new::<Maybe<bool>>(&mut Promise_Resolver::Reject(
                        Local::<Promise_Resolver>::op_arrow(&raw const resolver),
                        context,
                        Exception::Error(
                            String_::NewFromUtf8Literal_i8_array_ref::<29, 29>(
                                isolate,
                                rt::literal(b"Unsupported import attribute\0"),
                                new_string_type::kNormal,
                            ),
                            Local::<Value>::new(),
                        ),
                    ))];
            }
            return;
        }
        let mut i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate);
        let _try_catch = rt::guard(try_catch);
        let reject_from_try_catch = ModuleGraphTest_DoDynamicImportMicrotask_Lambda {
            isolate: &raw mut isolate,
            i_isolate: &raw mut i_isolate,
            try_catch,
            resolver: &raw mut resolver,
            context: &raw mut context,
        };
        if phase == module_import_phase::kSource {
            let mut source_obj = Local::<Object>::new();
            if !MaybeLocal::<Object>::v8_ToLocal_T_const_756_2b9e9(
                &Self::ResolveModuleSourceCallback(
                    context,
                    spec_val.v8_As_const_432_fa655::<String_>(),
                    Local::<FixedArray>::new(),
                    Local::<Module>::new(),
                ),
                &raw mut source_obj,
            ) {
                ModuleGraphTest_DoDynamicImportMicrotask_Lambda::call(&raw const reject_from_try_catch);
                return;
            }
            {
                let unused_tmp_array_for_use_macro: [Use; 1] =
                    [Use::new::<Maybe<bool>>(&mut Promise_Resolver::Resolve(
                        Local::<Promise_Resolver>::op_arrow(&raw const resolver),
                        context,
                        Local::<Value>::new_T_373::<Object>(source_obj),
                    ))];
            }
            return;
        }
        let mut root_module = Local::<Module>::new();
        if !MaybeLocal::<Module>::v8_ToLocal_T_const_756_2b9e9(
            &Self::ResolveModuleCallback(
                context,
                spec_val.v8_As_const_432_fa655::<String_>(),
                Local::<FixedArray>::new(),
                Local::<Module>::new(),
            ),
            &raw mut root_module,
        ) {
            ModuleGraphTest_DoDynamicImportMicrotask_Lambda::call(&raw const reject_from_try_catch);
            return;
        }
        if !Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
            Local::<Module>::op_arrow(&raw const root_module),
            context,
            Some(Self::ResolveModuleCallback_plain),
            Some(Self::ResolveModuleSourceCallback_plain),
        )
        .FromMaybe(&false)
        {
            ModuleGraphTest_DoDynamicImportMicrotask_Lambda::call(&raw const reject_from_try_catch);
            return;
        }
        let mut maybe_result_promise = MaybeLocal::<Promise>::new();
        if phase == module_import_phase::kEvaluation {
            maybe_result_promise = Module::Evaluate(Local::<Module>::op_arrow(&raw const root_module), context);
        } else if !Isolate::IsExecutionTerminating(isolate) {
            maybe_result_promise =
                Module::EvaluateForImportDefer(Local::<Module>::op_arrow(&raw const root_module), context);
        }
        let mut result_promise = Local::<Promise>::new();
        if !MaybeLocal::<Promise>::v8_ToLocal_T_const_756_2b9e9(
            &raw const maybe_result_promise,
            &raw mut result_promise,
        ) {
            ModuleGraphTest_DoDynamicImportMicrotask_Lambda::call(&raw const reject_from_try_catch);
            return;
        }
        let module_ns = Module::GetModuleNamespace(Local::<Module>::op_arrow(&raw const root_module), phase);
        let resolution_data = Array::New(isolate, 2);
        if Object::SetPrototype(
            Local::<Array>::op_arrow(&raw const resolution_data) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Primitive>(Null(isolate)),
        )
        .v8_IsNothing_const_179c1()
            || Object::Set(
                Local::<Array>::op_arrow(&raw const resolution_data) as *mut Object,
                context,
                0,
                Local::<Value>::new_T_373::<Promise_Resolver>(resolver),
            )
            .v8_IsNothing_const_179c1()
            || Object::Set(Local::<Array>::op_arrow(&raw const resolution_data) as *mut Object, context, 1, module_ns)
                .v8_IsNothing_const_179c1()
        {
            if Isolate::IsExecutionTerminating(isolate) {
                crate::src::execution::isolate::Isolate::TerminateExecution(i_isolate);
            }
            return;
        }
        let mut callback_success = Local::<Function>::new();
        let mut callback_failure = Local::<Function>::new();
        if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
            &Function::New(
                context,
                Some(Self::ModuleResolutionSuccessCallback),
                Local::<Data>::new_T_373::<Array>(resolution_data),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
            ),
            &raw mut callback_success,
        ) || !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
            &Function::New(
                context,
                Some(Self::ModuleResolutionFailureCallback),
                Local::<Data>::new_T_373::<Array>(resolution_data),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
            ),
            &raw mut callback_failure,
        ) || Promise::Then_Local_Function(
            Local::<Promise>::op_arrow(&raw const result_promise),
            context,
            callback_success,
            callback_failure,
        )
        .IsEmpty()
        {
            ModuleGraphTest_DoDynamicImportMicrotask_Lambda::call(&raw const reject_from_try_catch);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphTest_DoDynamicImportMicrotask_Lambda {
    pub isolate: *mut *mut Isolate,
    pub i_isolate: *mut *mut crate::src::execution::isolate::Isolate,
    pub try_catch: *mut TryCatch,
    pub resolver: *mut Local<Promise_Resolver>,
    pub context: *mut Local<Context>,
}

impl ModuleGraphTest_DoDynamicImportMicrotask_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        if Isolate::IsExecutionTerminating(*(*this).isolate) {
            crate::src::execution::isolate::Isolate::TerminateExecution(*(*this).i_isolate);
        } else if TryCatch::HasCaught((*this).try_catch) {
            let exception = TryCatch::Exception((*this).try_catch);
            TryCatch::Reset((*this).try_catch);
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<Maybe<bool>>(&mut Promise_Resolver::Reject(
                Local::<Promise_Resolver>::op_arrow((*this).resolver),
                *(*this).context,
                exception,
            ))];
        }
    }
}

impl ModuleGraphTest {
    pub unsafe fn HostImportModuleDynamicallyCallback(
        context: Local<Context>,
        host_defined_options: Local<Data>,
        resource_name: Local<Value>,
        specifier: Local<String_>,
        import_attributes: Local<FixedArray>,
    ) -> MaybeLocal<Promise> {
        Self::HostImportModuleWithPhaseDynamicallyCallback(
            context,
            host_defined_options,
            resource_name,
            specifier,
            module_import_phase::kEvaluation,
            import_attributes,
        )
    }

    pub unsafe fn HostImportModuleWithPhaseDynamicallyCallback(
        context: Local<Context>,
        host_defined_options: Local<Data>,
        resource_name: Local<Value>,
        specifier: Local<String_>,
        phase: ModuleImportPhase,
        import_attributes: Local<FixedArray>,
    ) -> MaybeLocal<Promise> {
        let isolate = Isolate::GetCurrent();
        if Isolate::IsExecutionTerminating(isolate) {
            return MaybeLocal::<Promise>::new();
        }
        let mut resolver = Local::<Promise_Resolver>::new();
        if !MaybeLocal::<Promise_Resolver>::v8_ToLocal_T_const_756_2b9e9(
            &Promise_Resolver::New(context),
            &raw mut resolver,
        ) {
            return MaybeLocal::<Promise>::new();
        }
        if (*ModuleGraphTest_active_instance_.p()).is_null() || {
            let p_1 = &raw mut (**ModuleGraphTest_active_instance_.p()).dynamic_import_count_;
            *p_1 = (*p_1).wrapping_add(1);
            *p_1
        } > Self::kMaxDynamicImportsPerIteration
        {
            {
                let unused_tmp_array_for_use_macro: [Use; 1] =
                    [Use::new::<Maybe<bool>>(&mut Promise_Resolver::Reject(
                        Local::<Promise_Resolver>::op_arrow(&raw const resolver),
                        context,
                        Exception::Error(
                            String_::NewFromUtf8Literal_i8_array_ref::<29, 29>(
                                isolate,
                                rt::literal(b"Dynamic import limit reached\0"),
                                new_string_type::kNormal,
                            ),
                            Local::<Value>::new(),
                        ),
                    ))];
            }
            return MaybeLocal::<Promise>::v8_new_T_741_65e77(Promise_Resolver::GetPromise(
                Local::<Promise_Resolver>::op_arrow(&raw const resolver),
            ));
        }
        let invalid_attrs = Self::HasUnsupportedImportAttributes(isolate, import_attributes);
        let data = Array::New(isolate, 4);
        if Object::SetPrototype(
            Local::<Array>::op_arrow(&raw const data) as *mut Object,
            context,
            Local::<Value>::new_T_373::<Primitive>(Null(isolate)),
        )
        .v8_IsNothing_const_179c1()
            || Object::Set(
                Local::<Array>::op_arrow(&raw const data) as *mut Object,
                context,
                0,
                Local::<Value>::new_T_373::<String_>(specifier),
            )
            .v8_IsNothing_const_179c1()
            || Object::Set(
                Local::<Array>::op_arrow(&raw const data) as *mut Object,
                context,
                1,
                Local::<Value>::new_T_373::<Integer>(Integer::New(isolate, phase)),
            )
            .v8_IsNothing_const_179c1()
            || Object::Set(
                Local::<Array>::op_arrow(&raw const data) as *mut Object,
                context,
                2,
                Local::<Value>::new_T_373::<Boolean>(Boolean::New(isolate, invalid_attrs)),
            )
            .v8_IsNothing_const_179c1()
            || Object::Set(
                Local::<Array>::op_arrow(&raw const data) as *mut Object,
                context,
                3,
                Local::<Value>::new_T_373::<Promise_Resolver>(resolver),
            )
            .v8_IsNothing_const_179c1()
        {
            return MaybeLocal::<Promise>::new();
        }
        let mut microtask_fn = Local::<Function>::new();
        if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
            &Function::New(
                context,
                Some(Self::DoDynamicImportMicrotask),
                Local::<Data>::new_T_373::<Array>(data),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
            ),
            &raw mut microtask_fn,
        ) {
            return MaybeLocal::<Promise>::new();
        }
        let this_2 = Context::GetMicrotaskQueue(Local::<Context>::op_arrow(&raw const context));
        MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_Local_Function(
            this_2 as *mut MicrotaskQueue,
            isolate,
            microtask_fn,
        );
        MaybeLocal::<Promise>::v8_new_T_741_65e77(Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(
            &raw const resolver,
        )))
    }

    pub unsafe fn SyntheticModuleEvaluationSteps(
        mut context: Local<Context>,
        module: Local<Module>,
    ) -> MaybeLocal<Promise> {
        let mut isolate = Isolate::GetCurrent();
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let mut kind = synthetic_module_kind::kFulfill;
        let host_options = Module::GetSyntheticModuleHostDefinedOptions(Local::<Module>::op_arrow(&raw const module));
        if !host_options.base.base.IsEmpty()
            && Data::IsValue(Local::<Data>::op_arrow(&raw const host_options))
            && Value::IsInt32(Local::<Value>::op_arrow(&host_options.v8_As_const_432_fa655::<Value>()))
        {
            kind = Int32::Value(Local::<Int32>::op_arrow(&host_options.v8_As_const_432_fa655::<Int32>()))
                as SyntheticModuleKind;
        }
        let default_name = String_::NewFromUtf8Literal_i8_array_ref::<8, 8>(
            isolate,
            rt::literal(b"default\0"),
            new_string_type::kNormal,
        );
        let val_name =
            String_::NewFromUtf8Literal_i8_array_ref::<4, 4>(isolate, rt::literal(b"val\0"), new_string_type::kNormal);
        {
            let unused_tmp_array_for_use_macro: [Use; 1] =
                [Use::new::<Maybe<bool>>(&mut Module::SetSyntheticModuleExport(
                    Local::<Module>::op_arrow(&raw const module),
                    isolate,
                    default_name,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(isolate, 42)),
                ))];
        }
        {
            let unused_tmp_array_for_use_macro: [Use; 1] =
                [Use::new::<Maybe<bool>>(&mut Module::SetSyntheticModuleExport(
                    Local::<Module>::op_arrow(&raw const module),
                    isolate,
                    val_name,
                    Local::<Value>::new_T_373::<Number>(Number::New_i32(isolate, 42)),
                ))];
        }
        let resolve_undefined = ModuleGraphTest_SyntheticModuleEvaluationSteps_Lambda {
            context: &raw mut context,
            isolate: &raw mut isolate,
        };
        match kind {
            synthetic_module_kind::kFulfill => {
                return ModuleGraphTest_SyntheticModuleEvaluationSteps_Lambda::call(&raw const resolve_undefined);
            }
            synthetic_module_kind::kThrow => {
                Isolate::ThrowException(
                    isolate,
                    Exception::Error(
                        String_::NewFromUtf8Literal_i8_array_ref::<16, 16>(
                            isolate,
                            rt::literal(b"synthetic throw\0"),
                            new_string_type::kNormal,
                        ),
                        Local::<Value>::new(),
                    ),
                );
                return MaybeLocal::<Promise>::new();
            }
            synthetic_module_kind::kTerminate => {
                if !(*ModuleGraphTest_active_instance_.p()).is_null()
                    && (**ModuleGraphTest_active_instance_.p()).allow_terminate_
                {
                    crate::src::execution::isolate::Isolate::TerminateExecution(i_isolate);
                    return MaybeLocal::<Promise>::new();
                }
                return ModuleGraphTest_SyntheticModuleEvaluationSteps_Lambda::call(&raw const resolve_undefined);
            }
            synthetic_module_kind::kReentrantDeferAccess => {
                if !(*ModuleGraphTest_active_instance_.p()).is_null() {
                    let it = map_string_Global_Module::find_i8_array_ref::<9>(
                        &raw mut (**ModuleGraphTest_active_instance_.p()).module_map_,
                        rt::literal(b"./m0.mjs\0"),
                    );
                    if __Cr_op_ne_T_T_c0603::<
                        basic_string<i8>,
                        Global<Module>,
                        __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
                    >(
                        it,
                        map_string_Global_Module::end::<
                            __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
                        >(&raw mut (**ModuleGraphTest_active_instance_.p()).module_map_),
                    ) {
                        let m0 = PersistentBase::<Module>::Get(
                            &raw mut (*__map_iterator::<__tree_iterator_9bf2>::__Cr_op_arrow_const_f7497(&raw const it))
                                .second as *const PersistentBase<Module>,
                            isolate,
                        );
                        if Module::GetStatus(Local::<Module>::op_arrow(&raw const m0)) as i32
                            >= Module::kInstantiated as i32
                            && Module::GetStatus(Local::<Module>::op_arrow(&raw const m0)) != Module::kEvaluating
                        {
                            let ns = Module::GetModuleNamespace(
                                Local::<Module>::op_arrow(&raw const m0),
                                module_import_phase::kDefer,
                            );
                            rt::local!(tc, TryCatch);
                            TryCatch::ctor(tc, isolate);
                            let _tc = rt::guard(tc);
                            {
                                let unused_tmp_array_for_use_macro: [Use; 1] =
                                    [Use::new::<MaybeLocal<Value>>(&mut Object::Get_Local_Context_Local_Value(
                                        Local::<Object>::op_arrow(&ns.v8_As_const_432_fa655::<Object>()),
                                        context,
                                        Local::<Value>::new_T_373::<String_>(val_name),
                                    ))];
                            }
                            if Isolate::IsExecutionTerminating(isolate) {
                                crate::src::execution::isolate::Isolate::TerminateExecution(i_isolate);
                                return MaybeLocal::<Promise>::new();
                            }
                        }
                    }
                }
                return ModuleGraphTest_SyntheticModuleEvaluationSteps_Lambda::call(&raw const resolve_undefined);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SyntheticModuleEvaluationSteps_plain(p0: usize, p1: usize) -> MaybeLocal<Promise> {
        Self::SyntheticModuleEvaluationSteps(rt::same_bytes(p0), rt::same_bytes(p1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphTest_SyntheticModuleEvaluationSteps_Lambda {
    pub context: *mut Local<Context>,
    pub isolate: *mut *mut Isolate,
}

impl ModuleGraphTest_SyntheticModuleEvaluationSteps_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> MaybeLocal<Promise> {
        let mut resolver = Local::<Promise_Resolver>::new();
        if !MaybeLocal::<Promise_Resolver>::v8_ToLocal_T_const_756_2b9e9(
            &Promise_Resolver::New(*(*this).context),
            &raw mut resolver,
        ) {
            return MaybeLocal::<Promise>::new();
        }
        {
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<Maybe<bool>>(&mut Promise_Resolver::Resolve(
                Local::<Promise_Resolver>::op_arrow(&raw const resolver),
                *(*this).context,
                Local::<Value>::new_T_373::<Primitive>(Undefined(*(*this).isolate)),
            ))];
        }
        MaybeLocal::<Promise>::v8_new_T_741_65e77(Promise_Resolver::GetPromise(Local::<Promise_Resolver>::op_arrow(
            &raw const resolver,
        )))
    }
}

impl ModuleGraphTest {
    pub unsafe fn EmitOp(
        ret: *mut basic_string<i8>,
        this: *const Self,
        op: OpKind,
        mod_idx: usize,
        stmt_id: usize,
        target: u8,
        ns_vars: *const vector_string,
        mut allow_await: bool,
    ) {
        let mut tgt = rt::room!(basic_string<i8>);
        Self::TargetName(&raw mut tgt, this, target);
        let _tgt = rt::guard(&raw mut tgt);
        let mut ns = rt::room!(basic_string<i8>);
        if vector_string::empty(ns_vars) {
            <basic_string<i8>>::ctor_0(&raw mut ns, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        } else {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                &raw mut ns,
                vector_string::op_index_const(ns_vars, rt::rem(target as usize, vector_string::size(ns_vars))),
            );
        }
        let _ns = rt::guard(&raw mut ns);
        // Helper to emit an expression with `await` when in an async/top-level
        // context, or as a detached promise reaction in a synchronous context.
        let maybe_await = ModuleGraphTest_EmitOp_Lambda { allow_await: &raw mut allow_await };
        match op {
            op_kind::kNop => {
                <basic_string<i8>>::ctor_0(ret, c";".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            op_kind::kAwaitZero => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    if allow_await { c"await 0;".as_ptr() } else { c"Promise.resolve(0);".as_ptr() },
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            op_kind::kAwaitPromiseResolve => {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_1.p(), c"Promise.resolve(1)".as_ptr(), rt::zeroed!(allocator<i8>));
                    ModuleGraphTest_EmitOp_Lambda::call(ret, &raw const maybe_await, t_1.live());
                }
                return;
            }
            op_kind::kAwaitPromiseReject => {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_2.p(),
                        c"Promise.reject(new Error('reject'))".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    ModuleGraphTest_EmitOp_Lambda::call(ret, &raw const maybe_await, t_2.live());
                }
                return;
            }
            op_kind::kAwaitPending => {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_3.p(), c"new Promise(() => {})".as_ptr(), rt::zeroed!(allocator<i8>));
                    ModuleGraphTest_EmitOp_Lambda::call(ret, &raw const maybe_await, t_3.live());
                }
                return;
            }
            op_kind::kAwaitResumable => {
                {
                    rt::temp!(t_4, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_4.p(),
                        c"new Promise(r => { (globalThis.__resumables ??= []).push(r); })".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    ModuleGraphTest_EmitOp_Lambda::call(ret, &raw const maybe_await, t_4.live());
                }
                return;
            }
            op_kind::kAwaitThenable => {
                {
                    rt::temp!(t_5, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_5.p(),
                        c"({ then(r) { terminate(); r(1); } })".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    ModuleGraphTest_EmitOp_Lambda::call(ret, &raw const maybe_await, t_5.live());
                }
                return;
            }
            op_kind::kAwaitDynamicImport => {
                {
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_6.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(t_7.p(), c"import('".as_ptr(), &raw const tgt);
                            t_7.live()
                        },
                        c"')".as_ptr(),
                    );
                    ModuleGraphTest_EmitOp_Lambda::call(ret, &raw const maybe_await, t_6.live());
                }
                return;
            }
            op_kind::kAwaitDynamicImportDefer => {
                if allow_await {
                    {
                        rt::temp!(t_8, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_8.p(),
                            c"{ const d = await import.defer('".as_ptr(),
                            &raw const tgt,
                        );
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            ret,
                            t_8.live(),
                            c"'); d.then; d.val; }".as_ptr(),
                        );
                    }
                    return;
                }
                {
                    rt::temp!(t_9, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8(t_9.p(), c"import.defer('".as_ptr(), &raw const tgt);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        ret,
                        t_9.live(),
                        c"').then(d => { try { d.val; } catch (e) {} }, e => {});".as_ptr(),
                    );
                }
                return;
            }
            op_kind::kThrowError => {
                {
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_10.p(), c"throw new Error('boom_m".as_ptr(), {
                        to_string_usize(t_11.p(), mod_idx);
                        t_11.live()
                    });
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_10.live(), c"');".as_ptr());
                }
                return;
            }
            op_kind::kThrowDefaultFlag => {
                {
                    rt::temp!(t_12, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_12.p(),
                        c"globalThis.__throwDef = 1; ".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        ret,
                        t_12.live(),
                        if allow_await { c"await 0;".as_ptr() } else { rt::EMPTY.as_ptr() },
                    );
                }
                return;
            }
            op_kind::kTerminate => {
                <basic_string<i8>>::ctor_0(ret, c"terminate();".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            op_kind::kStackOverflow => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"(function overflow(a) { return overflow(a + 1); })(0);".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            op_kind::kDynamicImport => {
                {
                    rt::temp!(t_13, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8(t_13.p(), c"import('".as_ptr(), &raw const tgt);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        ret,
                        t_13.live(),
                        c"').then(x => x.val, e => {});".as_ptr(),
                    );
                }
                return;
            }
            op_kind::kDynamicImportDefer => {
                {
                    rt::temp!(t_14, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8(t_14.p(), c"import.defer('".as_ptr(), &raw const tgt);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        ret,
                        t_14.live(),
                        c"').then(x => { try { x.val; } catch (e) {} }, e => {});".as_ptr(),
                    );
                }
                return;
            }
            op_kind::kDynamicImportSource => {
                {
                    rt::temp!(t_15, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8(t_15.p(), c"import.source('".as_ptr(), &raw const tgt);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        ret,
                        t_15.live(),
                        c"').then(() => {}, e => {});".as_ptr(),
                    );
                }
                return;
            }
            op_kind::kBadDynamicImport => {
                {
                    rt::temp!(t_16, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_16.p(),
                        c"import({ toString() { throw new Error('spec'); } }).then(() => {}, e => {}); import('"
                            .as_ptr(),
                        &raw const tgt,
                    );
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_16.live(), c"', { with: { unsupported: 'x' } }).then(() => {}, e => {}); import('./does_not_exist.mjs').then(() => {}, e => {});".as_ptr());
                }
                return;
            }
            op_kind::kNsGetVal => {
                if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const ns) {
                    <basic_string<i8>>::ctor_0(ret, c";".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                {
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_22, basic_string<i8>);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_17.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_18.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_19.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_20.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8(t_21.p(), c"if (typeof globalThis.__accessNs === 'function') globalThis.__accessNs(".as_ptr(), &raw const ns);
                                                    t_21.live()
                                                },
                                                c", 'mod".as_ptr(),
                                            );
                                            t_20.live()
                                        },
                                        {
                                            to_string_usize(t_22.p(), mod_idx);
                                            t_22.live()
                                        },
                                    );
                                    t_19.live()
                                },
                                c"_".as_ptr(),
                            );
                            t_18.live()
                        },
                        &raw const ns,
                    );
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_17.live(), c"');".as_ptr());
                }
                return;
            }
            op_kind::kNsReflectAndKeys => {
                if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const ns) {
                    <basic_string<i8>>::ctor_0(ret, c";".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                {
                    rt::temp!(t_37, basic_string<i8>);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, basic_string<i8>);
                    rt::temp!(t_34, basic_string<i8>);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, basic_string<i8>);
                    rt::temp!(t_30, basic_string<i8>);
                    rt::temp!(t_29, basic_string<i8>);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, basic_string<i8>);
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_23.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_24.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_25.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_26.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                        t_27.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_28.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_29.p(), {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_30.p(), {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_31.p(), {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_32.p(), {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_33.p(), {
                                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_34.p(), {
                                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_35.p(), {
                                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_36.p(), {
                                                                            op_add_i8_char_traits_i8_allocator_i8(t_37.p(), c"Object.keys(".as_ptr(), &raw const ns);
                                                                            t_37.live()
                                                                        }, c"); for (const k of Reflect.ownKeys(".as_ptr());
                                                                        t_36.live()
                                                                    }, &raw const ns);
                                                                    t_35.live()
                                                                }, c")) { try { ".as_ptr());
                                                                t_34.live()
                                                            }, &raw const ns);
                                                            t_33.live()
                                                        }, c"[k]; } catch (e) {} try { Object.getOwnPropertyDescriptor(".as_ptr());
                                                        t_32.live()
                                                    }, &raw const ns);
                                                    t_31.live()
                                                }, c", k); } catch (e) {} } Reflect.getOwnPropertyDescriptor(".as_ptr());
                                                t_30.live()
                                            }, &raw const ns);
                                            t_29.live()
                                        }, c", 'val'); Reflect.getOwnPropertyDescriptor(".as_ptr());
                                                            t_28.live()
                                                        },
                                                        &raw const ns,
                                                    );
                                                    t_27.live()
                                                },
                                                c", 'then'); Reflect.getOwnPropertyDescriptor(".as_ptr(),
                                            );
                                            t_26.live()
                                        },
                                        &raw const ns,
                                    );
                                    t_25.live()
                                },
                                c", Symbol.toStringTag); for (const k in ".as_ptr(),
                            );
                            t_24.live()
                        },
                        &raw const ns,
                    );
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        ret,
                        t_23.live(),
                        c") break;".as_ptr(),
                    );
                }
                return;
            }
            op_kind::kNsMutateAndIntegrity => {
                if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const ns) {
                    <basic_string<i8>>::ctor_0(ret, c";".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                {
                    rt::temp!(t_56, basic_string<i8>);
                    rt::temp!(t_55, basic_string<i8>);
                    rt::temp!(t_54, basic_string<i8>);
                    rt::temp!(t_53, basic_string<i8>);
                    rt::temp!(t_52, basic_string<i8>);
                    rt::temp!(t_51, basic_string<i8>);
                    rt::temp!(t_50, basic_string<i8>);
                    rt::temp!(t_49, basic_string<i8>);
                    rt::temp!(t_48, basic_string<i8>);
                    rt::temp!(t_47, basic_string<i8>);
                    rt::temp!(t_46, basic_string<i8>);
                    rt::temp!(t_45, basic_string<i8>);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, basic_string<i8>);
                    rt::temp!(t_42, basic_string<i8>);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, basic_string<i8>);
                    rt::temp!(t_38, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_38.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_39.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_40.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_41.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                        t_42.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_43.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_44.p(), {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_45.p(), {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_46.p(), {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_47.p(), {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_48.p(), {
                                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_49.p(), {
                                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_50.p(), {
                                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_51.p(), {
                                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_52.p(), {
                                                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_53.p(), {
                                                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_54.p(), {
                                                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_55.p(), {
                                                                                            op_add_i8_char_traits_i8_allocator_i8(t_56.p(), c"try { Object.defineProperty(".as_ptr(), &raw const ns);
                                                                                            t_56.live()
                                                                                        }, c", 'val', { value: ".as_ptr());
                                                                                        t_55.live()
                                                                                    }, &raw const ns);
                                                                                    t_54.live()
                                                                                }, c".val }); } catch (e) {} try { Object.defineProperty(".as_ptr());
                                                                                t_53.live()
                                                                            }, &raw const ns);
                                                                            t_52.live()
                                                                        }, c", 'val', { value: -1 }); } catch (e) {} try { delete ".as_ptr());
                                                                        t_51.live()
                                                                    }, &raw const ns);
                                                                    t_50.live()
                                                                }, c".val; delete ".as_ptr());
                                                                t_49.live()
                                                            }, &raw const ns);
                                                            t_48.live()
                                                        }, c".nope; Reflect.set(".as_ptr());
                                                        t_47.live()
                                                    }, &raw const ns);
                                                    t_46.live()
                                                }, c", 'val', 1); } catch (e) {} try { Object.preventExtensions(".as_ptr());
                                                t_45.live()
                                            }, &raw const ns);
                                            t_44.live()
                                        }, c"); Object.isFrozen(".as_ptr());
                                                            t_43.live()
                                                        },
                                                        &raw const ns,
                                                    );
                                                    t_42.live()
                                                },
                                                c"); Object.isSealed(".as_ptr(),
                                            );
                                            t_41.live()
                                        },
                                        &raw const ns,
                                    );
                                    t_40.live()
                                },
                                c"); Object.setPrototypeOf(".as_ptr(),
                            );
                            t_39.live()
                        },
                        &raw const ns,
                    );
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        ret,
                        t_38.live(),
                        c", null); } catch (e) {}".as_ptr(),
                    );
                }
                return;
            }
            op_kind::kNsSpreadAndProxy => {
                if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const ns) {
                    <basic_string<i8>>::ctor_0(ret, c";".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
                {
                    rt::temp!(t_67, basic_string<i8>);
                    rt::temp!(t_66, basic_string<i8>);
                    rt::temp!(t_65, basic_string<i8>);
                    rt::temp!(t_64, basic_string<i8>);
                    rt::temp!(t_63, basic_string<i8>);
                    rt::temp!(t_62, basic_string<i8>);
                    rt::temp!(t_61, basic_string<i8>);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, basic_string<i8>);
                    rt::temp!(t_58, basic_string<i8>);
                    rt::temp!(t_57, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_57.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_58.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_59.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_60.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                        t_61.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_62.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_63.p(), {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_64.p(), {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_65.p(), {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_66.p(), {
                                                            op_add_i8_char_traits_i8_allocator_i8(t_67.p(), c"try { JSON.stringify(".as_ptr(), &raw const ns);
                                                            t_67.live()
                                                        }, c"); ({ ...".as_ptr());
                                                        t_66.live()
                                                    }, &raw const ns);
                                                    t_65.live()
                                                }, c" }); new Proxy(".as_ptr());
                                                t_64.live()
                                            }, &raw const ns);
                                            t_63.live()
                                        }, c", { get: (t, k) => Reflect.get(t, k) }).val; 'then' in ".as_ptr());
                                                            t_62.live()
                                                        },
                                                        &raw const ns,
                                                    );
                                                    t_61.live()
                                                },
                                                c"; 'val' in ".as_ptr(),
                                            );
                                            t_60.live()
                                        },
                                        &raw const ns,
                                    );
                                    t_59.live()
                                },
                                c"; ".as_ptr(),
                            );
                            t_58.live()
                        },
                        &raw const ns,
                    );
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        ret,
                        t_57.live(),
                        c"[Symbol.toStringTag]; } catch (e) {}".as_ptr(),
                    );
                }
                return;
            }
            op_kind::kImportMeta => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"import.meta.url; Object.keys(import.meta); import.meta.x = 1;".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            op_kind::kTriggerGC => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    c"if (typeof gc === 'function') gc();".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphTest_EmitOp_Lambda {
    pub allow_await: *mut bool,
}

impl ModuleGraphTest_EmitOp_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, promise_expr: *const basic_string<i8>) {
        if *(*this).allow_await {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"await ".as_ptr(), promise_expr);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c";".as_ptr());
            }
            return;
        }
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
            ret,
            promise_expr,
            c".then(() => {}, e => {});".as_ptr(),
        );
    }
}

impl ModuleGraphTest {
    pub unsafe fn EmitStmt(
        ret: *mut basic_string<i8>,
        this: *const Self,
        stmt: *const StmtSpec,
        mod_idx: usize,
        stmt_id: usize,
        ns_vars: *const vector_string,
    ) {
        rt::local!(out, ostringstream);
        ostringstream::ctor(out);
        let _out = rt::guard(out);
        match (*stmt).wrapper {
            wrapper_kind::kNone => {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    Self::EmitOp(
                        t_1.p(),
                        this,
                        (*stmt).primary_op,
                        mod_idx,
                        stmt_id,
                        (*stmt).target,
                        ns_vars,
                        /* allow_await= */ true,
                    );
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(out as *mut ostream, t_1.live()),
                        c"\n".as_ptr(),
                    );
                }
            }
            wrapper_kind::kTryCatch => {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"try { ".as_ptr()),
                                    {
                                        Self::EmitOp(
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
                                c" } catch (e) { ".as_ptr(),
                            ),
                            {
                                Self::EmitOp(
                                    t_3.p(),
                                    this,
                                    (*stmt).secondary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_3.live()
                            },
                        ),
                        c" }\n".as_ptr(),
                    );
                }
            }
            wrapper_kind::kTryFinally => {
                {
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"try { ".as_ptr()),
                                    {
                                        Self::EmitOp(
                                            t_4.p(),
                                            this,
                                            (*stmt).primary_op,
                                            mod_idx,
                                            stmt_id,
                                            (*stmt).target,
                                            ns_vars,
                                            /* allow_await= */ true,
                                        );
                                        t_4.live()
                                    },
                                ),
                                c" } finally { ".as_ptr(),
                            ),
                            {
                                Self::EmitOp(
                                    t_5.p(),
                                    this,
                                    (*stmt).secondary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_5.live()
                            },
                        ),
                        c" }\n".as_ptr(),
                    );
                }
            }
            wrapper_kind::kTryCatchFinally => {
                {
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"try { ".as_ptr()),
                                    {
                                        Self::EmitOp(
                                            t_6.p(),
                                            this,
                                            (*stmt).primary_op,
                                            mod_idx,
                                            stmt_id,
                                            (*stmt).target,
                                            ns_vars,
                                            /* allow_await= */ true,
                                        );
                                        t_6.live()
                                    },
                                ),
                                c" } catch (e) {} finally { ".as_ptr(),
                            ),
                            {
                                Self::EmitOp(
                                    t_7.p(),
                                    this,
                                    (*stmt).secondary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_7.live()
                            },
                        ),
                        c" }\n".as_ptr(),
                    );
                }
            }
            wrapper_kind::kUsing => {
                {
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_usize(
                                            op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"{ using u_".as_ptr()),
                                            stmt_id,
                                        ),
                                        c" = { [Symbol.dispose]() { ".as_ptr(),
                                    ),
                                    {
                                        Self::EmitOp(
                                            t_8.p(),
                                            this,
                                            (*stmt).secondary_op,
                                            mod_idx,
                                            stmt_id,
                                            (*stmt).target,
                                            ns_vars,
                                            /* allow_await= */ false,
                                        );
                                        t_8.live()
                                    },
                                ),
                                c" } }; ".as_ptr(),
                            ),
                            {
                                Self::EmitOp(
                                    t_9.p(),
                                    this,
                                    (*stmt).primary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_9.live()
                            },
                        ),
                        c" }\n".as_ptr(),
                    );
                }
            }
            wrapper_kind::kAwaitUsing => {
                {
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_11, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_usize(
                                            op_shl_char_traits_i8_i8_ptr(
                                                out as *mut ostream,
                                                c"{ await using u_".as_ptr(),
                                            ),
                                            stmt_id,
                                        ),
                                        c" = { async [Symbol.asyncDispose]() { ".as_ptr(),
                                    ),
                                    {
                                        Self::EmitOp(
                                            t_10.p(),
                                            this,
                                            (*stmt).secondary_op,
                                            mod_idx,
                                            stmt_id,
                                            (*stmt).target,
                                            ns_vars,
                                            /* allow_await= */ true,
                                        );
                                        t_10.live()
                                    },
                                ),
                                c" } }; ".as_ptr(),
                            ),
                            {
                                Self::EmitOp(
                                    t_11.p(),
                                    this,
                                    (*stmt).primary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_11.live()
                            },
                        ),
                        c" }\n".as_ptr(),
                    );
                }
            }
            wrapper_kind::kMicrotask => {
                {
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_13, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        out as *mut ostream,
                                        c"Promise.resolve().then(async () => { ".as_ptr(),
                                    ),
                                    {
                                        Self::EmitOp(
                                            t_12.p(),
                                            this,
                                            (*stmt).primary_op,
                                            mod_idx,
                                            stmt_id,
                                            (*stmt).target,
                                            ns_vars,
                                            /* allow_await= */ true,
                                        );
                                        t_12.live()
                                    },
                                ),
                                c" }); ".as_ptr(),
                            ),
                            {
                                Self::EmitOp(
                                    t_13.p(),
                                    this,
                                    (*stmt).secondary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_13.live()
                            },
                        ),
                        c"\n".as_ptr(),
                    );
                }
            }
            wrapper_kind::kForAwait => {
                {
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_15, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        out as *mut ostream,
                                        c"for await (const x of (async function* () { yield 1; ".as_ptr(),
                                    ),
                                    {
                                        Self::EmitOp(
                                            t_14.p(),
                                            this,
                                            (*stmt).primary_op,
                                            mod_idx,
                                            stmt_id,
                                            (*stmt).target,
                                            ns_vars,
                                            /* allow_await= */ true,
                                        );
                                        t_14.live()
                                    },
                                ),
                                c" })()) { ".as_ptr(),
                            ),
                            {
                                Self::EmitOp(
                                    t_15.p(),
                                    this,
                                    (*stmt).secondary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_15.live()
                            },
                        ),
                        c" }\n".as_ptr(),
                    );
                }
            }
            wrapper_kind::kOptimizedFn => {
                let mut fn_ = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_19, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_16.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_17.p(), c"opt_m".as_ptr(), {
                                to_string_usize(t_18.p(), mod_idx);
                                t_18.live()
                            });
                            t_17.live()
                        },
                        c"_".as_ptr(),
                    );
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(&raw mut fn_, t_16.live(), {
                        to_string_usize(t_19.p(), stmt_id);
                        t_19.live()
                    });
                }
                let _fn = rt::guard(&raw mut fn_);
                {
                    rt::temp!(t_20, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"function ".as_ptr()), &raw const fn_), c"() { try { ".as_ptr()), {
                        Self::EmitOp(t_20.p(), this, (*stmt).primary_op, mod_idx, stmt_id, (*stmt).target, ns_vars, /* allow_await= */ false);
                        t_20.live()
                    }), c" } catch (e) { return e; } } %PrepareFunctionForOptimization(".as_ptr()), &raw const fn_), c"); ".as_ptr()), &raw const fn_), c"(); ".as_ptr()), &raw const fn_), c"(); %OptimizeFunctionOnNextCall(".as_ptr()), &raw const fn_), c"); ".as_ptr()), &raw const fn_), c"();\n".as_ptr());
                }
            }
            wrapper_kind::kStaticBlock => {
                {
                    rt::temp!(t_21, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"class C_".as_ptr()),
                                    stmt_id,
                                ),
                                c" { static { ".as_ptr(),
                            ),
                            {
                                Self::EmitOp(
                                    t_21.p(),
                                    this,
                                    (*stmt).primary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ false,
                                );
                                t_21.live()
                            },
                        ),
                        c" } }\n".as_ptr(),
                    );
                }
            }
            wrapper_kind::kEval => {
                let mut tgt = rt::room!(basic_string<i8>);
                Self::TargetName(&raw mut tgt, this, (*stmt).target);
                let _tgt = rt::guard(&raw mut tgt);
                {
                    rt::temp!(t_22, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"(0, eval)(\"import('".as_ptr()),
                                    &raw const tgt,
                                ),
                                c"').then(m => m.val, e => {})\"); try { eval(\"import.meta\"); } catch (e) {} "
                                    .as_ptr(),
                            ),
                            {
                                Self::EmitOp(
                                    t_22.p(),
                                    this,
                                    (*stmt).primary_op,
                                    mod_idx,
                                    stmt_id,
                                    (*stmt).target,
                                    ns_vars,
                                    /* allow_await= */ true,
                                );
                                t_22.live()
                            },
                        ),
                        c"\n".as_ptr(),
                    );
                }
            }
            wrapper_kind::kPrepareStackTrace => {
                {
                    rt::temp!(t_23, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"{ Error.prepareStackTrace = (e, s) => { if (!globalThis.__pst) { globalThis.__pst = 1; try { ".as_ptr()), {
                        Self::EmitOp(t_23.p(), this, (*stmt).primary_op, mod_idx, stmt_id, (*stmt).target, ns_vars, /* allow_await= */ false);
                        t_23.live()
                    }), c" } catch (e) {} finally { globalThis.__pst = 0; } } return s.length; }; try { new Error('x').stack; } finally { delete Error.prepareStackTrace; } }\n".as_ptr());
                }
            }
            wrapper_kind::kObjectProtoThen => {
                {
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_25, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"try { Object.defineProperty(Object.prototype, 'then', { configurable: true, get() { delete Object.prototype.then; try { ".as_ptr()), {
                        Self::EmitOp(t_24.p(), this, (*stmt).primary_op, mod_idx, stmt_id, (*stmt).target, ns_vars, /* allow_await= */ false);
                        t_24.live()
                    }), c" } catch (e) {} return undefined; } }); await {}; ".as_ptr()), {
                        Self::EmitOp(t_25.p(), this, (*stmt).secondary_op, mod_idx, stmt_id, (*stmt).target, ns_vars, /* allow_await= */ true);
                        t_25.live()
                    }), c" } finally { delete Object.prototype.then; }\n".as_ptr());
                }
            }
            wrapper_kind::kPromiseThenPatch => {
                {
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_27, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"{ const __origThen = Promise.prototype.then; try { Promise.prototype.then = function(a, b) { Promise.prototype.then = __origThen; try { ".as_ptr()), {
                        Self::EmitOp(t_26.p(), this, (*stmt).primary_op, mod_idx, stmt_id, (*stmt).target, ns_vars, /* allow_await= */ false);
                        t_26.live()
                    }), c" } catch (e) {} return __origThen.call(this, a, b); }; ".as_ptr()), {
                        Self::EmitOp(t_27.p(), this, (*stmt).secondary_op, mod_idx, stmt_id, (*stmt).target, ns_vars, /* allow_await= */ true);
                        t_27.live()
                    }), c" } finally { Promise.prototype.then = __origThen; } }\n".as_ptr());
                }
            }
            _ => {}
        }
        ostringstream::str__const(ret, out);
    }

    pub unsafe fn BuildModuleSource(
        ret: *mut basic_string<i8>,
        this: *const Self,
        mod_idx: usize,
        m: *const SourceModuleSpec,
        num_source: usize,
    ) {
        rt::local!(head, ostringstream);
        ostringstream::ctor(head);
        let _head = rt::guard(head);
        rt::local!(body, ostringstream);
        ostringstream::ctor(body);
        let _body = rt::guard(body);
        let mut ns_vars = vector_string::new();
        let _ns_vars = rt::guard(&raw mut ns_vars);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export const m".as_ptr()),
                        mod_idx,
                    ),
                    c"_val = ".as_ptr(),
                ),
                mod_idx.wrapping_add(1),
            ),
            c";\n".as_ptr(),
        );
        if ((*m).extra_export_flags & kOmitBaseValExports) != 0 {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"const val = ".as_ptr()),
                    mod_idx.wrapping_add(1),
                ),
                c";\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"let l_val = ".as_ptr()),
                    mod_idx.wrapping_add(10),
                ),
                c";\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"function fn() { return l_val; }\n".as_ptr());
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export * from '".as_ptr()),
                        {
                            Self::SourceTargetName(t_1.p(), this, mod_idx.wrapping_add(1) as u8, num_source);
                            t_1.live()
                        },
                    ),
                    c"';\n".as_ptr(),
                );
            }
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export const val = ".as_ptr()),
                    mod_idx.wrapping_add(1),
                ),
                c";\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export let l_val = ".as_ptr()),
                    mod_idx.wrapping_add(10),
                ),
                c";\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export function fn() { return l_val; }\n".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                head as *mut ostream,
                c"export { val as \"quoted name\", l_val as \"another one\" };\n".as_ptr(),
            );
        }
        // Edges (must be generated first so ns_vars is populated for
        // then/statements).
        let mut eid: usize = 0;
        let mut has_circular_export = false;
        for edge in rt::each(
            vector_EdgeSpec::begin_const(&raw const (*m).edges).__i_,
            vector_EdgeSpec::end_const(&raw const (*m).edges).__i_,
        ) {
            eid = eid.wrapping_add(1);
            let mut dst = rt::room!(basic_string<i8>);
            Self::TargetName(&raw mut dst, this, (*edge).target);
            let _dst = rt::guard(&raw mut dst);
            let is_synthetic =
                <basic_string<i8>>::find_i8_ptr_usize_const(&raw const dst, c".syn".as_ptr(), 0) != usize::MAX;
            match (*edge).kind {
                edge_kind::kStaticNamed => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(
                                        head as *mut ostream,
                                        c"import { val as val_".as_ptr(),
                                    ),
                                    eid,
                                ),
                                c" } from '".as_ptr(),
                            ),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(body as *mut ostream, c"try { val_".as_ptr()),
                            eid,
                        ),
                        c"; } catch (e) {}\n".as_ptr(),
                    );
                }
                edge_kind::kStaticLet => {
                    if is_synthetic {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            head as *mut ostream,
                                            c"import { val as lv_".as_ptr(),
                                        ),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                    } else {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            head as *mut ostream,
                                            c"import { l_val as lv_".as_ptr(),
                                        ),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                    }
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(body as *mut ostream, c"try { lv_".as_ptr()),
                            eid,
                        ),
                        c"; } catch (e) {}\n".as_ptr(),
                    );
                }
                edge_kind::kStaticDefault => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"import def_".as_ptr()),
                                    eid,
                                ),
                                c" from '".as_ptr(),
                            ),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_usize(
                                            op_shl_char_traits_i8_i8_ptr(
                                                body as *mut ostream,
                                                c"try { typeof def_".as_ptr(),
                                            ),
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
                edge_kind::kStaticNamespace => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"import * as ns_".as_ptr()),
                                    eid,
                                ),
                                c" from '".as_ptr(),
                            ),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                    {
                        rt::temp!(t_3, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"ns_".as_ptr(), {
                            to_string_usize(t_3.p(), eid);
                            t_3.live()
                        });
                        vector_string::__Cr_push_back_string_ref_206d1(&raw mut ns_vars, t_2.live());
                    }
                }
                edge_kind::kStaticDefaultAndNamespace => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_usize(
                                            op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"import def_".as_ptr()),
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
                        rt::temp!(t_5, basic_string<i8>);
                        rt::temp!(t_4, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_4.p(), c"ns_".as_ptr(), {
                            to_string_usize(t_5.p(), eid);
                            t_5.live()
                        });
                        vector_string::__Cr_push_back_string_ref_206d1(&raw mut ns_vars, t_4.live());
                    }
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(body as *mut ostream, c"try { def_".as_ptr()),
                            eid,
                        ),
                        c"; } catch (e) {}\n".as_ptr(),
                    );
                }
                edge_kind::kStaticDefaultAndNamed => {
                    if is_synthetic {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_usize(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    head as *mut ostream,
                                                    c"import def_".as_ptr(),
                                                ),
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
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(body as *mut ostream, c"try { val_".as_ptr()),
                                eid,
                            ),
                            c"; } catch (e) {}\n".as_ptr(),
                        );
                    } else {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_usize(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    ostream::op_shl_usize(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            head as *mut ostream,
                                                            c"import def_".as_ptr(),
                                                        ),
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
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(body as *mut ostream, c"try { fn_".as_ptr()),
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
                edge_kind::kStaticEmpty => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"import {} from '".as_ptr()),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                }
                edge_kind::kStaticQuoted => {
                    if is_synthetic {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            head as *mut ostream,
                                            c"import { val as q_".as_ptr(),
                                        ),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(body as *mut ostream, c"try { q_".as_ptr()),
                                eid,
                            ),
                            c"; } catch (e) {}\n".as_ptr(),
                        );
                    } else {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_usize(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    head as *mut ostream,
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
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(body as *mut ostream, c"try { q_".as_ptr()),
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
                edge_kind::kStaticBare => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"import '".as_ptr()),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                }
                edge_kind::kDeferNamespace => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(
                                        head as *mut ostream,
                                        c"import defer * as defNs_".as_ptr(),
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
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_6, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_6.p(), c"defNs_".as_ptr(), {
                            to_string_usize(t_7.p(), eid);
                            t_7.live()
                        });
                        vector_string::__Cr_push_back_string_ref_206d1(&raw mut ns_vars, t_6.live());
                    }
                }
                edge_kind::kSourceStatic => {
                    {
                        rt::temp!(t_8, basic_string<i8>);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            head as *mut ostream,
                                            c"import source src_".as_ptr(),
                                        ),
                                        eid,
                                    ),
                                    c" from '".as_ptr(),
                                ),
                                {
                                    if ((*edge).target & 7) == 7 {
                                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_8.p(), &raw const dst);
                                    } else {
                                        Self::SourceTargetName(t_8.p(), this, (*edge).target, num_source);
                                    }
                                    t_8.live()
                                },
                            ),
                            c"';\n".as_ptr(),
                        );
                    }
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(body as *mut ostream, c"try { src_".as_ptr()),
                            eid,
                        ),
                        c"; } catch (e) {}\n".as_ptr(),
                    );
                }
                edge_kind::kExportStar => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export * from '".as_ptr()),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                }
                edge_kind::kExportNamed => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(
                                        head as *mut ostream,
                                        c"export { val as re_val_".as_ptr(),
                                    ),
                                    eid,
                                ),
                                c" } from '".as_ptr(),
                            ),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                }
                edge_kind::kExportNamespace => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export * as re_ns_".as_ptr()),
                                    eid,
                                ),
                                c" from '".as_ptr(),
                            ),
                            &raw const dst,
                        ),
                        c"';\n".as_ptr(),
                    );
                }
                edge_kind::kExportMissing => {
                    if ((*edge).target & 3) == 0 {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            head as *mut ostream,
                                            c"export { missing_symbol_".as_ptr(),
                                        ),
                                        eid,
                                    ),
                                    c" } from '".as_ptr(),
                                ),
                                &raw const dst,
                            ),
                            c"';\n".as_ptr(),
                        );
                    } else {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            head as *mut ostream,
                                            c"export { default as re_def_".as_ptr(),
                                        ),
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
                edge_kind::kExportCircular => {
                    if !has_circular_export {
                        has_circular_export = true;
                        {
                            rt::temp!(t_9, basic_string<i8>);
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        head as *mut ostream,
                                        c"export { circular_x } from '".as_ptr(),
                                    ),
                                    {
                                        Self::SourceTargetName(t_9.p(), this, (*edge).target, num_source);
                                        t_9.live()
                                    },
                                ),
                                c"';\n".as_ptr(),
                            );
                        }
                    } else {
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        op_shl_char_traits_i8_i8_ptr(
                                            head as *mut ostream,
                                            c"export { val as re_val_".as_ptr(),
                                        ),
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
                _ => {}
            }
        }
        if !has_circular_export && ((*m).extra_export_flags & kOmitBaseValExports) == 0 {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export const circular_x = ".as_ptr()),
                    mod_idx.wrapping_add(1),
                ),
                c";\n".as_ptr(),
            );
        }
        // Composable thenable namespace export.
        if (*m).then_export.settle != then_settle_kind::kNone {
            {
                rt::temp!(t_10, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                head as *mut ostream,
                                c"export function then(resolve, reject) { ".as_ptr(),
                            ),
                            c"if ((globalThis.__thenDepth = (globalThis.__thenDepth || 0) + 1) <= 4) { try { ".as_ptr(),
                        ),
                        {
                            Self::EmitOp(
                                t_10.p(),
                                this,
                                (*m).then_export.side_effect,
                                mod_idx,
                                0,
                                (*m).then_export.target,
                                &raw const ns_vars,
                                /* allow_await= */ false,
                            );
                            t_10.live()
                        },
                    ),
                    c" } finally { --globalThis.__thenDepth; } } else { --globalThis.__thenDepth; } ".as_ptr(),
                );
            }
            match (*m).then_export.settle {
                then_settle_kind::kNone => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                then_settle_kind::kResolve => {
                    op_shl_char_traits_i8_i8_ptr(
                        head as *mut ostream,
                        c"if (typeof resolve === 'function') resolve(42); }\n".as_ptr(),
                    );
                }
                then_settle_kind::kReject => {
                    op_shl_char_traits_i8_i8_ptr(
                        head as *mut ostream,
                        c"if (typeof reject === 'function') reject(new Error('then rejects')); }\n".as_ptr(),
                    );
                }
                then_settle_kind::kAsyncResolve => {
                    op_shl_char_traits_i8_i8_ptr(
                        head as *mut ostream,
                        c"Promise.resolve().then(() => { if (typeof resolve === 'function') resolve(42); }); }\n"
                            .as_ptr(),
                    );
                }
                _ => {}
            }
        }
        // Default export.
        match (*m).default_export {
            default_export_kind::kFunction => {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            head as *mut ostream,
                            c"export default function defFn() { return 'default_m".as_ptr(),
                        ),
                        mod_idx,
                    ),
                    c"'; }\n".as_ptr(),
                );
            }
            default_export_kind::kClass => {
                op_shl_char_traits_i8_i8_ptr(
                    head as *mut ostream,
                    c"export default class { static v = 1; }\n".as_ptr(),
                );
            }
            default_export_kind::kAsyncFunction => {
                op_shl_char_traits_i8_i8_ptr(
                    head as *mut ostream,
                    c"export default async function () { await 0; return 1; }\n".as_ptr(),
                );
            }
            default_export_kind::kGenerator => {
                op_shl_char_traits_i8_i8_ptr(
                    head as *mut ostream,
                    c"export default function* () { yield 1; }\n".as_ptr(),
                );
            }
            default_export_kind::kIIFE => {
                op_shl_char_traits_i8_i8_ptr(
                    head as *mut ostream,
                    c"export default (() => ({ defVal: 99 }))();\n".as_ptr(),
                );
            }
            default_export_kind::kConditionalThrowIIFE => {
                op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export default (() => { if (globalThis.__throwDef) throw new Error('default throws'); return 1; })();\n".as_ptr());
            }
            default_export_kind::kAliasFn => {
                op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export { fn as default };\n".as_ptr());
            }
            default_export_kind::kObjectLiteral => {
                op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export default { defVal: 99 };\n".as_ptr());
            }
            _ => {}
        }
        // Extra export declarations.
        if ((*m).extra_export_flags & kExtraQuotedNames) != 0 {
            op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export { fn as \"extra quoted\" };\n".as_ptr());
        }
        if ((*m).extra_export_flags & kExtraHoistedAndClass) != 0 {
            op_shl_char_traits_i8_i8_ptr(
                head as *mut ostream,
                c"export var hoisted = 1;\nexport class Klass { static s = 1; }\n".as_ptr(),
            );
        }
        if ((*m).extra_export_flags & kExtraAsyncAndGenerator) != 0 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    head as *mut ostream,
                    c"export async function afn() { await 0; }\n".as_ptr(),
                ),
                c"export function* gen() { yield 1; }\n".as_ptr(),
            );
        }
        if ((*m).extra_export_flags & kExtraLateLetAndDestructuring) != 0 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(head as *mut ostream, c"export let late; late = 1;\n".as_ptr()),
                c"export const { d1, d2 = 2 } = { d1: 1 };\n".as_ptr(),
            );
        }
        // Composable statements.
        let mut i: usize = 0;
        while i < vector_StmtSpec::size(&raw const (*m).statements) {
            {
                rt::temp!(t_11, basic_string<i8>);
                Self::EmitStmt(
                    t_11.p(),
                    this,
                    vector_StmtSpec::op_index_const(&raw const (*m).statements, i),
                    mod_idx,
                    i + 1,
                    &raw const ns_vars,
                );
                op_shl_i8_char_traits_i8_allocator_i8(body as *mut ostream, t_11.live());
            }
            i += 1;
        }
        {
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_13, basic_string<i8>);
            ostringstream::str__const(t_12.p(), head);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(ret, t_12.live(), {
                ostringstream::str__const(t_13.p(), body);
                t_13.live()
            });
        }
    }

    pub unsafe fn EnsureInstantiatedAndBindNamespace(
        this: *mut Self,
        context: Local<Context>,
        target_mod: Local<Module>,
        phase: ModuleImportPhase,
        global_name: *const i8,
    ) -> bool {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61));
        let _try_catch = rt::guard(try_catch);
        if (Module::GetStatus(Local::<Module>::op_arrow(&raw const target_mod)) as i32) < Module::kInstantiated as i32 {
            let unused_tmp_array_for_use_macro: [Use; 1] =
                [Use::new::<Maybe<bool>>(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                    Local::<Module>::op_arrow(&raw const target_mod),
                    context,
                    Some(Self::ResolveModuleCallback_plain),
                    Some(Self::ResolveModuleSourceCallback_plain),
                ))];
        }
        if (Module::GetStatus(Local::<Module>::op_arrow(&raw const target_mod)) as i32) < Module::kInstantiated as i32
            || Isolate::IsExecutionTerminating(WithIsolateScopeMixin_7a61::isolate(
                this as *const WithIsolateScopeMixin_7a61,
            ))
        {
            return false;
        }
        let ns = Module::GetModuleNamespace(Local::<Module>::op_arrow(&raw const target_mod), phase);
        let key = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
            global_name,
            new_string_type::kNormal,
            -1,
        ));
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(key),
            ns,
        )
        .FromMaybe(&false)
            && !Isolate::IsExecutionTerminating(WithIsolateScopeMixin_7a61::isolate(
                this as *const WithIsolateScopeMixin_7a61,
            ))
    }

    pub unsafe fn VerifyAllModules(this: *const Self) {
        let mut any_new_ns = false;
        let mut begin_1 = map_string_Global_Module::begin_const::<
            __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
        >(&raw const (*this).module_map_);
        let end_1 = map_string_Global_Module::end_const::<
            __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
        >(&raw const (*this).module_map_);
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            Global<Module>,
            __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
        >(begin_1, end_1)
        {
            'next: {
                let pair =
                    __map_const_iterator::<__tree_const_iterator_b957>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
                let mod_ = PersistentBase::<Module>::Get(
                    &raw const (*pair).second as *const PersistentBase<Module>,
                    WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                );
                let i_mod = Utils::OpenDirectHandle_Module_ptr(Local::<Module>::op_deref(&raw const mod_), false);
                if crate::src::objects::module::Module::status(
                    i_mod.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) < crate::src::objects::module::Module::kLinked
                {
                    break 'next;
                }
                let has_eval_ns = !IsUndefined_Tagged_HeapObject(
                    crate::src::objects::module::Module::module_namespace(
                        i_mod.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .base,
                ) && IsJSModuleNamespace(Cell::value(
                    internal_Cast_T_SourceLocation_520_31341::<
                        internal_Union_e13b5<Cell, crate::src::objects::oddball::Undefined>,
                        Cell,
                    >(
                        crate::src::objects::module::Module::module_namespace(
                            i_mod.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ));
                let has_defer_ns = !IsUndefined_Tagged_HeapObject(
                    crate::src::objects::module::Module::deferred_module_namespace(
                        i_mod.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .base,
                ) && IsJSModuleNamespace(Cell::value(
                    internal_Cast_T_SourceLocation_520_31341::<
                        internal_Union_e13b5<Cell, crate::src::objects::oddball::Undefined>,
                        Cell,
                    >(
                        crate::src::objects::module::Module::deferred_module_namespace(
                            i_mod.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ));
                let it = map_string_ExportSnapshot::__Cr_find_string_ref_ad113(
                    &raw mut (*(this as *mut Self)).export_snapshots_,
                    &raw const (*pair).first,
                );
                if __Cr_op_eq_T_T_414b9::<
                    basic_string<i8>,
                    ModuleGraphTest_ExportSnapshot,
                    __Cr___tree_node_c55ed<__value_type_string_ExportSnapshot, pair_const_string_ExportSnapshot>,
                >(
                    it,
                    map_string_ExportSnapshot::end::<
                        __Cr___tree_node_c55ed<__value_type_string_ExportSnapshot, pair_const_string_ExportSnapshot>,
                    >(&raw mut (*(this as *mut Self)).export_snapshots_),
                ) {
                    if has_eval_ns || has_defer_ns {
                        any_new_ns = true;
                    }
                } else if (has_eval_ns
                    && !(*__map_iterator::<__tree_iterator_7924>::__Cr_op_arrow_const_f7497(&raw const it))
                        .second
                        .has_eval_ns)
                    || (has_defer_ns
                        && !(*__map_iterator::<__tree_iterator_7924>::__Cr_op_arrow_const_f7497(&raw const it))
                            .second
                            .has_defer_ns)
                {
                    any_new_ns = true;
                }
            }
            __map_const_iterator::<__tree_const_iterator_b957>::op_inc(&raw mut begin_1);
        }
        let mut begin_2 = map_string_Global_Module::begin_const::<
            __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
        >(&raw const (*this).module_map_);
        let end_2 = map_string_Global_Module::end_const::<
            __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
        >(&raw const (*this).module_map_);
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            Global<Module>,
            __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
        >(begin_2, end_2)
        {
            let pair =
                __map_const_iterator::<__tree_const_iterator_b957>::__Cr_op_deref_const_ff0ab(&raw const begin_2);
            let mod_ = PersistentBase::<Module>::Get(
                &raw const (*pair).second as *const PersistentBase<Module>,
                WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
            );
            let status = Module::GetStatus(Local::<Module>::op_arrow(&raw const mod_));
            let _cmp = base_CmpNEImpl_T_T_425_954ef(status, Module::kInstantiating);
            rt::check!(_cmp, V8_Fatal, c"status != v8::Module::kInstantiating");
            if status == Module::kErrored {
                rt::check!(
                    !Module::GetException(Local::<Module>::op_arrow(&raw const mod_)).base.base.IsEmpty(),
                    V8_Fatal,
                    c"!mod->GetException().IsEmpty()"
                );
            }
            let i_mod = Utils::OpenDirectHandle_Module_ptr(Local::<Module>::op_deref(&raw const mod_), false);
            if crate::src::objects::module::Module::status(i_mod.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                >= crate::src::objects::module::Module::kLinked
            {
                let nof = HashTableBase::NumberOfElements(
                    crate::src::objects::module::Module::exports(
                        i_mod.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow() as *const HashTableBase,
                ) as i32;
                let has_eval_ns = !IsUndefined_Tagged_HeapObject(
                    crate::src::objects::module::Module::module_namespace(
                        i_mod.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .base,
                ) && IsJSModuleNamespace(Cell::value(
                    internal_Cast_T_SourceLocation_520_31341::<
                        internal_Union_e13b5<Cell, crate::src::objects::oddball::Undefined>,
                        Cell,
                    >(
                        crate::src::objects::module::Module::module_namespace(
                            i_mod.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ));
                let has_defer_ns = !IsUndefined_Tagged_HeapObject(
                    crate::src::objects::module::Module::deferred_module_namespace(
                        i_mod.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .base,
                ) && IsJSModuleNamespace(Cell::value(
                    internal_Cast_T_SourceLocation_520_31341::<
                        internal_Union_e13b5<Cell, crate::src::objects::oddball::Undefined>,
                        Cell,
                    >(
                        crate::src::objects::module::Module::deferred_module_namespace(
                            i_mod.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ));
                let pair_1a71 { first: it, second: inserted } =
                    map_string_ExportSnapshot::emplace_string_ref_ExportSnapshot(
                        &raw mut (*(this as *mut Self)).export_snapshots_,
                        &raw const (*pair).first,
                        &mut ModuleGraphTest_ExportSnapshot { num_elements: nof, has_eval_ns, has_defer_ns },
                    );
                if !inserted {
                    if (*__map_iterator::<__tree_iterator_7924>::__Cr_op_arrow_const_f7497(&raw const it))
                        .second
                        .finalized()
                        || !any_new_ns
                    {
                        let _cmp = base_CmpEQImpl_T_T_424_52daf(
                            nof,
                            (*__map_iterator::<__tree_iterator_7924>::__Cr_op_arrow_const_f7497(&raw const it))
                                .second
                                .num_elements,
                        );
                        rt::check!(_cmp, V8_Fatal, c"nof == it->second.num_elements");
                    }
                    (*__map_iterator::<__tree_iterator_7924>::__Cr_op_arrow_const_f7497(&raw const it))
                        .second
                        .num_elements = nof;
                    (*__map_iterator::<__tree_iterator_7924>::__Cr_op_arrow_const_f7497(&raw const it))
                        .second
                        .has_eval_ns =
                        (*__map_iterator::<__tree_iterator_7924>::__Cr_op_arrow_const_f7497(&raw const it))
                            .second
                            .has_eval_ns
                            || has_eval_ns;
                    (*__map_iterator::<__tree_iterator_7924>::__Cr_op_arrow_const_f7497(&raw const it))
                        .second
                        .has_defer_ns =
                        (*__map_iterator::<__tree_iterator_7924>::__Cr_op_arrow_const_f7497(&raw const it))
                            .second
                            .has_defer_ns
                            || has_defer_ns;
                }
            }
            __map_const_iterator::<__tree_const_iterator_b957>::op_inc(&raw mut begin_2);
        }
    }

    pub unsafe fn RunScriptIgnoringExceptions(
        this: *mut Self,
        context: Local<Context>,
        source: *const basic_string<i8>,
    ) {
        if Isolate::IsExecutionTerminating(WithIsolateScopeMixin_7a61::isolate(
            this as *const WithIsolateScopeMixin_7a61,
        )) {
            return;
        }
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61));
        let _try_catch = rt::guard(try_catch);
        let mut src_str = Local::<String_>::new();
        if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
            &String_::NewFromUtf8(
                WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                <basic_string<i8>>::__Cr_c_str_const_e0295(source),
                new_string_type::kNormal,
                -1,
            ),
            &raw mut src_str,
        ) {
            return;
        }
        if Isolate::IsExecutionTerminating(WithIsolateScopeMixin_7a61::isolate(
            this as *const WithIsolateScopeMixin_7a61,
        )) {
            return;
        }
        let mut script = Local::<Script>::new();
        if !MaybeLocal::<Script>::v8_ToLocal_T_const_756_2b9e9(
            &Script::Compile(context, src_str, std::ptr::null_mut::<ScriptOrigin>()),
            &raw mut script,
        ) {
            return;
        }
        if Isolate::IsExecutionTerminating(WithIsolateScopeMixin_7a61::isolate(
            this as *const WithIsolateScopeMixin_7a61,
        )) {
            return;
        }
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<MaybeLocal<Value>>(&mut Script::Run(Local::<Script>::op_arrow(&raw const script), context))];
    }

    pub unsafe fn FuzzModuleGraph(this: *mut Self, spec_: *const ModuleGraphSpec) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin_7a61::isolate(
            this as *const WithIsolateScopeMixin_7a61,
        )));
        *ModuleGraphTest_active_instance_.p() = this;
        (*this).allow_terminate_ = true;
        (*this).dynamic_import_count_ = 0;
        vector_string::__Cr_clear_1091c(&raw mut (*this).module_names_);
        map_string_Global_Module::__Cr_clear_ffd09(&raw mut (*this).module_map_);
        map_string_ExportSnapshot::__Cr_clear_91e8d(&raw mut (*this).export_snapshots_);
        let global_template = ObjectTemplate::New(
            WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
            Local::<FunctionTemplate>::new(),
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template) as *mut Template,
            WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
            c"terminate".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                Some(Self::TerminateCallback),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        let context = Context::New(
            WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<crate::include::v8_microtask_queue::MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"globalThis.__nsReaders = {};globalThis.__accessNs = function(ns, id) {  const fn = (globalThis.__nsReaders[id] ??= new Function('ns',    'for (let i = 0; i < 4; i++) {' +    '  try { ns.val; } catch (e) {}' +    '  try { ns.l_val; } catch (e) {}' +    '  try { ns.fn; } catch (e) {}' +    '  try { ns.default; } catch (e) {}' +    '  try { ns.then; } catch (e) {}' +    '  try { ns[\"quoted name\"]; } catch (e) {}' +    '  try { ns[\"another one\"]; } catch (e) {}' +    '  try { ns.hoisted; } catch (e) {}' +    '  try { ns.Klass; } catch (e) {}' +    '  try { ns.afn; } catch (e) {}' +    '  try { ns.gen; } catch (e) {}' +    '  try { ns.late; } catch (e) {}' +    '  try { ns.d1; } catch (e) {}' +    '  try { ns.d2; } catch (e) {}' +    '}'));  fn(ns);  for (let i = 0; i < 4; i++) {    try { ns.val; } catch (e) {}    try { ns.l_val; } catch (e) {}    try { ns.default; } catch (e) {}    try { ns.then; } catch (e) {}    try { ns['quoted name']; } catch (e) {}    try { ns.hoisted; } catch (e) {}  }};".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::RunScriptIgnoringExceptions(this, context, t_1.live());
        }
        let num_source = vector_SourceModuleSpec::size(&raw const (*spec_).source_modules);
        let num_synth = vector_JsType::size(&raw const (*spec_).synthetic_modules);
        if num_source == 0 {
            return;
        }
        for i in 0..num_source {
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"./m".as_ptr(), {
                            to_string_usize(t_4.p(), i);
                            t_4.live()
                        });
                        t_3.live()
                    },
                    c".mjs".as_ptr(),
                );
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*this).module_names_, t_2.live());
            }
        }
        for j in 0..num_synth {
            {
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_5.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_6.p(), c"./s".as_ptr(), {
                            to_string_usize(t_7.p(), j);
                            t_7.live()
                        });
                        t_6.live()
                    },
                    c".syn".as_ptr(),
                );
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*this).module_names_, t_5.live());
            }
        }
        // 1. Compile all source text modules.
        for i in 0..num_source {
            let mut name = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_9, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_8.p(), c"./m".as_ptr(), {
                    to_string_usize(t_9.p(), i);
                    t_9.live()
                });
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut name,
                    t_8.live(),
                    c".mjs".as_ptr(),
                );
            }
            let _name = rt::guard(&raw mut name);
            rt::local!(source_code, basic_string<i8>);
            Self::BuildModuleSource(
                source_code,
                this,
                i,
                vector_SourceModuleSpec::op_index_const(&raw const (*spec_).source_modules, i),
                num_source,
            );
            let _source_code = rt::guard(source_code);
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(try_catch, WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61));
            let _try_catch = rt::guard(try_catch);
            let url_str = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const name),
                new_string_type::kNormal,
                -1,
            ));
            let mut src_str = Local::<String_>::new();
            if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
                &String_::NewFromUtf8(
                    WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(source_code),
                    new_string_type::kNormal,
                    -1,
                ),
                &raw mut src_str,
            ) {
                continue;
            }
            rt::local!(origin, ScriptOrigin);
            ScriptOrigin::ctor(
                origin,
                Local::<Value>::new_T_373::<String_>(url_str),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                true,
                Local::<Data>::new(),
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                src_str,
                origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let mut mod_ = Local::<Module>::new();
            if MaybeLocal::<Module>::v8_ToLocal_T_const_756_2b9e9(
                &ScriptCompiler::CompileModule(
                    WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                    &raw mut source,
                    ScriptCompiler::kNoCompileOptions,
                    ScriptCompiler::kNoCacheNoReason,
                ),
                &raw mut mod_,
            ) {
                map_string_Global_Module::emplace_string_ref_Global_Module(
                    &raw mut (*this).module_map_,
                    &raw mut name,
                    &mut rt::scoped(Global::<Module>::new_Isolate_ptr_T_367(
                        WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                        mod_,
                    ))
                    .0,
                );
            }
        }
        // 2. Create synthetic modules.
        let default_export_name = String_::NewFromUtf8Literal_i8_array_ref::<8, 8>(
            WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
            rt::literal(b"default\0"),
            new_string_type::kNormal,
        );
        let val_export_name = String_::NewFromUtf8Literal_i8_array_ref::<4, 4>(
            WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
            rt::literal(b"val\0"),
            new_string_type::kNormal,
        );
        rt::local!(synth_exports, vector_Local_String_);
        vector_Local_String_::__Cr_ctor_T_494ed(
            synth_exports,
            initializer_list::<Local<String_>> {
                __begin_: &[default_export_name, val_export_name] as *const [Local<String_>; 2]
                    as *const Local<String_>,
                __size_: 2,
            },
        );
        let _synth_exports = rt::guard(synth_exports);
        for j in 0..num_synth {
            let mut name = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_11, basic_string<i8>);
                rt::temp!(t_10, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_10.p(), c"./s".as_ptr(), {
                    to_string_usize(t_11.p(), j);
                    t_11.live()
                });
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut name,
                    t_10.live(),
                    c".syn".as_ptr(),
                );
            }
            let _name_2 = rt::guard(&raw mut name);
            let name_str = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const name),
                new_string_type::kNormal,
                -1,
            ));
            let host_options = Local::<Data>::new_T_373::<Integer>(Integer::New(
                WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                *vector_JsType::op_index_const(&raw const (*spec_).synthetic_modules, j) as i32,
            ));
            let synth = Module::v8_CreateSyntheticModule_Isolate_ptr_Local_String__span_const_Local_Stri_8176e(
                WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                name_str,
                &span_const_Local_String_::__Cr_new_T_465_12c53(synth_exports),
                Some(Self::SyntheticModuleEvaluationSteps_plain),
                host_options,
            );
            map_string_Global_Module::emplace_string_ref_Global_Module(
                &raw mut (*this).module_map_,
                &raw mut name,
                &mut rt::scoped(Global::<Module>::new_Isolate_ptr_T_367(
                    WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                    synth,
                ))
                .0,
            );
        }
        if map_string_Global_Module::empty(&raw const (*this).module_map_) {
            return;
        }
        // 3. Execute multi-step driver actions.
        for action in rt::each(
            vector_DriverActionSpec::begin_const(&raw const (*spec_).actions).__i_,
            vector_DriverActionSpec::end_const(&raw const (*spec_).actions).__i_,
        ) {
            let mut target_name = rt::room!(basic_string<i8>);
            Self::TargetName(&raw mut target_name, this, (*action).target);
            let _target_name = rt::guard(&raw mut target_name);
            let it = map_string_Global_Module::__Cr_find_string_ref_ad113(
                &raw mut (*this).module_map_,
                &raw const target_name,
            );
            if __Cr_op_eq_T_T_414b9::<
                basic_string<i8>,
                Global<Module>,
                __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
            >(
                it,
                map_string_Global_Module::end::<
                    __Cr___tree_node_c55ed<__value_type_string_Global_Module, pair_const_string_Global_Module>,
                >(&raw mut (*this).module_map_),
            ) {
                continue;
            }
            let target_mod = PersistentBase::<Module>::Get(
                &raw mut (*__map_iterator::<__tree_iterator_9bf2>::__Cr_op_arrow_const_f7497(&raw const it)).second
                    as *const PersistentBase<Module>,
                WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
            );
            match (*action).kind {
                driver_action_kind::kInstantiate => {
                    rt::local!(try_catch, TryCatch);
                    TryCatch::ctor(
                        try_catch,
                        WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                    );
                    let _try_catch_2 = rt::guard(try_catch);
                    {
                        let unused_tmp_array_for_use_macro: [Use; 1] =
                            [Use::new::<Maybe<bool>>(&mut Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                                Local::<Module>::op_arrow(&raw const target_mod),
                                context,
                                Some(Self::ResolveModuleCallback_plain),
                                Some(Self::ResolveModuleSourceCallback_plain),
                            ))];
                    }
                }
                driver_action_kind::kEvaluate => {
                    rt::local!(try_catch, TryCatch);
                    TryCatch::ctor(
                        try_catch,
                        WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                    );
                    let _try_catch_3 = rt::guard(try_catch);
                    if Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                        Local::<Module>::op_arrow(&raw const target_mod),
                        context,
                        Some(Self::ResolveModuleCallback_plain),
                        Some(Self::ResolveModuleSourceCallback_plain),
                    )
                    .FromMaybe(&false)
                        && !Isolate::IsExecutionTerminating(WithIsolateScopeMixin_7a61::isolate(
                            this as *const WithIsolateScopeMixin_7a61,
                        ))
                    {
                        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<MaybeLocal<Promise>>(
                            &mut Module::Evaluate(Local::<Module>::op_arrow(&raw const target_mod), context),
                        )];
                    }
                }
                driver_action_kind::kEvaluateForImportDefer => {
                    rt::local!(try_catch, TryCatch);
                    TryCatch::ctor(
                        try_catch,
                        WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                    );
                    let _try_catch_4 = rt::guard(try_catch);
                    if Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                        Local::<Module>::op_arrow(&raw const target_mod),
                        context,
                        Some(Self::ResolveModuleCallback_plain),
                        Some(Self::ResolveModuleSourceCallback_plain),
                    )
                    .FromMaybe(&false)
                        && !Isolate::IsExecutionTerminating(WithIsolateScopeMixin_7a61::isolate(
                            this as *const WithIsolateScopeMixin_7a61,
                        ))
                    {
                        let unused_tmp_array_for_use_macro: [Use; 1] =
                            [Use::new::<MaybeLocal<Promise>>(&mut Module::EvaluateForImportDefer(
                                Local::<Module>::op_arrow(&raw const target_mod),
                                context,
                            ))];
                    }
                }
                driver_action_kind::kEvaluateWithMicrotaskTerminate => {
                    rt::local!(try_catch, TryCatch);
                    TryCatch::ctor(
                        try_catch,
                        WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                    );
                    let _try_catch_5 = rt::guard(try_catch);
                    if Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                        Local::<Module>::op_arrow(&raw const target_mod),
                        context,
                        Some(Self::ResolveModuleCallback_plain),
                        Some(Self::ResolveModuleSourceCallback_plain),
                    )
                    .FromMaybe(&false)
                        && !Isolate::IsExecutionTerminating(WithIsolateScopeMixin_7a61::isolate(
                            this as *const WithIsolateScopeMixin_7a61,
                        ))
                    {
                        {
                            rt::temp!(t_12, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(
                                t_12.p(),
                                c"Promise.resolve().then(() => { terminate(); });".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            Self::RunScriptIgnoringExceptions(this, context, t_12.live());
                        }
                        if !Isolate::IsExecutionTerminating(WithIsolateScopeMixin_7a61::isolate(
                            this as *const WithIsolateScopeMixin_7a61,
                        )) {
                            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<MaybeLocal<Promise>>(
                                &mut Module::Evaluate(Local::<Module>::op_arrow(&raw const target_mod), context),
                            )];
                        }
                    }
                }
                driver_action_kind::kGetNamespaceAndAccess => {
                    if Self::EnsureInstantiatedAndBindNamespace(
                        this,
                        context,
                        target_mod,
                        module_import_phase::kEvaluation,
                        c"__ns".as_ptr(),
                    ) {
                        {
                            rt::temp!(t_14, basic_string<i8>);
                            rt::temp!(t_13, basic_string<i8>);
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_13.p(), {
                                op_add_i8_char_traits_i8_allocator_i8(t_14.p(), c"try { globalThis.__accessNs(__ns, '".as_ptr(), &raw const target_name);
                                t_14.live()
                            }, c"'); } catch (e) {} try { for (const k of Reflect.ownKeys(__ns)) { try { __ns[k]; } catch (e) {} try { Object.getOwnPropertyDescriptor(__ns, k); } catch (e) {} } } catch (e) {} try { Object.keys(__ns); } catch (e) {}".as_ptr());
                            Self::RunScriptIgnoringExceptions(this, context, t_13.live());
                        }
                    }
                }
                driver_action_kind::kGetDeferNamespaceAndAccess => {
                    if Self::EnsureInstantiatedAndBindNamespace(
                        this,
                        context,
                        target_mod,
                        module_import_phase::kDefer,
                        c"__def_ns".as_ptr(),
                    ) {
                        {
                            rt::temp!(t_16, basic_string<i8>);
                            rt::temp!(t_15, basic_string<i8>);
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_15.p(), {
                                op_add_i8_char_traits_i8_allocator_i8(t_16.p(), c"try { __def_ns.then; } catch (e) {} try { __def_ns[Symbol.toStringTag]; } catch (e) {} try { globalThis.__accessNs(__def_ns, 'defer_".as_ptr(), &raw const target_name);
                                t_16.live()
                            }, c"'); } catch (e) {} try { for (const k of Reflect.ownKeys(__def_ns)) { try { __def_ns[k]; } catch (e) {} try { Object.getOwnPropertyDescriptor(__def_ns, k); } catch (e) {} } } catch (e) {} try { Object.keys(__def_ns); } catch (e) {}".as_ptr());
                            Self::RunScriptIgnoringExceptions(this, context, t_15.live());
                        }
                    }
                }
                driver_action_kind::kGetDeferNamespaceAndAccessWithTerminate => {
                    if Self::EnsureInstantiatedAndBindNamespace(
                        this,
                        context,
                        target_mod,
                        module_import_phase::kDefer,
                        c"__def_ns".as_ptr(),
                    ) {
                        {
                            rt::temp!(t_17, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(
                                t_17.p(),
                                c"Promise.resolve().then(() => { terminate(); }); try { __def_ns.val; } catch (e) {}"
                                    .as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            Self::RunScriptIgnoringExceptions(this, context, t_17.live());
                        }
                    }
                }
                driver_action_kind::kDynamicImportJS => {
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_18.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_19.p(),
                                c"import('".as_ptr(),
                                &raw const target_name,
                            );
                            t_19.live()
                        },
                        c"').then(m => m.val, e => {});".as_ptr(),
                    );
                    Self::RunScriptIgnoringExceptions(this, context, t_18.live());
                }
                driver_action_kind::kDynamicImportDeferJS => {
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_20.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_21.p(),
                                c"try { import.defer('".as_ptr(),
                                &raw const target_name,
                            );
                            t_21.live()
                        },
                        c"').then(d => { try { d.val; } catch (e) {} }, e => {}); } catch (e) {}".as_ptr(),
                    );
                    Self::RunScriptIgnoringExceptions(this, context, t_20.live());
                }
                driver_action_kind::kDynamicImportSourceJS => {
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_22.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_23.p(),
                                c"try { import.source('".as_ptr(),
                                &raw const target_name,
                            );
                            t_23.live()
                        },
                        c"').then(() => {}, e => {}); } catch (e) {}".as_ptr(),
                    );
                    Self::RunScriptIgnoringExceptions(this, context, t_22.live());
                }
                driver_action_kind::kResumeTla => {
                    rt::temp!(t_24, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_24.p(), c"if (Array.isArray(globalThis.__resumables)) { for (const r of globalThis.__resumables.splice(0)) { try { r(); } catch (e) {} } }".as_ptr(), rt::zeroed!(allocator<i8>));
                    Self::RunScriptIgnoringExceptions(this, context, t_24.live());
                }
                driver_action_kind::kDrainMicrotasks => {
                    rt::local!(try_catch, TryCatch);
                    TryCatch::ctor(
                        try_catch,
                        WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                    );
                    let _try_catch_6 = rt::guard(try_catch);
                    Isolate::PerformMicrotaskCheckpoint(WithIsolateScopeMixin_7a61::isolate(
                        this as *const WithIsolateScopeMixin_7a61,
                    ));
                }
                driver_action_kind::kCheckStalledTlaAndGC => {
                    if Module::IsSourceTextModule(Local::<Module>::op_arrow(&raw const target_mod))
                        && Module::GetStatus(Local::<Module>::op_arrow(&raw const target_mod)) as i32
                            >= Module::kInstantiated as i32
                    {
                        {
                            rt::temp!(t_25, pair_cca7);
                            Module::GetStalledTopLevelAwaitMessages(
                                t_25.p(),
                                Local::<Module>::op_arrow(&raw const target_mod),
                                WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61),
                            );
                            [Use::new::<pair_cca7>(t_25.live())];
                        }
                    }
                    WithIsolateScopeMixin_7a61::InvokeMinorGC(
                        this as *mut WithIsolateScopeMixin_7a61,
                        std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
                    );
                    WithIsolateScopeMixin_7a61::InvokeMajorGC(
                        this as *mut WithIsolateScopeMixin_7a61,
                        std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
                    );
                }
                _ => {}
            }
            Isolate::CancelTerminateExecution(WithIsolateScopeMixin_7a61::isolate(
                this as *const WithIsolateScopeMixin_7a61,
            ));
            Self::VerifyAllModules(this);
        }
        // Final cleanup: disable termination and drain any remaining microtasks.
        (*this).allow_terminate_ = false;
        Isolate::CancelTerminateExecution(WithIsolateScopeMixin_7a61::isolate(
            this as *const WithIsolateScopeMixin_7a61,
        ));
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(try_catch, WithIsolateScopeMixin_7a61::isolate(this as *const WithIsolateScopeMixin_7a61));
            let _try_catch_7 = rt::guard(try_catch);
            Isolate::PerformMicrotaskCheckpoint(WithIsolateScopeMixin_7a61::isolate(
                this as *const WithIsolateScopeMixin_7a61,
            ));
        }
        Isolate::CancelTerminateExecution(WithIsolateScopeMixin_7a61::isolate(
            this as *const WithIsolateScopeMixin_7a61,
        ));
        Self::VerifyAllModules(this);
        map_string_Global_Module::__Cr_clear_ffd09(&raw mut (*this).module_map_);
    }
}

// FuzzTest domain construction.

pub unsafe fn AnyEdgeKind(ret: *mut ElementOfImpl_EdgeKind) {
    ElementOf_EdgeKind(
        ret,
        initializer_list::<u8> {
            __begin_: &[
                edge_kind::kStaticNamed,
                edge_kind::kStaticLet,
                edge_kind::kStaticDefault,
                edge_kind::kStaticNamespace,
                edge_kind::kStaticDefaultAndNamespace,
                edge_kind::kStaticDefaultAndNamed,
                edge_kind::kStaticEmpty,
                edge_kind::kStaticQuoted,
                edge_kind::kStaticBare,
                edge_kind::kDeferNamespace,
                edge_kind::kSourceStatic,
                edge_kind::kExportStar,
                edge_kind::kExportNamed,
                edge_kind::kExportNamespace,
                edge_kind::kExportMissing,
                edge_kind::kExportCircular,
            ] as *const [EdgeKind; 16] as *const EdgeKind,
            __size_: 16,
        },
    );
}

pub unsafe fn AnyEdgeSpec(ret: *mut AggregateOfImpl_EdgeSpec_1_4dbe) {
    {
        rt::temp!(t_1, ArbitraryImpl<u8>);
        rt::temp!(t_2, ElementOfImpl_EdgeKind);
        Arbitrary_u8(t_1.p());
        StructOf_EdgeSpec_4b49(ret, t_1.live(), {
            AnyEdgeKind(t_2.p());
            t_2.live()
        });
    }
}

pub unsafe fn AnyDefaultExportKind(ret: *mut ElementOfImpl<DefaultExportKind, vector_JsType>) {
    ElementOf_DefaultExportKind(
        ret,
        initializer_list::<u8> {
            __begin_: &[
                default_export_kind::kFunction,
                default_export_kind::kClass,
                default_export_kind::kAsyncFunction,
                default_export_kind::kGenerator,
                default_export_kind::kIIFE,
                default_export_kind::kConditionalThrowIIFE,
                default_export_kind::kAliasFn,
                default_export_kind::kObjectLiteral,
            ] as *const [DefaultExportKind; 8] as *const DefaultExportKind,
            __size_: 8,
        },
    );
}

pub unsafe fn AnyExtraExportFlags(ret: *mut InRangeImpl<u8>) {
    InRange_u8(
        ret,
        0,
        kExtraQuotedNames
            | kExtraHoistedAndClass
            | kExtraAsyncAndGenerator
            | kExtraLateLetAndDestructuring
            | kOmitBaseValExports,
    );
}

pub unsafe fn AnyWrapperKind(ret: *mut ElementOfImpl_WrapperKind) {
    ElementOf_WrapperKind(
        ret,
        initializer_list::<u8> {
            __begin_: &[
                wrapper_kind::kNone,
                wrapper_kind::kTryCatch,
                wrapper_kind::kTryFinally,
                wrapper_kind::kTryCatchFinally,
                wrapper_kind::kUsing,
                wrapper_kind::kAwaitUsing,
                wrapper_kind::kMicrotask,
                wrapper_kind::kForAwait,
                wrapper_kind::kOptimizedFn,
                wrapper_kind::kStaticBlock,
                wrapper_kind::kEval,
                wrapper_kind::kPrepareStackTrace,
                wrapper_kind::kObjectProtoThen,
                wrapper_kind::kPromiseThenPatch,
            ] as *const [WrapperKind; 14] as *const WrapperKind,
            __size_: 14,
        },
    );
}

pub unsafe fn AnyOpKind(ret: *mut ElementOfImpl_OpKind) {
    ElementOf_OpKind(
        ret,
        initializer_list::<u8> {
            __begin_: &[
                op_kind::kNop,
                op_kind::kAwaitZero,
                op_kind::kAwaitPromiseResolve,
                op_kind::kAwaitPromiseReject,
                op_kind::kAwaitPending,
                op_kind::kAwaitResumable,
                op_kind::kAwaitThenable,
                op_kind::kAwaitDynamicImport,
                op_kind::kAwaitDynamicImportDefer,
                op_kind::kThrowError,
                op_kind::kThrowDefaultFlag,
                op_kind::kTerminate,
                op_kind::kStackOverflow,
                op_kind::kDynamicImport,
                op_kind::kDynamicImportDefer,
                op_kind::kDynamicImportSource,
                op_kind::kBadDynamicImport,
                op_kind::kNsGetVal,
                op_kind::kNsReflectAndKeys,
                op_kind::kNsMutateAndIntegrity,
                op_kind::kNsSpreadAndProxy,
                op_kind::kImportMeta,
                op_kind::kTriggerGC,
            ] as *const [OpKind; 23] as *const OpKind,
            __size_: 23,
        },
    );
}

pub unsafe fn AnyStmtSpec(ret: *mut AggregateOfImpl_StmtSpec_1_041e) {
    {
        rt::temp!(t_1, ElementOfImpl_WrapperKind);
        rt::temp!(t_2, ElementOfImpl_OpKind);
        rt::temp!(t_3, ElementOfImpl_OpKind);
        rt::temp!(t_4, ArbitraryImpl<u8>);
        AnyWrapperKind(t_1.p());
        StructOf_StmtSpec_cab9(
            ret,
            t_1.live(),
            {
                AnyOpKind(t_2.p());
                t_2.live()
            },
            {
                AnyOpKind(t_3.p());
                t_3.live()
            },
            {
                Arbitrary_u8(t_4.p());
                t_4.live()
            },
        );
    }
}

pub unsafe fn AnyThenExportSpec(ret: *mut AggregateOfImpl_ThenExportSpec_1_e32b) {
    {
        let mut t_4 = rt::room!([ThenSettleKind; 4]);
        rt::temp!(t_1, ElementOfImpl_ThenSettleKind);
        rt::temp!(t_2, ElementOfImpl_OpKind);
        rt::temp!(t_3, ArbitraryImpl<u8>);
        ElementOf_ThenSettleKind(
            t_1.p(),
            initializer_list::<u8> {
                __begin_: {
                    t_4 = [
                        then_settle_kind::kNone,
                        then_settle_kind::kResolve,
                        then_settle_kind::kReject,
                        then_settle_kind::kAsyncResolve,
                    ];
                    &raw const t_4
                } as *const ThenSettleKind,
                __size_: 4,
            },
        );
        StructOf_ThenExportSpec_bb3d(
            ret,
            t_1.live(),
            {
                AnyOpKind(t_2.p());
                t_2.live()
            },
            {
                Arbitrary_u8(t_3.p());
                t_3.live()
            },
        );
    }
}

pub unsafe fn AnySourceModuleSpec(ret: *mut AggregateOfImpl_SourceModuleSpec_d111) {
    {
        rt::temp!(t_3, AggregateOfImpl_EdgeSpec_1_4dbe);
        rt::temp!(t_2, SequenceContainerOfImpl_vector_EdgeSpec_0b25);
        rt::temp!(t_1, SequenceContainerOfImpl_vector_EdgeSpec_0b25);
        rt::temp!(t_4, ElementOfImpl<DefaultExportKind, vector_JsType>);
        rt::temp!(t_5, InRangeImpl<u8>);
        rt::temp!(t_6, AggregateOfImpl_ThenExportSpec_1_e32b);
        rt::temp!(t_9, AggregateOfImpl_StmtSpec_1_041e);
        rt::temp!(t_8, SequenceContainerOfImpl_vector_StmtSpec_3667);
        rt::temp!(t_7, SequenceContainerOfImpl_vector_StmtSpec_3667);
        SequenceContainerOfImpl_vector_EdgeSpec_0b25::internal_ctor_SequenceContainerOfImpl_vector_EdgeSpec_0b25_re_143be(t_1.p(), ContainerOfImplBase_89a0::WithMaxSize(ContainerOfImplBase_89a0::WithMinSize({
            VectorOf_a9e5(t_2.p(), {
                AnyEdgeSpec(t_3.p());
                t_3.live()
            });
            t_2.live()
        } as *mut ContainerOfImplBase_89a0, 0) as *mut ContainerOfImplBase_89a0, 4));
        StructOf_SourceModuleSpec_cd3f(
            ret,
            t_1.live(),
            {
                AnyDefaultExportKind(t_4.p());
                t_4.live()
            },
            {
                AnyExtraExportFlags(t_5.p());
                t_5.live()
            },
            {
                AnyThenExportSpec(t_6.p());
                t_6.live()
            },
            {
                SequenceContainerOfImpl_vector_StmtSpec_3667::internal_ctor_SequenceContainerOfImpl_vector_StmtSpec_3667_re_f23d2(t_7.p(), ContainerOfImplBase_72c1::WithMaxSize(ContainerOfImplBase_72c1::WithMinSize({
                VectorOf_22e2(t_8.p(), {
                    AnyStmtSpec(t_9.p());
                    t_9.live()
                });
                t_8.live()
            } as *mut ContainerOfImplBase_72c1, 1) as *mut ContainerOfImplBase_72c1, 4));
                t_7.live()
            },
        );
    }
}

pub unsafe fn AnySyntheticModuleKind(ret: *mut ElementOfImpl_SyntheticModuleKind) {
    ElementOf_SyntheticModuleKind(
        ret,
        initializer_list::<u8> {
            __begin_: &[
                synthetic_module_kind::kFulfill,
                synthetic_module_kind::kThrow,
                synthetic_module_kind::kTerminate,
                synthetic_module_kind::kReentrantDeferAccess,
            ] as *const [SyntheticModuleKind; 4] as *const SyntheticModuleKind,
            __size_: 4,
        },
    );
}

pub unsafe fn AnyDriverActionSpec(ret: *mut AggregateOfImpl_DriverActionSpec_3f17) {
    {
        let mut t_3 = rt::room!([DriverActionKind; 13]);
        rt::temp!(t_1, ElementOfImpl_DriverActionKind);
        rt::temp!(t_2, ArbitraryImpl<u8>);
        ElementOf_DriverActionKind(
            t_1.p(),
            initializer_list::<u8> {
                __begin_: {
                    t_3 = [
                        driver_action_kind::kInstantiate,
                        driver_action_kind::kEvaluate,
                        driver_action_kind::kEvaluateForImportDefer,
                        driver_action_kind::kEvaluateWithMicrotaskTerminate,
                        driver_action_kind::kGetNamespaceAndAccess,
                        driver_action_kind::kGetDeferNamespaceAndAccess,
                        driver_action_kind::kGetDeferNamespaceAndAccessWithTerminate,
                        driver_action_kind::kDynamicImportJS,
                        driver_action_kind::kDynamicImportDeferJS,
                        driver_action_kind::kDynamicImportSourceJS,
                        driver_action_kind::kResumeTla,
                        driver_action_kind::kDrainMicrotasks,
                        driver_action_kind::kCheckStalledTlaAndGC,
                    ];
                    &raw const t_3
                } as *const DriverActionKind,
                __size_: 13,
            },
        );
        StructOf_DriverActionSpec_0600(ret, t_1.live(), {
            Arbitrary_u8(t_2.p());
            t_2.live()
        });
    }
}

pub unsafe fn AnyModuleGraphSpec(ret: *mut AggregateOfImpl_ModuleGraphSpec_b23a) {
    {
        rt::temp!(t_3, AggregateOfImpl_SourceModuleSpec_d111);
        rt::temp!(t_2, SequenceContainerOfImpl_4edc);
        rt::temp!(t_1, SequenceContainerOfImpl_4edc);
        rt::temp!(t_6, ElementOfImpl_SyntheticModuleKind);
        rt::temp!(t_5, SequenceContainerOfImpl_0fef);
        rt::temp!(t_4, SequenceContainerOfImpl_0fef);
        rt::temp!(t_9, AggregateOfImpl_DriverActionSpec_3f17);
        rt::temp!(t_8, SequenceContainerOfImpl_cccd);
        rt::temp!(t_7, SequenceContainerOfImpl_cccd);
        SequenceContainerOfImpl_4edc::internal_ctor_SequenceContainerOfImpl_4edc_ref_7dc9f(
            t_1.p(),
            ContainerOfImplBase_db18::WithMaxSize(
                ContainerOfImplBase_db18::WithMinSize(
                    {
                        VectorOf_b75a(t_2.p(), {
                            AnySourceModuleSpec(t_3.p());
                            t_3.live()
                        });
                        t_2.live()
                    } as *mut ContainerOfImplBase_db18,
                    2,
                ) as *mut ContainerOfImplBase_db18,
                8,
            ),
        );
        StructOf_ModuleGraphSpec_5663(
            ret,
            t_1.live(),
            {
                SequenceContainerOfImpl_0fef::internal_ctor_SequenceContainerOfImpl_0fef_ref_58f32(
                    t_4.p(),
                    ContainerOfImplBase_eb73::WithMaxSize(
                        ContainerOfImplBase_eb73::WithMinSize(
                            {
                                VectorOf_910e(t_5.p(), {
                                    AnySyntheticModuleKind(t_6.p());
                                    t_6.live()
                                });
                                t_5.live()
                            } as *mut ContainerOfImplBase_eb73,
                            0,
                        ) as *mut ContainerOfImplBase_eb73,
                        2,
                    ),
                );
                t_4.live()
            },
            {
                SequenceContainerOfImpl_cccd::internal_ctor_SequenceContainerOfImpl_cccd_ref_770d9(
                    t_7.p(),
                    ContainerOfImplBase_2a4c::WithMaxSize(
                        ContainerOfImplBase_2a4c::WithMinSize(
                            {
                                VectorOf_4e3b(t_8.p(), {
                                    AnyDriverActionSpec(t_9.p());
                                    t_9.live()
                                });
                                t_8.live()
                            } as *mut ContainerOfImplBase_2a4c,
                            1,
                        ) as *mut ContainerOfImplBase_2a4c,
                        6,
                    ),
                );
                t_7.live()
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphFuzzTest {
    pub base_ModuleGraphTest: ModuleGraphTest,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleGraphFuzzTest_vtable {
    pub destroy: unsafe fn(*mut ModuleGraphFuzzTest),
    pub delete: unsafe fn(*mut ModuleGraphFuzzTest),
    pub SetUp: unsafe fn(*mut ModuleGraphFuzzTest),
    pub TearDown: unsafe fn(*mut ModuleGraphFuzzTest),
    pub TestBody: unsafe fn(*mut ModuleGraphFuzzTest),
    pub Setup: unsafe fn(*mut ModuleGraphFuzzTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ModuleGraphFuzzTest_VTABLE: rt::Const<(
    rt::VTableOf<ModuleGraphFuzzTest_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(ModuleGraphFuzzTest, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModuleGraphFuzzTest_vtable {
            destroy: ModuleGraphFuzzTest::dtor,
            delete: |p0| unsafe {
                ModuleGraphFuzzTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::SetUp(
                    p0 as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::TearDown(
                    p0 as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
                )
            },
            TestBody: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::TestBody(
                    p0 as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
                )
            },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(ModuleGraphFuzzTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(ModuleGraphFuzzTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(ModuleGraphFuzzTest, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(ModuleGraphFuzzTest, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                ModuleGraphFuzzTest::dtor((p0 as *mut u8).sub(offset_of!(ModuleGraphFuzzTest, base_PerFuzzTestFixture))
                    as *mut ModuleGraphFuzzTest)
            },
            delete: |p0| unsafe {
                ModuleGraphFuzzTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(ModuleGraphFuzzTest, base_PerFuzzTestFixture))
                        as *mut ModuleGraphFuzzTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ModuleGraphFuzzTest, base_PerFuzzTestFixture)) as *mut rt::c_void
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::SetUp(
                    (p0 as *mut u8).sub(2360) as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::TearDown(
                    (p0 as *mut u8).sub(2360) as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649
                )
            },
        },
    },
));

static ModuleGraphFuzzTest_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_vtable<ModuleGraphTest, GoogleTestFixtureAdapter_ModuleGraphTest_a649>, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [2360],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapter_vtable::<ModuleGraphTest, GoogleTestFixtureAdapter_ModuleGraphTest_a649> {
            destroy: GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: GoogleTestFixtureAdapter_ModuleGraphTest_a649::SetUp,
            TearDown: GoogleTestFixtureAdapter_ModuleGraphTest_a649::TearDown,
            TestBody: GoogleTestFixtureAdapter_ModuleGraphTest_a649::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTableOf {
        offsets: [-2360, -2360, -2360],
        offset_to_top: -2360,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture))
                        as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::SetUp(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_ModuleGraphTest_a649::TearDown(
                    (p0 as *mut u8)
                        .sub(offset_of!(GoogleTestFixtureAdapter_ModuleGraphTest_a649, base_PerFuzzTestFixture))
                        as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
                )
            },
        },
    },
));
pub static ModuleGraphFuzzTest_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const ModuleGraphFuzzTest_VTABLE.0.0.slots as *const rt::Table,
    &raw const ModuleGraphFuzzTest_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const ModuleGraphFuzzTest_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const ModuleGraphFuzzTest_VTABLE.0.1.slots as *const rt::Table,
]);

impl ModuleGraphFuzzTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::ctor_base(this, ModuleGraphFuzzTest_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_ModuleGraphTest_a649::ctor_base(
            this as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, ModuleGraphFuzzTest_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_ModuleGraphTest_a649::dtor_base(
            this as *mut GoogleTestFixtureAdapter_ModuleGraphTest_a649,
            vtt.add(1),
        );
    }
}

pub static fuzztest_reg___ModuleGraphFuzzTest___FuzzModuleGraph: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___ModuleGraphFuzzTest___FuzzModuleGraph() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_bda9);
        rt::temp!(t_6, AggregateOfImpl_ModuleGraphSpec_b23a);
        rt::temp!(t_1, Registration_168e);
        *RegistrationToken::op_assign_4ada(&mut RegistrationToken { _empty: 0 }, {
            Registration_bda9::WithDomains_0eb6(
                t_1.p(),
                {
                    GetRegistrationWithFixture::<
                        ModuleGraphFuzzTest,
                        internal_DefaultRegistrationBase_47789<ModuleGraphSpec>,
                    >(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"ModuleGraphFuzzTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_4.p(),
                                c"FuzzModuleGraph".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../experimental/fuzztests/modules-fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        1844,
                        rt::MemberFn::new(
                            ModuleGraphTest::FuzzModuleGraph as unsafe fn(*mut ModuleGraphTest, *const ModuleGraphSpec),
                        ),
                    );
                    t_2.live()
                },
                {
                    AnyModuleGraphSpec(t_6.p());
                    t_6.live()
                },
            );
            t_1.live()
        })
    };
}
