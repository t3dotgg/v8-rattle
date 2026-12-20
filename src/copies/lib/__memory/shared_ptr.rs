// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/shared_ptr.h

use crate::gen_::src::inspector::protocol::Runtime::{
    Backend_AwaitPromiseCallback, Backend_CallFunctionOnCallback, Backend_EvaluateCallback, Backend_RunScriptCallback,
};
use crate::imports::{__Cr_lock_589e5, __Cr_unlock_0c795, __get_deleter, __get_sp_mut};
use crate::include::libplatform::libplatform::IdleTaskSupport;
use crate::include::v8_context::Context;
use crate::include::v8_inspector::V8InspectorClient;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::{Allocator, PageAllocator, Platform, TaskPriority};
use crate::include::v8_promise::Promise_Resolver;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmStreaming;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocation_guard::{
    __Cr___allocation_guard_3a6e_c3a6e, __allocation_guard_0739, __allocation_guard_0839, __allocation_guard_15d9,
    __allocation_guard_17de, __allocation_guard_1d9f, __allocation_guard_252f, __allocation_guard_264f,
    __allocation_guard_27dc, __allocation_guard_3003, __allocation_guard_3db0, __allocation_guard_3dfa,
    __allocation_guard_4097, __allocation_guard_49b3, __allocation_guard_6195, __allocation_guard_6806,
    __allocation_guard_6dd2, __allocation_guard_78e4, __allocation_guard_7916, __allocation_guard_7cfb,
    __allocation_guard_816e, __allocation_guard_8590, __allocation_guard_8fad, __allocation_guard_9210,
    __allocation_guard_a1fe, __allocation_guard_acf8, __allocation_guard_b26c, __allocation_guard_c050,
    __allocation_guard_c080, __allocation_guard_c650, __allocation_guard_d2be, __allocation_guard_d683,
    __allocation_guard_e1d4, __allocation_guard_ee67, __allocation_guard_f5f4, __allocation_guard_fa51,
};
use crate::lib::__memory::allocator::{allocator, allocator_UniqueArray_const_u8};
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_Global_Value};
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{
    __Cr___shared_ptr_emplace_Resolver_allocator_Resolver_vtable_3d23e, __shared_ptr_emplace,
    __shared_ptr_emplace_00d4_vtable, __shared_ptr_emplace_05e3_vtable, __shared_ptr_emplace_0df9_vtable,
    __shared_ptr_emplace_19cc, __shared_ptr_emplace_19cc_vtable, __shared_ptr_emplace_2614_vtable,
    __shared_ptr_emplace_35ca_vtable, __shared_ptr_emplace_3784_vtable, __shared_ptr_emplace_3dd8_vtable,
    __shared_ptr_emplace_52b4_vtable, __shared_ptr_emplace_65ea_vtable, __shared_ptr_emplace_6989_vtable,
    __shared_ptr_emplace_8159_vtable, __shared_ptr_emplace_8f17_vtable, __shared_ptr_emplace_9d0a_vtable,
    __shared_ptr_emplace_AsyncCallbacks_4194_vtable, __shared_ptr_emplace_Counters_allocator_Counters_vtable,
    __shared_ptr_emplace_DefaultJobState_f6ca_vtable, __shared_ptr_emplace_Global_Value_b758,
    __shared_ptr_emplace_Global_Value_b758_vtable, __shared_ptr_emplace_InjectedScript_02af_vtable,
    __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_vtable, __shared_ptr_emplace_Recorder_allocator_Recorder_vtable,
    __shared_ptr_emplace_SectionBuffer_f433_vtable, __shared_ptr_emplace_StackFrame_allocator_StackFrame_vtable,
    __shared_ptr_emplace_WasmModule_allocator_WasmModule_vtable, __shared_ptr_emplace_WasmStreaming_68c6_vtable,
    __shared_ptr_emplace_bool_allocator_bool_vtable, __shared_ptr_emplace_c0e1_vtable,
    __shared_ptr_emplace_d581_vtable, __shared_ptr_emplace_dbc6_vtable, __shared_ptr_emplace_ecb4_vtable,
    __shared_ptr_emplace_string_allocator_string_vtable, __shared_ptr_emplace_vector_Chunk_26cb_vtable,
    __shared_ptr_emplace_vector_Chunk_ad4f_vtable, __shared_ptr_emplace_vector_Chunk_bdc7_vtable,
    __shared_ptr_emplace_vector_Chunk_fc5d_vtable, __shared_ptr_emplace_vector_u8_allocator_vector_u8_vtable,
    __shared_ptr_pointer_001c, __shared_ptr_pointer_001c_vtable, __shared_ptr_pointer_099a,
    __shared_ptr_pointer_099a_vtable, __shared_ptr_pointer_0a70, __shared_ptr_pointer_0a70_vtable,
    __shared_ptr_pointer_2e3b, __shared_ptr_pointer_2e3b_vtable, __shared_ptr_pointer_32eb,
    __shared_ptr_pointer_32eb_vtable, __shared_ptr_pointer_3555, __shared_ptr_pointer_3555_vtable,
    __shared_ptr_pointer_3e14, __shared_ptr_pointer_3e14_vtable, __shared_ptr_pointer_42e5,
    __shared_ptr_pointer_42e5_vtable, __shared_ptr_pointer_5c71, __shared_ptr_pointer_5c71_vtable,
    __shared_ptr_pointer_62d0, __shared_ptr_pointer_62d0_vtable, __shared_ptr_pointer_7016,
    __shared_ptr_pointer_7016_vtable, __shared_ptr_pointer_71ef, __shared_ptr_pointer_71ef_vtable,
    __shared_ptr_pointer_7b24, __shared_ptr_pointer_7b24_vtable, __shared_ptr_pointer_8991,
    __shared_ptr_pointer_8991_vtable, __shared_ptr_pointer_8da1, __shared_ptr_pointer_8da1_vtable,
    __shared_ptr_pointer_91e1, __shared_ptr_pointer_91e1_vtable, __shared_ptr_pointer_97fc,
    __shared_ptr_pointer_97fc_vtable, __shared_ptr_pointer_9833, __shared_ptr_pointer_9833_vtable,
    __shared_ptr_pointer_BackingStore_ptr_3c1f, __shared_ptr_pointer_BackingStore_ptr_3c1f_vtable,
    __shared_ptr_pointer_CancelToken_ptr_aa3d, __shared_ptr_pointer_CancelToken_ptr_aa3d_vtable,
    __shared_ptr_pointer_Collator_ptr_0828, __shared_ptr_pointer_Collator_ptr_0828_vtable,
    __shared_ptr_pointer_Coverage_ptr_c6c3, __shared_ptr_pointer_Coverage_ptr_c6c3_vtable,
    __shared_ptr_pointer_Duration_ptr_5809, __shared_ptr_pointer_Duration_ptr_5809_vtable,
    __shared_ptr_pointer_FastApiData_ptr_b585, __shared_ptr_pointer_FastApiData_ptr_b585_vtable,
    __shared_ptr_pointer_Instant_ptr_822d, __shared_ptr_pointer_Instant_ptr_822d_vtable,
    __shared_ptr_pointer_JSHeapBroker_ptr_856b, __shared_ptr_pointer_JSHeapBroker_ptr_856b_vtable,
    __shared_ptr_pointer_Locale_ptr_4ded, __shared_ptr_pointer_Locale_ptr_4ded_vtable,
    __shared_ptr_pointer_NativeModule_ptr_a4b4, __shared_ptr_pointer_NativeModule_ptr_a4b4_vtable,
    __shared_ptr_pointer_PlainDate_ptr_93a6, __shared_ptr_pointer_PlainDate_ptr_93a6_vtable,
    __shared_ptr_pointer_PlainTime_ptr_8013, __shared_ptr_pointer_PlainTime_ptr_8013_vtable, __shared_ptr_pointer_a244,
    __shared_ptr_pointer_a244_vtable, __shared_ptr_pointer_ac3c, __shared_ptr_pointer_ac3c_vtable,
    __shared_ptr_pointer_c37f, __shared_ptr_pointer_c37f_vtable, __shared_ptr_pointer_d3b9,
    __shared_ptr_pointer_d3b9_vtable, __shared_ptr_pointer_d801, __shared_ptr_pointer_d801_vtable,
    __shared_ptr_pointer_ecfa, __shared_ptr_pointer_ecfa_vtable, __shared_ptr_pointer_f6b5,
    __shared_ptr_pointer_f6b5_vtable, __shared_ptr_pointer_i8_ptr_822f, __shared_ptr_pointer_i8_ptr_822f_vtable,
    __shared_ptr_pointer_vector_u8_ptr_2732, __shared_ptr_pointer_vector_u8_ptr_2732_vtable, enable_shared_from_this,
    shared_ptr, shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_62d1,
    shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_cee9,
    shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_e890,
    shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_f1cc, shared_ptr_FastApiData_array,
    shared_ptr_Global_Value, shared_ptr_UniqueArray_const_u8, shared_ptr___shared_ptr_default_delete,
    shared_ptr_const_i8_array, weak_ptr,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_default_delete_c09b7, __Cr_unique_ptr_8dd9_98dd9,
    __Cr_unique_ptr_BackingStore_43bf7, __Cr_unique_ptr_JobTask_1a2db, unique_ptr_4a63, unique_ptr_5659,
    unique_ptr_AsyncCompilationResolver, unique_ptr_AsyncStackTrace, unique_ptr_BreakIterator, unique_ptr_CancelToken,
    unique_ptr_Collator, unique_ptr_CompilationStatistics, unique_ptr_Coverage, unique_ptr_DateIntervalFormat,
    unique_ptr_DisplayNamesInternal, unique_ptr_Duration, unique_ptr_FastApiData,
    unique_ptr_IncrementalMarkingSchedule, unique_ptr_InspectedContext, unique_ptr_Instant, unique_ptr_JSHeapBroker,
    unique_ptr_ListFormatter, unique_ptr_Locale, unique_ptr_NativeModule, unique_ptr_PlainDate,
    unique_ptr_PlainDateTime, unique_ptr_PlainMonthDay, unique_ptr_PlainTime, unique_ptr_PlainYearMonth,
    unique_ptr_PluralRulesInternal, unique_ptr_SimpleDateFormat, unique_ptr_StreamingDecoder,
    unique_ptr_V8DebuggerScript, unique_ptr_V8InspectorSessionImpl, unique_ptr_V8StackTraceImpl,
    unique_ptr_VirtualAddressSpacePageAllocator, unique_ptr_WasmStreamingImpl, unique_ptr_ZonedDateTime,
    unique_ptr___empty_state_i8, unique_ptr_f295, unique_ptr_i8_array, unique_ptr_vector_u8,
};
use crate::lib::__vector::vector::{
    __Cr_vector_Chunk_72ce0, __Cr_vector_Chunk_9d677, __Cr_vector_Chunk_a85c2, __Cr_vector_Chunk_c13ac, vector_JsType,
};
use crate::lib::regex::__empty_state_i8;
use crate::lib::string::string;
use crate::lib::third_party::icu::source::common::unicode::brkiter::BreakIterator;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::udisplaycontext::UDisplayContext;
use crate::lib::third_party::icu::source::common::unicode::uobject::UMemory;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::lib::third_party::icu::source::i18n::unicode::dtitvfmt::DateIntervalFormat;
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::ListFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::numfmt::NumberFormat;
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::RelativeDateTimeFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
use crate::lib::third_party::icu::source::i18n::unicode::ureldatefmt::UDateRelativeDateTimeFormatterStyle;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::lib::typeinfo::type_info;
use crate::src::base::platform::platform::Thread_Priority;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::base::virtual_address_space_page_allocator::VirtualAddressSpacePageAllocator;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::osr::OsrHelper;
use crate::src::debug::debug_coverage::Coverage;
use crate::src::diagnostics::compilation_statistics::CompilationStatistics;
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::cppgc_js::cpp_heap::CppgcPlatformAdapter;
use crate::src::inspector::injected_script::{EvaluateCallback, InjectedScript};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_AsyncCallbacks;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl_EvaluateScope_CancelToken;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_runtime_agent_impl::EvaluateCallbackWrapper;
use crate::src::inspector::v8_stack_trace_impl::{AsyncStackTrace, StackFrame, V8StackTraceImpl};
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
use crate::src::libplatform::default_job::DefaultJobState;
use crate::src::libplatform::default_worker_threads_task_runner::DefaultWorkerThreadsTaskRunner;
use crate::src::logging::counters::Counters;
use crate::src::logging::metrics::Recorder;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_display_names::DisplayNamesInternal;
use crate::src::objects::js_plural_rules_internal::PluralRulesInternal;
use crate::src::objects::string::String_;
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::sandbox::sandbox::{DefaultInSandboxAllocator, Sandbox};
use crate::src::tasks::operations_barrier::OperationsBarrier;
use crate::src::wasm::streaming_decoder::{StreamingDecoder, StreamingDecoder_SectionBuffer};
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
use crate::src::wasm::wasm_code_manager::{FastApiData, NativeModule, NativeModuleWireBytesStorage};
use crate::src::wasm::wasm_engine::CompilationResultResolver;
use crate::src::wasm::wasm_js::{
    AsyncCompilationResolver, AsyncInstantiateCompileResultResolver, WasmModuleCompilation_Impl_Resolver,
};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperHandle;

unsafe extern "C" fn __shared_ptr_pointer_i8_ptr_822f_VTABLE_0(p0: *mut __shared_ptr_pointer_i8_ptr_822f) {
    __shared_ptr_pointer_i8_ptr_822f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_i8_ptr_822f_VTABLE_1(p0: *mut __shared_ptr_pointer_i8_ptr_822f) {
    __shared_ptr_pointer_i8_ptr_822f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_i8_ptr_822f_VTABLE_2(p0: *mut __shared_ptr_pointer_i8_ptr_822f) {
    __shared_ptr_pointer_i8_ptr_822f::__Cr___on_zero_shared_8eb3d(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_i8_ptr_822f_VTABLE_3(
    p0: *const __shared_ptr_pointer_i8_ptr_822f,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_i8_ptr_822f_VTABLE_4(p0: *mut __shared_ptr_pointer_i8_ptr_822f) {
    __shared_ptr_pointer_i8_ptr_822f::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_i8_ptr_822f_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_i8_ptr_822f_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_i8_ptr_822f_vtable {
            destroy: __shared_ptr_pointer_i8_ptr_822f_VTABLE_0,
            delete: __shared_ptr_pointer_i8_ptr_822f_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_i8_ptr_822f_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_i8_ptr_822f_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_i8_ptr_822f_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_62d0_VTABLE_0(p0: *mut __shared_ptr_pointer_62d0) {
    __shared_ptr_pointer_62d0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_62d0_VTABLE_1(p0: *mut __shared_ptr_pointer_62d0) {
    __shared_ptr_pointer_62d0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_62d0_VTABLE_2(p0: *mut __shared_ptr_pointer_62d0) {
    __shared_ptr_pointer_62d0::__Cr___on_zero_shared_a15dd(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_62d0_VTABLE_3(
    p0: *const __shared_ptr_pointer_62d0,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_62d0_VTABLE_4(p0: *mut __shared_ptr_pointer_62d0) {
    __shared_ptr_pointer_62d0::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_62d0_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_62d0_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_62d0_vtable {
            destroy: __shared_ptr_pointer_62d0_VTABLE_0,
            delete: __shared_ptr_pointer_62d0_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_62d0_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_62d0_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_62d0_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_0a70_VTABLE_0(p0: *mut __shared_ptr_pointer_0a70) {
    __shared_ptr_pointer_0a70::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_0a70_VTABLE_1(p0: *mut __shared_ptr_pointer_0a70) {
    __shared_ptr_pointer_0a70::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_0a70_VTABLE_2(p0: *mut __shared_ptr_pointer_0a70) {
    __shared_ptr_pointer_0a70::__Cr___on_zero_shared_9eaf9(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_0a70_VTABLE_3(
    p0: *const __shared_ptr_pointer_0a70,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_0a70_VTABLE_4(p0: *mut __shared_ptr_pointer_0a70) {
    __shared_ptr_pointer_0a70::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_0a70_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_0a70_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_0a70_vtable {
            destroy: __shared_ptr_pointer_0a70_VTABLE_0,
            delete: __shared_ptr_pointer_0a70_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_0a70_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_0a70_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_0a70_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_Collator_ptr_0828_VTABLE_0(p0: *mut __shared_ptr_pointer_Collator_ptr_0828) {
    __shared_ptr_pointer_Collator_ptr_0828::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Collator_ptr_0828_VTABLE_1(p0: *mut __shared_ptr_pointer_Collator_ptr_0828) {
    __shared_ptr_pointer_Collator_ptr_0828::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Collator_ptr_0828_VTABLE_2(p0: *mut __shared_ptr_pointer_Collator_ptr_0828) {
    __shared_ptr_pointer_Collator_ptr_0828::__Cr___on_zero_shared_57454(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Collator_ptr_0828_VTABLE_3(
    p0: *const __shared_ptr_pointer_Collator_ptr_0828,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_Collator_ptr_0828_VTABLE_4(p0: *mut __shared_ptr_pointer_Collator_ptr_0828) {
    __shared_ptr_pointer_Collator_ptr_0828::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_Collator_ptr_0828_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_Collator_ptr_0828_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_Collator_ptr_0828_vtable {
        destroy: __shared_ptr_pointer_Collator_ptr_0828_VTABLE_0,
        delete: __shared_ptr_pointer_Collator_ptr_0828_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_Collator_ptr_0828_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_Collator_ptr_0828_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_Collator_ptr_0828_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_71ef_VTABLE_0(p0: *mut __shared_ptr_pointer_71ef) {
    __shared_ptr_pointer_71ef::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_71ef_VTABLE_1(p0: *mut __shared_ptr_pointer_71ef) {
    __shared_ptr_pointer_71ef::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_71ef_VTABLE_2(p0: *mut __shared_ptr_pointer_71ef) {
    __shared_ptr_pointer_71ef::__Cr___on_zero_shared_d050d(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_71ef_VTABLE_3(
    p0: *const __shared_ptr_pointer_71ef,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_71ef_VTABLE_4(p0: *mut __shared_ptr_pointer_71ef) {
    __shared_ptr_pointer_71ef::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_71ef_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_71ef_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_71ef_vtable {
            destroy: __shared_ptr_pointer_71ef_VTABLE_0,
            delete: __shared_ptr_pointer_71ef_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_71ef_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_71ef_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_71ef_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_a244_VTABLE_0(p0: *mut __shared_ptr_pointer_a244) {
    __shared_ptr_pointer_a244::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_a244_VTABLE_1(p0: *mut __shared_ptr_pointer_a244) {
    __shared_ptr_pointer_a244::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_a244_VTABLE_2(p0: *mut __shared_ptr_pointer_a244) {
    __shared_ptr_pointer_a244::__Cr___on_zero_shared_59a15(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_a244_VTABLE_3(
    p0: *const __shared_ptr_pointer_a244,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_a244_VTABLE_4(p0: *mut __shared_ptr_pointer_a244) {
    __shared_ptr_pointer_a244::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_a244_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_a244_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_a244_vtable {
            destroy: __shared_ptr_pointer_a244_VTABLE_0,
            delete: __shared_ptr_pointer_a244_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_a244_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_a244_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_a244_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_0(p0: *mut __shared_ptr_pointer_Locale_ptr_4ded) {
    __shared_ptr_pointer_Locale_ptr_4ded::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_1(p0: *mut __shared_ptr_pointer_Locale_ptr_4ded) {
    __shared_ptr_pointer_Locale_ptr_4ded::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_2(p0: *mut __shared_ptr_pointer_Locale_ptr_4ded) {
    __shared_ptr_pointer_Locale_ptr_4ded::__Cr___on_zero_shared_fc61f(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_3(
    p0: *const __shared_ptr_pointer_Locale_ptr_4ded,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_4(p0: *mut __shared_ptr_pointer_Locale_ptr_4ded) {
    __shared_ptr_pointer_Locale_ptr_4ded::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_Locale_ptr_4ded_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_Locale_ptr_4ded_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_Locale_ptr_4ded_vtable {
        destroy: __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_0,
        delete: __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_9833_VTABLE_0(p0: *mut __shared_ptr_pointer_9833) {
    __shared_ptr_pointer_9833::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_9833_VTABLE_1(p0: *mut __shared_ptr_pointer_9833) {
    __shared_ptr_pointer_9833::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_9833_VTABLE_2(p0: *mut __shared_ptr_pointer_9833) {
    __shared_ptr_pointer_9833::__Cr___on_zero_shared_35703(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_9833_VTABLE_3(
    p0: *const __shared_ptr_pointer_9833,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_9833_VTABLE_4(p0: *mut __shared_ptr_pointer_9833) {
    __shared_ptr_pointer_9833::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_9833_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_9833_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_9833_vtable {
            destroy: __shared_ptr_pointer_9833_VTABLE_0,
            delete: __shared_ptr_pointer_9833_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_9833_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_9833_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_9833_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_8991_VTABLE_0(p0: *mut __shared_ptr_pointer_8991) {
    __shared_ptr_pointer_8991::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_8991_VTABLE_1(p0: *mut __shared_ptr_pointer_8991) {
    __shared_ptr_pointer_8991::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_8991_VTABLE_2(p0: *mut __shared_ptr_pointer_8991) {
    __shared_ptr_pointer_8991::__Cr___on_zero_shared_44fcd(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_8991_VTABLE_3(
    p0: *const __shared_ptr_pointer_8991,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_8991_VTABLE_4(p0: *mut __shared_ptr_pointer_8991) {
    __shared_ptr_pointer_8991::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_8991_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_8991_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_8991_vtable {
            destroy: __shared_ptr_pointer_8991_VTABLE_0,
            delete: __shared_ptr_pointer_8991_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_8991_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_8991_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_8991_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE_0(
    p0: *mut __shared_ptr_pointer_vector_u8_ptr_2732,
) {
    __shared_ptr_pointer_vector_u8_ptr_2732::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE_1(
    p0: *mut __shared_ptr_pointer_vector_u8_ptr_2732,
) {
    __shared_ptr_pointer_vector_u8_ptr_2732::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE_2(
    p0: *mut __shared_ptr_pointer_vector_u8_ptr_2732,
) {
    __shared_ptr_pointer_vector_u8_ptr_2732::__Cr___on_zero_shared_1107c(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE_3(
    p0: *const __shared_ptr_pointer_vector_u8_ptr_2732,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE_4(
    p0: *mut __shared_ptr_pointer_vector_u8_ptr_2732,
) {
    __shared_ptr_pointer_vector_u8_ptr_2732::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_vector_u8_ptr_2732_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_vector_u8_ptr_2732_vtable {
        destroy: __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE_0,
        delete: __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_Duration_ptr_5809_VTABLE_0(p0: *mut __shared_ptr_pointer_Duration_ptr_5809) {
    __shared_ptr_pointer_Duration_ptr_5809::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Duration_ptr_5809_VTABLE_1(p0: *mut __shared_ptr_pointer_Duration_ptr_5809) {
    __shared_ptr_pointer_Duration_ptr_5809::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Duration_ptr_5809_VTABLE_2(p0: *mut __shared_ptr_pointer_Duration_ptr_5809) {
    __shared_ptr_pointer_Duration_ptr_5809::__Cr___on_zero_shared_2bc30(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Duration_ptr_5809_VTABLE_3(
    p0: *const __shared_ptr_pointer_Duration_ptr_5809,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_Duration_ptr_5809_VTABLE_4(p0: *mut __shared_ptr_pointer_Duration_ptr_5809) {
    __shared_ptr_pointer_Duration_ptr_5809::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_Duration_ptr_5809_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_Duration_ptr_5809_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_Duration_ptr_5809_vtable {
        destroy: __shared_ptr_pointer_Duration_ptr_5809_VTABLE_0,
        delete: __shared_ptr_pointer_Duration_ptr_5809_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_Duration_ptr_5809_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_Duration_ptr_5809_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_Duration_ptr_5809_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_Instant_ptr_822d_VTABLE_0(p0: *mut __shared_ptr_pointer_Instant_ptr_822d) {
    __shared_ptr_pointer_Instant_ptr_822d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Instant_ptr_822d_VTABLE_1(p0: *mut __shared_ptr_pointer_Instant_ptr_822d) {
    __shared_ptr_pointer_Instant_ptr_822d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Instant_ptr_822d_VTABLE_2(p0: *mut __shared_ptr_pointer_Instant_ptr_822d) {
    __shared_ptr_pointer_Instant_ptr_822d::__Cr___on_zero_shared_b0608(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Instant_ptr_822d_VTABLE_3(
    p0: *const __shared_ptr_pointer_Instant_ptr_822d,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_Instant_ptr_822d_VTABLE_4(p0: *mut __shared_ptr_pointer_Instant_ptr_822d) {
    __shared_ptr_pointer_Instant_ptr_822d::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_Instant_ptr_822d_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_Instant_ptr_822d_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_Instant_ptr_822d_vtable {
        destroy: __shared_ptr_pointer_Instant_ptr_822d_VTABLE_0,
        delete: __shared_ptr_pointer_Instant_ptr_822d_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_Instant_ptr_822d_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_Instant_ptr_822d_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_Instant_ptr_822d_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE_0(
    p0: *mut __shared_ptr_pointer_PlainDate_ptr_93a6,
) {
    __shared_ptr_pointer_PlainDate_ptr_93a6::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE_1(
    p0: *mut __shared_ptr_pointer_PlainDate_ptr_93a6,
) {
    __shared_ptr_pointer_PlainDate_ptr_93a6::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE_2(
    p0: *mut __shared_ptr_pointer_PlainDate_ptr_93a6,
) {
    __shared_ptr_pointer_PlainDate_ptr_93a6::__Cr___on_zero_shared_326ae(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE_3(
    p0: *const __shared_ptr_pointer_PlainDate_ptr_93a6,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE_4(
    p0: *mut __shared_ptr_pointer_PlainDate_ptr_93a6,
) {
    __shared_ptr_pointer_PlainDate_ptr_93a6::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_PlainDate_ptr_93a6_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_PlainDate_ptr_93a6_vtable {
        destroy: __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE_0,
        delete: __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_7b24_VTABLE_0(p0: *mut __shared_ptr_pointer_7b24) {
    __shared_ptr_pointer_7b24::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_7b24_VTABLE_1(p0: *mut __shared_ptr_pointer_7b24) {
    __shared_ptr_pointer_7b24::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_7b24_VTABLE_2(p0: *mut __shared_ptr_pointer_7b24) {
    __shared_ptr_pointer_7b24::__Cr___on_zero_shared_c8623(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_7b24_VTABLE_3(
    p0: *const __shared_ptr_pointer_7b24,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_7b24_VTABLE_4(p0: *mut __shared_ptr_pointer_7b24) {
    __shared_ptr_pointer_7b24::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_7b24_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_7b24_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_7b24_vtable {
            destroy: __shared_ptr_pointer_7b24_VTABLE_0,
            delete: __shared_ptr_pointer_7b24_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_7b24_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_7b24_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_7b24_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_d801_VTABLE_0(p0: *mut __shared_ptr_pointer_d801) {
    __shared_ptr_pointer_d801::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_d801_VTABLE_1(p0: *mut __shared_ptr_pointer_d801) {
    __shared_ptr_pointer_d801::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_d801_VTABLE_2(p0: *mut __shared_ptr_pointer_d801) {
    __shared_ptr_pointer_d801::__Cr___on_zero_shared_61882(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_d801_VTABLE_3(
    p0: *const __shared_ptr_pointer_d801,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_d801_VTABLE_4(p0: *mut __shared_ptr_pointer_d801) {
    __shared_ptr_pointer_d801::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_d801_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_d801_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_d801_vtable {
            destroy: __shared_ptr_pointer_d801_VTABLE_0,
            delete: __shared_ptr_pointer_d801_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_d801_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_d801_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_d801_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE_0(
    p0: *mut __shared_ptr_pointer_PlainTime_ptr_8013,
) {
    __shared_ptr_pointer_PlainTime_ptr_8013::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE_1(
    p0: *mut __shared_ptr_pointer_PlainTime_ptr_8013,
) {
    __shared_ptr_pointer_PlainTime_ptr_8013::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE_2(
    p0: *mut __shared_ptr_pointer_PlainTime_ptr_8013,
) {
    __shared_ptr_pointer_PlainTime_ptr_8013::__Cr___on_zero_shared_92d47(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE_3(
    p0: *const __shared_ptr_pointer_PlainTime_ptr_8013,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE_4(
    p0: *mut __shared_ptr_pointer_PlainTime_ptr_8013,
) {
    __shared_ptr_pointer_PlainTime_ptr_8013::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_PlainTime_ptr_8013_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_PlainTime_ptr_8013_vtable {
        destroy: __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE_0,
        delete: __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_97fc_VTABLE_0(p0: *mut __shared_ptr_pointer_97fc) {
    __shared_ptr_pointer_97fc::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_97fc_VTABLE_1(p0: *mut __shared_ptr_pointer_97fc) {
    __shared_ptr_pointer_97fc::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_97fc_VTABLE_2(p0: *mut __shared_ptr_pointer_97fc) {
    __shared_ptr_pointer_97fc::__Cr___on_zero_shared_cd70d(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_97fc_VTABLE_3(
    p0: *const __shared_ptr_pointer_97fc,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_97fc_VTABLE_4(p0: *mut __shared_ptr_pointer_97fc) {
    __shared_ptr_pointer_97fc::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_97fc_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_97fc_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_97fc_vtable {
            destroy: __shared_ptr_pointer_97fc_VTABLE_0,
            delete: __shared_ptr_pointer_97fc_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_97fc_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_97fc_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_97fc_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_2e3b_VTABLE_0(p0: *mut __shared_ptr_pointer_2e3b) {
    __shared_ptr_pointer_2e3b::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_2e3b_VTABLE_1(p0: *mut __shared_ptr_pointer_2e3b) {
    __shared_ptr_pointer_2e3b::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_2e3b_VTABLE_2(p0: *mut __shared_ptr_pointer_2e3b) {
    __shared_ptr_pointer_2e3b::__Cr___on_zero_shared_a077a(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_2e3b_VTABLE_3(
    p0: *const __shared_ptr_pointer_2e3b,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_2e3b_VTABLE_4(p0: *mut __shared_ptr_pointer_2e3b) {
    __shared_ptr_pointer_2e3b::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_2e3b_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_2e3b_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_2e3b_vtable {
            destroy: __shared_ptr_pointer_2e3b_VTABLE_0,
            delete: __shared_ptr_pointer_2e3b_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_2e3b_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_2e3b_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_2e3b_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_91e1_VTABLE_0(p0: *mut __shared_ptr_pointer_91e1) {
    __shared_ptr_pointer_91e1::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_91e1_VTABLE_1(p0: *mut __shared_ptr_pointer_91e1) {
    __shared_ptr_pointer_91e1::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_91e1_VTABLE_2(p0: *mut __shared_ptr_pointer_91e1) {
    __shared_ptr_pointer_91e1::__Cr___on_zero_shared_3219d(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_91e1_VTABLE_3(
    p0: *const __shared_ptr_pointer_91e1,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_91e1_VTABLE_4(p0: *mut __shared_ptr_pointer_91e1) {
    __shared_ptr_pointer_91e1::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_91e1_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_91e1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_91e1_vtable {
            destroy: __shared_ptr_pointer_91e1_VTABLE_0,
            delete: __shared_ptr_pointer_91e1_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_91e1_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_91e1_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_91e1_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_3e14_VTABLE_0(p0: *mut __shared_ptr_pointer_3e14) {
    __shared_ptr_pointer_3e14::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_3e14_VTABLE_1(p0: *mut __shared_ptr_pointer_3e14) {
    __shared_ptr_pointer_3e14::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_3e14_VTABLE_2(p0: *mut __shared_ptr_pointer_3e14) {
    __shared_ptr_pointer_3e14::__Cr___on_zero_shared_b1af4(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_3e14_VTABLE_3(
    p0: *const __shared_ptr_pointer_3e14,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_3e14_VTABLE_4(p0: *mut __shared_ptr_pointer_3e14) {
    __shared_ptr_pointer_3e14::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_3e14_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_3e14_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_3e14_vtable {
            destroy: __shared_ptr_pointer_3e14_VTABLE_0,
            delete: __shared_ptr_pointer_3e14_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_3e14_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_3e14_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_3e14_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE_0(
    p0: *mut __shared_ptr_pointer_BackingStore_ptr_3c1f,
) {
    __shared_ptr_pointer_BackingStore_ptr_3c1f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE_1(
    p0: *mut __shared_ptr_pointer_BackingStore_ptr_3c1f,
) {
    __shared_ptr_pointer_BackingStore_ptr_3c1f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE_2(
    p0: *mut __shared_ptr_pointer_BackingStore_ptr_3c1f,
) {
    __shared_ptr_pointer_BackingStore_ptr_3c1f::__Cr___on_zero_shared_06a0e(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE_3(
    p0: *const __shared_ptr_pointer_BackingStore_ptr_3c1f,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE_4(
    p0: *mut __shared_ptr_pointer_BackingStore_ptr_3c1f,
) {
    __shared_ptr_pointer_BackingStore_ptr_3c1f::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_BackingStore_ptr_3c1f_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_BackingStore_ptr_3c1f_vtable {
        destroy: __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE_0,
        delete: __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_099a_VTABLE_0(p0: *mut __shared_ptr_pointer_099a) {
    __shared_ptr_pointer_099a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_099a_VTABLE_1(p0: *mut __shared_ptr_pointer_099a) {
    __shared_ptr_pointer_099a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_099a_VTABLE_2(p0: *mut __shared_ptr_pointer_099a) {
    __shared_ptr_pointer_099a::__Cr___on_zero_shared_b1a4e(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_099a_VTABLE_3(
    p0: *const __shared_ptr_pointer_099a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_099a_VTABLE_4(p0: *mut __shared_ptr_pointer_099a) {
    __shared_ptr_pointer_099a::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_099a_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_099a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_099a_vtable {
            destroy: __shared_ptr_pointer_099a_VTABLE_0,
            delete: __shared_ptr_pointer_099a_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_099a_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_099a_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_099a_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_0(p0: *mut __shared_ptr_pointer_Coverage_ptr_c6c3) {
    __shared_ptr_pointer_Coverage_ptr_c6c3::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_1(p0: *mut __shared_ptr_pointer_Coverage_ptr_c6c3) {
    __shared_ptr_pointer_Coverage_ptr_c6c3::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_2(p0: *mut __shared_ptr_pointer_Coverage_ptr_c6c3) {
    __shared_ptr_pointer_Coverage_ptr_c6c3::__Cr___on_zero_shared_99eca(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_3(
    p0: *const __shared_ptr_pointer_Coverage_ptr_c6c3,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_4(p0: *mut __shared_ptr_pointer_Coverage_ptr_c6c3) {
    __shared_ptr_pointer_Coverage_ptr_c6c3::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_Coverage_ptr_c6c3_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_Coverage_ptr_c6c3_vtable {
        destroy: __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_0,
        delete: __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_f6b5_VTABLE_0(p0: *mut __shared_ptr_pointer_f6b5) {
    __shared_ptr_pointer_f6b5::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f6b5_VTABLE_1(p0: *mut __shared_ptr_pointer_f6b5) {
    __shared_ptr_pointer_f6b5::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_f6b5_VTABLE_2(p0: *mut __shared_ptr_pointer_f6b5) {
    __shared_ptr_pointer_f6b5::__Cr___on_zero_shared_c8788(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f6b5_VTABLE_3(
    p0: *const __shared_ptr_pointer_f6b5,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_f6b5_VTABLE_4(p0: *mut __shared_ptr_pointer_f6b5) {
    __shared_ptr_pointer_f6b5::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_f6b5_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_f6b5_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_f6b5_vtable {
            destroy: __shared_ptr_pointer_f6b5_VTABLE_0,
            delete: __shared_ptr_pointer_f6b5_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_f6b5_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_f6b5_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_f6b5_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_ac3c_VTABLE_0(p0: *mut __shared_ptr_pointer_ac3c) {
    __shared_ptr_pointer_ac3c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ac3c_VTABLE_1(p0: *mut __shared_ptr_pointer_ac3c) {
    __shared_ptr_pointer_ac3c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_ac3c_VTABLE_2(p0: *mut __shared_ptr_pointer_ac3c) {
    __shared_ptr_pointer_ac3c::__Cr___on_zero_shared_684bf(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ac3c_VTABLE_3(
    p0: *const __shared_ptr_pointer_ac3c,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_ac3c_VTABLE_4(p0: *mut __shared_ptr_pointer_ac3c) {
    __shared_ptr_pointer_ac3c::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_ac3c_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_ac3c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_ac3c_vtable {
            destroy: __shared_ptr_pointer_ac3c_VTABLE_0,
            delete: __shared_ptr_pointer_ac3c_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_ac3c_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_ac3c_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_ac3c_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE_0(
    p0: *mut __shared_ptr_pointer_JSHeapBroker_ptr_856b,
) {
    __shared_ptr_pointer_JSHeapBroker_ptr_856b::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE_1(
    p0: *mut __shared_ptr_pointer_JSHeapBroker_ptr_856b,
) {
    __shared_ptr_pointer_JSHeapBroker_ptr_856b::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE_2(
    p0: *mut __shared_ptr_pointer_JSHeapBroker_ptr_856b,
) {
    __shared_ptr_pointer_JSHeapBroker_ptr_856b::__Cr___on_zero_shared_6ea0a(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE_3(
    p0: *const __shared_ptr_pointer_JSHeapBroker_ptr_856b,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE_4(
    p0: *mut __shared_ptr_pointer_JSHeapBroker_ptr_856b,
) {
    __shared_ptr_pointer_JSHeapBroker_ptr_856b::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_JSHeapBroker_ptr_856b_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_JSHeapBroker_ptr_856b_vtable {
        destroy: __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE_0,
        delete: __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE_0(
    p0: *mut __shared_ptr_pointer_FastApiData_ptr_b585,
) {
    __shared_ptr_pointer_FastApiData_ptr_b585::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE_1(
    p0: *mut __shared_ptr_pointer_FastApiData_ptr_b585,
) {
    __shared_ptr_pointer_FastApiData_ptr_b585::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE_2(
    p0: *mut __shared_ptr_pointer_FastApiData_ptr_b585,
) {
    __shared_ptr_pointer_FastApiData_ptr_b585::__Cr___on_zero_shared_8eb3d(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE_3(
    p0: *const __shared_ptr_pointer_FastApiData_ptr_b585,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE_4(
    p0: *mut __shared_ptr_pointer_FastApiData_ptr_b585,
) {
    __shared_ptr_pointer_FastApiData_ptr_b585::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_FastApiData_ptr_b585_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_FastApiData_ptr_b585_vtable {
        destroy: __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE_0,
        delete: __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE_0(
    p0: *mut __shared_ptr_pointer_NativeModule_ptr_a4b4,
) {
    __shared_ptr_pointer_NativeModule_ptr_a4b4::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE_1(
    p0: *mut __shared_ptr_pointer_NativeModule_ptr_a4b4,
) {
    __shared_ptr_pointer_NativeModule_ptr_a4b4::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE_2(
    p0: *mut __shared_ptr_pointer_NativeModule_ptr_a4b4,
) {
    __shared_ptr_pointer_NativeModule_ptr_a4b4::__Cr___on_zero_shared_0738a(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE_3(
    p0: *const __shared_ptr_pointer_NativeModule_ptr_a4b4,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE_4(
    p0: *mut __shared_ptr_pointer_NativeModule_ptr_a4b4,
) {
    __shared_ptr_pointer_NativeModule_ptr_a4b4::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_NativeModule_ptr_a4b4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_NativeModule_ptr_a4b4_vtable {
        destroy: __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE_0,
        delete: __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_5c71_VTABLE_0(p0: *mut __shared_ptr_pointer_5c71) {
    __shared_ptr_pointer_5c71::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5c71_VTABLE_1(p0: *mut __shared_ptr_pointer_5c71) {
    __shared_ptr_pointer_5c71::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_5c71_VTABLE_2(p0: *mut __shared_ptr_pointer_5c71) {
    __shared_ptr_pointer_5c71::__Cr___on_zero_shared_c0242(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5c71_VTABLE_3(
    p0: *const __shared_ptr_pointer_5c71,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_5c71_VTABLE_4(p0: *mut __shared_ptr_pointer_5c71) {
    __shared_ptr_pointer_5c71::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_5c71_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_5c71_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_5c71_vtable {
            destroy: __shared_ptr_pointer_5c71_VTABLE_0,
            delete: __shared_ptr_pointer_5c71_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_5c71_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_5c71_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_5c71_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_32eb_VTABLE_0(p0: *mut __shared_ptr_pointer_32eb) {
    __shared_ptr_pointer_32eb::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_32eb_VTABLE_1(p0: *mut __shared_ptr_pointer_32eb) {
    __shared_ptr_pointer_32eb::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_32eb_VTABLE_2(p0: *mut __shared_ptr_pointer_32eb) {
    __shared_ptr_pointer_32eb::__Cr___on_zero_shared_cb0f3(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_32eb_VTABLE_3(
    p0: *const __shared_ptr_pointer_32eb,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_32eb_VTABLE_4(p0: *mut __shared_ptr_pointer_32eb) {
    __shared_ptr_pointer_32eb::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_32eb_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_32eb_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_32eb_vtable {
            destroy: __shared_ptr_pointer_32eb_VTABLE_0,
            delete: __shared_ptr_pointer_32eb_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_32eb_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_32eb_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_32eb_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_3555_VTABLE_0(p0: *mut __shared_ptr_pointer_3555) {
    __shared_ptr_pointer_3555::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_3555_VTABLE_1(p0: *mut __shared_ptr_pointer_3555) {
    __shared_ptr_pointer_3555::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_3555_VTABLE_2(p0: *mut __shared_ptr_pointer_3555) {
    __shared_ptr_pointer_3555::__Cr___on_zero_shared_cb0f3(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_3555_VTABLE_3(
    p0: *const __shared_ptr_pointer_3555,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_3555_VTABLE_4(p0: *mut __shared_ptr_pointer_3555) {
    __shared_ptr_pointer_3555::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_3555_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_3555_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_3555_vtable {
            destroy: __shared_ptr_pointer_3555_VTABLE_0,
            delete: __shared_ptr_pointer_3555_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_3555_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_3555_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_3555_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_42e5_VTABLE_0(p0: *mut __shared_ptr_pointer_42e5) {
    __shared_ptr_pointer_42e5::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_42e5_VTABLE_1(p0: *mut __shared_ptr_pointer_42e5) {
    __shared_ptr_pointer_42e5::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_42e5_VTABLE_2(p0: *mut __shared_ptr_pointer_42e5) {
    __shared_ptr_pointer_42e5::__Cr___on_zero_shared_cb0f3(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_42e5_VTABLE_3(
    p0: *const __shared_ptr_pointer_42e5,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_42e5_VTABLE_4(p0: *mut __shared_ptr_pointer_42e5) {
    __shared_ptr_pointer_42e5::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_42e5_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_42e5_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_42e5_vtable {
            destroy: __shared_ptr_pointer_42e5_VTABLE_0,
            delete: __shared_ptr_pointer_42e5_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_42e5_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_42e5_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_42e5_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_001c_VTABLE_0(p0: *mut __shared_ptr_pointer_001c) {
    __shared_ptr_pointer_001c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_001c_VTABLE_1(p0: *mut __shared_ptr_pointer_001c) {
    __shared_ptr_pointer_001c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_001c_VTABLE_2(p0: *mut __shared_ptr_pointer_001c) {
    __shared_ptr_pointer_001c::__Cr___on_zero_shared_cb0f3(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_001c_VTABLE_3(
    p0: *const __shared_ptr_pointer_001c,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_001c_VTABLE_4(p0: *mut __shared_ptr_pointer_001c) {
    __shared_ptr_pointer_001c::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_001c_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_001c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_001c_vtable {
            destroy: __shared_ptr_pointer_001c_VTABLE_0,
            delete: __shared_ptr_pointer_001c_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_001c_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_001c_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_001c_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_c37f_VTABLE_0(p0: *mut __shared_ptr_pointer_c37f) {
    __shared_ptr_pointer_c37f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_c37f_VTABLE_1(p0: *mut __shared_ptr_pointer_c37f) {
    __shared_ptr_pointer_c37f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_c37f_VTABLE_2(p0: *mut __shared_ptr_pointer_c37f) {
    __shared_ptr_pointer_c37f::__Cr___on_zero_shared_713a1(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_c37f_VTABLE_3(
    p0: *const __shared_ptr_pointer_c37f,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_c37f_VTABLE_4(p0: *mut __shared_ptr_pointer_c37f) {
    __shared_ptr_pointer_c37f::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_c37f_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_c37f_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_c37f_vtable {
            destroy: __shared_ptr_pointer_c37f_VTABLE_0,
            delete: __shared_ptr_pointer_c37f_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_c37f_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_c37f_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_c37f_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_ecfa_VTABLE_0(p0: *mut __shared_ptr_pointer_ecfa) {
    __shared_ptr_pointer_ecfa::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ecfa_VTABLE_1(p0: *mut __shared_ptr_pointer_ecfa) {
    __shared_ptr_pointer_ecfa::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_ecfa_VTABLE_2(p0: *mut __shared_ptr_pointer_ecfa) {
    __shared_ptr_pointer_ecfa::__Cr___on_zero_shared_ef4f4(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ecfa_VTABLE_3(
    p0: *const __shared_ptr_pointer_ecfa,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_ecfa_VTABLE_4(p0: *mut __shared_ptr_pointer_ecfa) {
    __shared_ptr_pointer_ecfa::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_ecfa_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_ecfa_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_ecfa_vtable {
            destroy: __shared_ptr_pointer_ecfa_VTABLE_0,
            delete: __shared_ptr_pointer_ecfa_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_ecfa_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_ecfa_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_ecfa_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_7016_VTABLE_0(p0: *mut __shared_ptr_pointer_7016) {
    __shared_ptr_pointer_7016::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_7016_VTABLE_1(p0: *mut __shared_ptr_pointer_7016) {
    __shared_ptr_pointer_7016::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_7016_VTABLE_2(p0: *mut __shared_ptr_pointer_7016) {
    __shared_ptr_pointer_7016::__Cr___on_zero_shared_fcc20(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_7016_VTABLE_3(
    p0: *const __shared_ptr_pointer_7016,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_7016_VTABLE_4(p0: *mut __shared_ptr_pointer_7016) {
    __shared_ptr_pointer_7016::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_7016_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_7016_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_7016_vtable {
            destroy: __shared_ptr_pointer_7016_VTABLE_0,
            delete: __shared_ptr_pointer_7016_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_7016_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_7016_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_7016_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE_0(
    p0: *mut __shared_ptr_pointer_CancelToken_ptr_aa3d,
) {
    __shared_ptr_pointer_CancelToken_ptr_aa3d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE_1(
    p0: *mut __shared_ptr_pointer_CancelToken_ptr_aa3d,
) {
    __shared_ptr_pointer_CancelToken_ptr_aa3d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE_2(
    p0: *mut __shared_ptr_pointer_CancelToken_ptr_aa3d,
) {
    __shared_ptr_pointer_CancelToken_ptr_aa3d::__Cr___on_zero_shared_76f5f(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE_3(
    p0: *const __shared_ptr_pointer_CancelToken_ptr_aa3d,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE_4(
    p0: *mut __shared_ptr_pointer_CancelToken_ptr_aa3d,
) {
    __shared_ptr_pointer_CancelToken_ptr_aa3d::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_CancelToken_ptr_aa3d_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_CancelToken_ptr_aa3d_vtable {
        destroy: __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE_0,
        delete: __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_8da1_VTABLE_0(p0: *mut __shared_ptr_pointer_8da1) {
    __shared_ptr_pointer_8da1::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_8da1_VTABLE_1(p0: *mut __shared_ptr_pointer_8da1) {
    __shared_ptr_pointer_8da1::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_8da1_VTABLE_2(p0: *mut __shared_ptr_pointer_8da1) {
    __shared_ptr_pointer_8da1::__Cr___on_zero_shared_7a3d9(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_8da1_VTABLE_3(
    p0: *const __shared_ptr_pointer_8da1,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_8da1_VTABLE_4(p0: *mut __shared_ptr_pointer_8da1) {
    __shared_ptr_pointer_8da1::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_8da1_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_8da1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_8da1_vtable {
            destroy: __shared_ptr_pointer_8da1_VTABLE_0,
            delete: __shared_ptr_pointer_8da1_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_8da1_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_8da1_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_8da1_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_d3b9_VTABLE_0(p0: *mut __shared_ptr_pointer_d3b9) {
    __shared_ptr_pointer_d3b9::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_d3b9_VTABLE_1(p0: *mut __shared_ptr_pointer_d3b9) {
    __shared_ptr_pointer_d3b9::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_d3b9_VTABLE_2(p0: *mut __shared_ptr_pointer_d3b9) {
    __shared_ptr_pointer_d3b9::__Cr___on_zero_shared_716e2(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_d3b9_VTABLE_3(
    p0: *const __shared_ptr_pointer_d3b9,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_d3b9_VTABLE_4(p0: *mut __shared_ptr_pointer_d3b9) {
    __shared_ptr_pointer_d3b9::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_d3b9_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_d3b9_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_d3b9_vtable {
            destroy: __shared_ptr_pointer_d3b9_VTABLE_0,
            delete: __shared_ptr_pointer_d3b9_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_d3b9_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_d3b9_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_d3b9_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

impl __shared_ptr_pointer_i8_ptr_822f {
    #[inline]
    pub unsafe fn new(__p: *mut i8, __d: __Cr_default_delete_c09b7<[i8; 0]>, __a: allocator<[i8; 0]>) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_i8_ptr_822f_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_62d0 {
    #[inline]
    pub unsafe fn new_IncrementalMarkingSchedule_ptr(
        __p: *mut IncrementalMarkingSchedule,
        __d: __Cr_default_delete_b7b17<IncrementalMarkingSchedule>,
        __a: allocator<IncrementalMarkingSchedule>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_62d0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_0a70 {
    #[inline]
    pub unsafe fn new_BreakIterator_ptr(
        __p: *mut BreakIterator,
        __d: __Cr_default_delete_b7b17<BreakIterator>,
        __a: allocator<BreakIterator>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_0a70_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_9eaf9(this: *mut Self) {
        __Cr_default_delete_b7b17::<BreakIterator> { _empty: 0, _of: std::marker::PhantomData }
            .call_BreakIterator_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Collator_ptr_0828 {
    #[inline]
    pub unsafe fn new_Collator_ptr(
        __p: *mut Collator,
        __d: __Cr_default_delete_b7b17<Collator>,
        __a: allocator<Collator>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Collator_ptr_0828_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_57454(this: *mut Self) {
        __Cr_default_delete_b7b17::<Collator> { _empty: 0, _of: std::marker::PhantomData }
            .call_Collator_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_71ef {
    #[inline]
    pub unsafe fn new_DateIntervalFormat_ptr(
        __p: *mut DateIntervalFormat,
        __d: __Cr_default_delete_b7b17<DateIntervalFormat>,
        __a: allocator<DateIntervalFormat>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_71ef_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_d050d(this: *mut Self) {
        __Cr_default_delete_b7b17::<DateIntervalFormat> { _empty: 0, _of: std::marker::PhantomData }
            .call_DateIntervalFormat_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_a244 {
    #[inline]
    pub unsafe fn new_ListFormatter_ptr(
        __p: *mut ListFormatter,
        __d: shared_ptr___shared_ptr_default_delete<ListFormatter, ListFormatter>,
        __a: allocator<ListFormatter>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_a244_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_59a15(this: *mut Self) {
        __Cr_default_delete_b7b17::<ListFormatter> { _empty: 0, _of: std::marker::PhantomData }
            .call_ListFormatter_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Locale_ptr_4ded {
    #[inline]
    pub unsafe fn new_Locale_ptr(
        __p: *mut Locale,
        __d: shared_ptr___shared_ptr_default_delete<Locale, Locale>,
        __a: allocator<Locale>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Locale_ptr_4ded_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_fc61f(this: *mut Self) {
        __Cr_default_delete_b7b17::<Locale> { _empty: 0, _of: std::marker::PhantomData }
            .call_Locale_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_9833 {
    #[inline]
    pub unsafe fn new_SimpleDateFormat_ptr(
        __p: *mut SimpleDateFormat,
        __d: __Cr_default_delete_b7b17<SimpleDateFormat>,
        __a: allocator<SimpleDateFormat>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_9833_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_35703(this: *mut Self) {
        __Cr_default_delete_b7b17::<SimpleDateFormat> { _empty: 0, _of: std::marker::PhantomData }
            .call_SimpleDateFormat_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_8991 {
    #[inline]
    pub unsafe fn new___empty_state_i8_ptr(
        __p: *mut __empty_state_i8,
        __d: shared_ptr___shared_ptr_default_delete<__empty_state_i8, __empty_state_i8>,
        __a: allocator<__empty_state_i8>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_8991_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_44fcd(this: *mut Self) {
        __Cr_default_delete_b7b17::<__empty_state_i8> { _empty: 0, _of: std::marker::PhantomData }
            .call___empty_state_i8_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_vector_u8_ptr_2732 {
    #[inline]
    pub unsafe fn new_vector_u8_ptr(
        __p: *mut vector_JsType,
        __d: shared_ptr___shared_ptr_default_delete<vector_JsType, vector_JsType>,
        __a: allocator<vector_JsType>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_1107c(this: *mut Self) {
        __Cr_default_delete_b7b17::<vector_JsType> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_const_5ab19((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Duration_ptr_5809 {
    #[inline]
    pub unsafe fn new_Duration_ptr(
        __p: *mut Duration,
        __d: __Cr_default_delete_b7b17<Duration>,
        __a: allocator<Duration>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Duration_ptr_5809_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_2bc30(this: *mut Self) {
        __Cr_default_delete_b7b17::<Duration> { _empty: 0, _of: std::marker::PhantomData }
            .call_Duration_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Instant_ptr_822d {
    #[inline]
    pub unsafe fn new_Instant_ptr(
        __p: *mut Instant,
        __d: __Cr_default_delete_b7b17<Instant>,
        __a: allocator<Instant>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Instant_ptr_822d_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_b0608(this: *mut Self) {
        __Cr_default_delete_b7b17::<Instant> { _empty: 0, _of: std::marker::PhantomData }
            .call_Instant_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_PlainDate_ptr_93a6 {
    #[inline]
    pub unsafe fn new_PlainDate_ptr(
        __p: *mut PlainDate,
        __d: __Cr_default_delete_b7b17<PlainDate>,
        __a: allocator<PlainDate>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_326ae(this: *mut Self) {
        __Cr_default_delete_b7b17::<PlainDate> { _empty: 0, _of: std::marker::PhantomData }
            .call_PlainDate_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_7b24 {
    #[inline]
    pub unsafe fn new_PlainDateTime_ptr(
        __p: *mut PlainDateTime,
        __d: __Cr_default_delete_b7b17<PlainDateTime>,
        __a: allocator<PlainDateTime>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_7b24_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_c8623(this: *mut Self) {
        __Cr_default_delete_b7b17::<PlainDateTime> { _empty: 0, _of: std::marker::PhantomData }
            .call_PlainDateTime_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_d801 {
    #[inline]
    pub unsafe fn new_PlainMonthDay_ptr(
        __p: *mut PlainMonthDay,
        __d: __Cr_default_delete_b7b17<PlainMonthDay>,
        __a: allocator<PlainMonthDay>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_d801_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_61882(this: *mut Self) {
        __Cr_default_delete_b7b17::<PlainMonthDay> { _empty: 0, _of: std::marker::PhantomData }
            .call_PlainMonthDay_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_PlainTime_ptr_8013 {
    #[inline]
    pub unsafe fn new_PlainTime_ptr(
        __p: *mut PlainTime,
        __d: __Cr_default_delete_b7b17<PlainTime>,
        __a: allocator<PlainTime>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_92d47(this: *mut Self) {
        __Cr_default_delete_b7b17::<PlainTime> { _empty: 0, _of: std::marker::PhantomData }
            .call_PlainTime_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_97fc {
    #[inline]
    pub unsafe fn new_PlainYearMonth_ptr(
        __p: *mut PlainYearMonth,
        __d: __Cr_default_delete_b7b17<PlainYearMonth>,
        __a: allocator<PlainYearMonth>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_97fc_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_cd70d(this: *mut Self) {
        __Cr_default_delete_b7b17::<PlainYearMonth> { _empty: 0, _of: std::marker::PhantomData }
            .call_PlainYearMonth_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_2e3b {
    #[inline]
    pub unsafe fn new_ZonedDateTime_ptr(
        __p: *mut ZonedDateTime,
        __d: __Cr_default_delete_b7b17<ZonedDateTime>,
        __a: allocator<ZonedDateTime>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_2e3b_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_a077a(this: *mut Self) {
        __Cr_default_delete_b7b17::<ZonedDateTime> { _empty: 0, _of: std::marker::PhantomData }
            .call_ZonedDateTime_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_91e1 {
    #[inline]
    pub unsafe fn new_VirtualAddressSpacePageAllocator_ptr(
        __p: *mut VirtualAddressSpacePageAllocator,
        __d: __Cr_default_delete_b7b17<VirtualAddressSpacePageAllocator>,
        __a: allocator<VirtualAddressSpacePageAllocator>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_91e1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_3219d(this: *mut Self) {
        __Cr_default_delete_b7b17::<VirtualAddressSpacePageAllocator> { _empty: 0, _of: std::marker::PhantomData }
            .call_VirtualAddressSpacePageAllocator_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_3e14 {
    #[inline]
    pub unsafe fn new_AsyncCompilationResolver_ptr(
        __p: *mut AsyncCompilationResolver,
        __d: shared_ptr___shared_ptr_default_delete<CompilationResultResolver, AsyncCompilationResolver>,
        __a: allocator<AsyncCompilationResolver>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_3e14_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_b1af4(this: *mut Self) {
        __Cr_default_delete_b7b17::<AsyncCompilationResolver> { _empty: 0, _of: std::marker::PhantomData }
            .call_AsyncCompilationResolver_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_BackingStore_ptr_3c1f {
    #[inline]
    pub unsafe fn __Cr_new_BackingStore_ptr_default_delete_BackingStore_al_43790(
        __p: *mut BackingStore,
        __d: __Cr_default_delete_b7b17<BackingStore>,
        __a: allocator<BackingStore>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr =
            &raw const __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_06a0e(this: *mut Self) {
        __Cr_default_delete_b7b17::<BackingStore> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_BackingStore_ptr_const_6146b((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_099a {
    #[inline]
    pub unsafe fn new_CompilationStatistics_ptr(
        __p: *mut CompilationStatistics,
        __d: shared_ptr___shared_ptr_default_delete<CompilationStatistics, CompilationStatistics>,
        __a: allocator<CompilationStatistics>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_099a_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_b1a4e(this: *mut Self) {
        __Cr_default_delete_b7b17::<CompilationStatistics> { _empty: 0, _of: std::marker::PhantomData }
            .call_CompilationStatistics_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Coverage_ptr_c6c3 {
    #[inline]
    pub unsafe fn new_Coverage_ptr(
        __p: *mut Coverage,
        __d: __Cr_default_delete_b7b17<Coverage>,
        __a: allocator<Coverage>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_99eca(this: *mut Self) {
        __Cr_default_delete_b7b17::<Coverage> { _empty: 0, _of: std::marker::PhantomData }
            .call_Coverage_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_f6b5 {
    #[inline]
    pub unsafe fn new_DisplayNamesInternal_ptr(
        __p: *mut DisplayNamesInternal,
        __d: shared_ptr___shared_ptr_default_delete<DisplayNamesInternal, DisplayNamesInternal>,
        __a: allocator<DisplayNamesInternal>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_f6b5_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_c8788(this: *mut Self) {
        __Cr_default_delete_b7b17::<DisplayNamesInternal> { _empty: 0, _of: std::marker::PhantomData }
            .call_DisplayNamesInternal_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_ac3c {
    #[inline]
    pub unsafe fn new_PluralRulesInternal_ptr(
        __p: *mut PluralRulesInternal,
        __d: __Cr_default_delete_b7b17<PluralRulesInternal>,
        __a: allocator<PluralRulesInternal>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_ac3c_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_684bf(this: *mut Self) {
        __Cr_default_delete_b7b17::<PluralRulesInternal> { _empty: 0, _of: std::marker::PhantomData }
            .call_PluralRulesInternal_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_JSHeapBroker_ptr_856b {
    #[inline]
    pub unsafe fn new_JSHeapBroker_ptr(
        __p: *mut JSHeapBroker,
        __d: shared_ptr___shared_ptr_default_delete<JSHeapBroker, JSHeapBroker>,
        __a: allocator<JSHeapBroker>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr =
            &raw const __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_6ea0a(this: *mut Self) {
        __Cr_default_delete_b7b17::<JSHeapBroker> { _empty: 0, _of: std::marker::PhantomData }
            .call_JSHeapBroker_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_FastApiData_ptr_b585 {
    #[inline]
    pub unsafe fn new_FastApiData_ptr(
        __p: *mut FastApiData,
        __d: shared_ptr_FastApiData_array___shared_ptr_default_delete_FastApiData_array_FastApiData,
        __a: allocator<FastApiData>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_NativeModule_ptr_a4b4 {
    #[inline]
    pub unsafe fn new_NativeModule_ptr(
        __p: *mut NativeModule,
        __d: shared_ptr___shared_ptr_default_delete<NativeModule, NativeModule>,
        __a: allocator<NativeModule>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr =
            &raw const __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_0738a(this: *mut Self) {
        __Cr_default_delete_b7b17::<NativeModule> { _empty: 0, _of: std::marker::PhantomData }
            .call_NativeModule_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_5c71 {
    #[inline]
    pub unsafe fn new_StreamingDecoder_ptr(
        __p: *mut StreamingDecoder,
        __d: __Cr_default_delete_b7b17<StreamingDecoder>,
        __a: allocator<StreamingDecoder>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_5c71_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_c0242(this: *mut Self) {
        __Cr_default_delete_b7b17::<StreamingDecoder> { _empty: 0, _of: std::marker::PhantomData }
            .call_StreamingDecoder_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_32eb {
    #[inline]
    pub unsafe fn new_EvaluateCallbackWrapper_AwaitPromiseCallback_ptr(
        __p: *mut EvaluateCallbackWrapper<Backend_AwaitPromiseCallback>,
        __d: shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_cee9,
        __a: allocator<EvaluateCallbackWrapper<Backend_AwaitPromiseCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_32eb_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_3555 {
    #[inline]
    pub unsafe fn new_EvaluateCallbackWrapper_CallFunctionOnCallback_ptr(
        __p: *mut EvaluateCallbackWrapper<Backend_CallFunctionOnCallback>,
        __d: shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_62d1,
        __a: allocator<EvaluateCallbackWrapper<Backend_CallFunctionOnCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_3555_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_42e5 {
    #[inline]
    pub unsafe fn new_EvaluateCallbackWrapper_EvaluateCallback_ptr(
        __p: *mut EvaluateCallbackWrapper<Backend_EvaluateCallback>,
        __d: shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_f1cc,
        __a: allocator<EvaluateCallbackWrapper<Backend_EvaluateCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_42e5_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_001c {
    #[inline]
    pub unsafe fn new_EvaluateCallbackWrapper_RunScriptCallback_ptr(
        __p: *mut EvaluateCallbackWrapper<Backend_RunScriptCallback>,
        __d: shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_e890,
        __a: allocator<EvaluateCallbackWrapper<Backend_RunScriptCallback>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_001c_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_c37f {
    #[inline]
    pub unsafe fn new_AsyncStackTrace_ptr(
        __p: *mut AsyncStackTrace,
        __d: shared_ptr___shared_ptr_default_delete<AsyncStackTrace, AsyncStackTrace>,
        __a: allocator<AsyncStackTrace>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_c37f_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_713a1(this: *mut Self) {
        __Cr_default_delete_b7b17::<AsyncStackTrace> { _empty: 0, _of: std::marker::PhantomData }
            .call_AsyncStackTrace_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_ecfa {
    #[inline]
    pub unsafe fn new_InspectedContext_ptr(
        __p: *mut InspectedContext,
        __d: shared_ptr___shared_ptr_default_delete<InspectedContext, InspectedContext>,
        __a: allocator<InspectedContext>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_ecfa_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_ef4f4(this: *mut Self) {
        __Cr_default_delete_b7b17::<InspectedContext> { _empty: 0, _of: std::marker::PhantomData }
            .call_InspectedContext_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_7016 {
    #[inline]
    pub unsafe fn new_V8DebuggerScript_ptr(
        __p: *mut V8DebuggerScript,
        __d: __Cr_default_delete_b7b17<V8DebuggerScript>,
        __a: allocator<V8DebuggerScript>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_7016_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_fcc20(this: *mut Self) {
        __Cr_default_delete_b7b17::<V8DebuggerScript> { _empty: 0, _of: std::marker::PhantomData }
            .call_V8DebuggerScript_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_CancelToken_ptr_aa3d {
    #[inline]
    pub unsafe fn new_CancelToken_ptr(
        __p: *mut V8InspectorImpl_EvaluateScope_CancelToken,
        __d: shared_ptr___shared_ptr_default_delete<
            V8InspectorImpl_EvaluateScope_CancelToken,
            V8InspectorImpl_EvaluateScope_CancelToken,
        >,
        __a: allocator<V8InspectorImpl_EvaluateScope_CancelToken>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_76f5f(this: *mut Self) {
        __Cr_default_delete_b7b17::<V8InspectorImpl_EvaluateScope_CancelToken> {
            _empty: 0,
            _of: std::marker::PhantomData,
        }
        .call_CancelToken_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_8da1 {
    #[inline]
    pub unsafe fn new_V8InspectorSessionImpl_ptr(
        __p: *mut V8InspectorSessionImpl,
        __d: shared_ptr___shared_ptr_default_delete<V8InspectorSessionImpl, V8InspectorSessionImpl>,
        __a: allocator<V8InspectorSessionImpl>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_8da1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_7a3d9(this: *mut Self) {
        __Cr_default_delete_b7b17::<V8InspectorSessionImpl> { _empty: 0, _of: std::marker::PhantomData }
            .call_V8InspectorSessionImpl_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_d3b9 {
    #[inline]
    pub unsafe fn new_V8StackTraceImpl_ptr(
        __p: *mut V8StackTraceImpl,
        __d: __Cr_default_delete_b7b17<V8StackTraceImpl>,
        __a: allocator<V8StackTraceImpl>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_d3b9_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_716e2(this: *mut Self) {
        __Cr_default_delete_b7b17::<V8StackTraceImpl> { _empty: 0, _of: std::marker::PhantomData }
            .call_V8StackTraceImpl_ptr((*this).__ptr_);
    }
}

unsafe extern "C" fn __shared_ptr_emplace_bool_allocator_bool_VTABLE_0(p0: *mut __shared_ptr_emplace<bool, 1>) {
    __shared_ptr_emplace::<bool, 1>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_bool_allocator_bool_VTABLE_1(p0: *mut __shared_ptr_emplace<bool, 1>) {
    __shared_ptr_emplace::<bool, 1>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_bool_allocator_bool_VTABLE_2(p0: *mut __shared_ptr_emplace<bool, 1>) {
    __shared_ptr_emplace::<bool, 1>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_bool_allocator_bool_VTABLE_3(
    p0: *const __shared_ptr_emplace<bool, 1>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_bool_allocator_bool_VTABLE_4(p0: *mut __shared_ptr_emplace<bool, 1>) {
    __shared_ptr_emplace::<bool, 1>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_bool_allocator_bool_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_bool_allocator_bool_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_bool_allocator_bool_vtable {
        destroy: __shared_ptr_emplace_bool_allocator_bool_VTABLE_0,
        delete: __shared_ptr_emplace_bool_allocator_bool_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_bool_allocator_bool_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_bool_allocator_bool_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_bool_allocator_bool_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_dbc6_VTABLE_0(p0: *mut __shared_ptr_emplace<RelativeDateTimeFormatter, 88>) {
    __shared_ptr_emplace::<RelativeDateTimeFormatter, 88>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_dbc6_VTABLE_1(p0: *mut __shared_ptr_emplace<RelativeDateTimeFormatter, 88>) {
    __shared_ptr_emplace::<RelativeDateTimeFormatter, 88>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_dbc6_VTABLE_2(p0: *mut __shared_ptr_emplace<RelativeDateTimeFormatter, 88>) {
    __shared_ptr_emplace::<RelativeDateTimeFormatter, 88>::__Cr___on_zero_shared_60c4b(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_dbc6_VTABLE_3(
    p0: *const __shared_ptr_emplace<RelativeDateTimeFormatter, 88>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_dbc6_VTABLE_4(p0: *mut __shared_ptr_emplace<RelativeDateTimeFormatter, 88>) {
    __shared_ptr_emplace::<RelativeDateTimeFormatter, 88>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_dbc6_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_dbc6_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_dbc6_vtable {
            destroy: __shared_ptr_emplace_dbc6_VTABLE_0,
            delete: __shared_ptr_emplace_dbc6_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_dbc6_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_dbc6_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_dbc6_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_d581_VTABLE_0(p0: *mut __shared_ptr_emplace<LocalizedNumberFormatter, 312>) {
    __shared_ptr_emplace::<LocalizedNumberFormatter, 312>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_d581_VTABLE_1(p0: *mut __shared_ptr_emplace<LocalizedNumberFormatter, 312>) {
    __shared_ptr_emplace::<LocalizedNumberFormatter, 312>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_d581_VTABLE_2(p0: *mut __shared_ptr_emplace<LocalizedNumberFormatter, 312>) {
    __shared_ptr_emplace::<LocalizedNumberFormatter, 312>::__Cr___on_zero_shared_35874(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_d581_VTABLE_3(
    p0: *const __shared_ptr_emplace<LocalizedNumberFormatter, 312>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_d581_VTABLE_4(p0: *mut __shared_ptr_emplace<LocalizedNumberFormatter, 312>) {
    __shared_ptr_emplace::<LocalizedNumberFormatter, 312>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_d581_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_d581_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_d581_vtable {
            destroy: __shared_ptr_emplace_d581_VTABLE_0,
            delete: __shared_ptr_emplace_d581_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_d581_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_d581_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_d581_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_string_allocator_string_VTABLE_0(p0: *mut __shared_ptr_emplace<string, 24>) {
    __shared_ptr_emplace::<string, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_string_allocator_string_VTABLE_1(p0: *mut __shared_ptr_emplace<string, 24>) {
    __shared_ptr_emplace::<string, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_string_allocator_string_VTABLE_2(p0: *mut __shared_ptr_emplace<string, 24>) {
    __shared_ptr_emplace::<string, 24>::__Cr___on_zero_shared_00396(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_string_allocator_string_VTABLE_3(
    p0: *const __shared_ptr_emplace<string, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_string_allocator_string_VTABLE_4(p0: *mut __shared_ptr_emplace<string, 24>) {
    __shared_ptr_emplace::<string, 24>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_string_allocator_string_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_string_allocator_string_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_string_allocator_string_vtable {
        destroy: __shared_ptr_emplace_string_allocator_string_VTABLE_0,
        delete: __shared_ptr_emplace_string_allocator_string_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_string_allocator_string_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_string_allocator_string_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_string_allocator_string_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_0(
    p0: *mut __shared_ptr_emplace<vector_JsType, 24>,
) {
    __shared_ptr_emplace::<vector_JsType, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_1(
    p0: *mut __shared_ptr_emplace<vector_JsType, 24>,
) {
    __shared_ptr_emplace::<vector_JsType, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_2(
    p0: *mut __shared_ptr_emplace<vector_JsType, 24>,
) {
    __shared_ptr_emplace::<vector_JsType, 24>::__Cr___on_zero_shared_ce76f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_3(
    p0: *const __shared_ptr_emplace<vector_JsType, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_4(
    p0: *mut __shared_ptr_emplace<vector_JsType, 24>,
) {
    __shared_ptr_emplace::<vector_JsType, 24>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_vector_u8_allocator_vector_u8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_vector_u8_allocator_vector_u8_vtable {
        destroy: __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_0,
        delete: __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_0(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_9d677, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_9d677, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_1(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_9d677, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_9d677, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_2(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_9d677, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_9d677, 24>::__Cr___on_zero_shared_ce76f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_3(
    p0: *const __shared_ptr_emplace<__Cr_vector_Chunk_9d677, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_4(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_9d677, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_9d677, 24>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_vector_Chunk_ad4f_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_vector_Chunk_ad4f_vtable {
        destroy: __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_0,
        delete: __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_0(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_a85c2, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_a85c2, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_1(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_a85c2, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_a85c2, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_2(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_a85c2, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_a85c2, 24>::__Cr___on_zero_shared_ab4e9(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_3(
    p0: *const __shared_ptr_emplace<__Cr_vector_Chunk_a85c2, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_4(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_a85c2, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_a85c2, 24>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_vector_Chunk_26cb_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_vector_Chunk_26cb_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_vector_Chunk_26cb_vtable {
        destroy: __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_0,
        delete: __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_0(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_72ce0, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_72ce0, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_1(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_72ce0, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_72ce0, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_2(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_72ce0, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_72ce0, 24>::__Cr___on_zero_shared_ab4e9(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_3(
    p0: *const __shared_ptr_emplace<__Cr_vector_Chunk_72ce0, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_4(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_72ce0, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_72ce0, 24>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_vector_Chunk_fc5d_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_vector_Chunk_fc5d_vtable {
        destroy: __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_0,
        delete: __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_0(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_c13ac, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_c13ac, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_1(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_c13ac, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_c13ac, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_2(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_c13ac, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_c13ac, 24>::__Cr___on_zero_shared_66509(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_3(
    p0: *const __shared_ptr_emplace<__Cr_vector_Chunk_c13ac, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_4(
    p0: *mut __shared_ptr_emplace<__Cr_vector_Chunk_c13ac, 24>,
) {
    __shared_ptr_emplace::<__Cr_vector_Chunk_c13ac, 24>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_vector_Chunk_bdc7_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_vector_Chunk_bdc7_vtable {
        destroy: __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_0,
        delete: __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_Global_Value_b758_VTABLE_0(p0: *mut __shared_ptr_emplace_Global_Value_b758) {
    __shared_ptr_emplace_Global_Value_b758::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Global_Value_b758_VTABLE_1(p0: *mut __shared_ptr_emplace_Global_Value_b758) {
    __shared_ptr_emplace_Global_Value_b758::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_Global_Value_b758_VTABLE_2(p0: *mut __shared_ptr_emplace_Global_Value_b758) {
    __shared_ptr_emplace_Global_Value_b758::__Cr___on_zero_shared_3ac82(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Global_Value_b758_VTABLE_3(
    p0: *const __shared_ptr_emplace_Global_Value_b758,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_Global_Value_b758_VTABLE_4(p0: *mut __shared_ptr_emplace_Global_Value_b758) {
    __shared_ptr_emplace_Global_Value_b758::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_Global_Value_b758_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_Global_Value_b758_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_Global_Value_b758_vtable {
        destroy: __shared_ptr_emplace_Global_Value_b758_VTABLE_0,
        delete: __shared_ptr_emplace_Global_Value_b758_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_Global_Value_b758_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_Global_Value_b758_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_Global_Value_b758_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_0(
    p0: *mut __shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver, 40>,
) {
    __shared_ptr_emplace::<WasmModuleCompilation_Impl_Resolver, 40>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_1(
    p0: *mut __shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver, 40>,
) {
    __shared_ptr_emplace::<WasmModuleCompilation_Impl_Resolver, 40>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_2(
    p0: *mut __shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver, 40>,
) {
    __shared_ptr_emplace::<WasmModuleCompilation_Impl_Resolver, 40>::__Cr___on_zero_shared_eadc5(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_3(
    p0: *const __shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver, 40>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_4(
    p0: *mut __shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver, 40>,
) {
    __shared_ptr_emplace::<WasmModuleCompilation_Impl_Resolver, 40>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Resolver_allocator_Resolver_vtable_3d23e>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Resolver_allocator_Resolver_vtable_3d23e {
        destroy: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_0,
        delete: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_0(p0: *mut __shared_ptr_emplace<WasmStreaming, 8>) {
    __shared_ptr_emplace::<WasmStreaming, 8>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_1(p0: *mut __shared_ptr_emplace<WasmStreaming, 8>) {
    __shared_ptr_emplace::<WasmStreaming, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_2(p0: *mut __shared_ptr_emplace<WasmStreaming, 8>) {
    __shared_ptr_emplace::<WasmStreaming, 8>::__Cr___on_zero_shared_3996b(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_3(
    p0: *const __shared_ptr_emplace<WasmStreaming, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_4(p0: *mut __shared_ptr_emplace<WasmStreaming, 8>) {
    __shared_ptr_emplace::<WasmStreaming, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_WasmStreaming_68c6_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_WasmStreaming_68c6_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_WasmStreaming_68c6_vtable {
        destroy: __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_0,
        delete: __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_19cc_VTABLE_0(p0: *mut __shared_ptr_emplace_19cc) {
    __shared_ptr_emplace_19cc::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_19cc_VTABLE_1(p0: *mut __shared_ptr_emplace_19cc) {
    __shared_ptr_emplace_19cc::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_19cc_VTABLE_2(p0: *mut __shared_ptr_emplace_19cc) {
    __shared_ptr_emplace_19cc::__Cr___on_zero_shared_5a341(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_19cc_VTABLE_3(
    p0: *const __shared_ptr_emplace_19cc,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_19cc_VTABLE_4(p0: *mut __shared_ptr_emplace_19cc) {
    __shared_ptr_emplace_19cc::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_19cc_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_19cc_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_19cc_vtable {
            destroy: __shared_ptr_emplace_19cc_VTABLE_0,
            delete: __shared_ptr_emplace_19cc_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_19cc_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_19cc_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_19cc_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_8159_VTABLE_0(p0: *mut __shared_ptr_emplace<AsyncCompilationResolver, 40>) {
    __shared_ptr_emplace::<AsyncCompilationResolver, 40>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_8159_VTABLE_1(p0: *mut __shared_ptr_emplace<AsyncCompilationResolver, 40>) {
    __shared_ptr_emplace::<AsyncCompilationResolver, 40>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_8159_VTABLE_2(p0: *mut __shared_ptr_emplace<AsyncCompilationResolver, 40>) {
    __shared_ptr_emplace::<AsyncCompilationResolver, 40>::__Cr___on_zero_shared_2fc4b(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_8159_VTABLE_3(
    p0: *const __shared_ptr_emplace<AsyncCompilationResolver, 40>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_8159_VTABLE_4(p0: *mut __shared_ptr_emplace<AsyncCompilationResolver, 40>) {
    __shared_ptr_emplace::<AsyncCompilationResolver, 40>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_8159_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_8159_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_8159_vtable {
            destroy: __shared_ptr_emplace_8159_VTABLE_0,
            delete: __shared_ptr_emplace_8159_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_8159_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_8159_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_8159_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_c0e1_VTABLE_0(
    p0: *mut __shared_ptr_emplace<AsyncInstantiateCompileResultResolver, 48>,
) {
    __shared_ptr_emplace::<AsyncInstantiateCompileResultResolver, 48>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_c0e1_VTABLE_1(
    p0: *mut __shared_ptr_emplace<AsyncInstantiateCompileResultResolver, 48>,
) {
    __shared_ptr_emplace::<AsyncInstantiateCompileResultResolver, 48>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_c0e1_VTABLE_2(
    p0: *mut __shared_ptr_emplace<AsyncInstantiateCompileResultResolver, 48>,
) {
    __shared_ptr_emplace::<AsyncInstantiateCompileResultResolver, 48>::__Cr___on_zero_shared_834e2(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_c0e1_VTABLE_3(
    p0: *const __shared_ptr_emplace<AsyncInstantiateCompileResultResolver, 48>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_c0e1_VTABLE_4(
    p0: *mut __shared_ptr_emplace<AsyncInstantiateCompileResultResolver, 48>,
) {
    __shared_ptr_emplace::<AsyncInstantiateCompileResultResolver, 48>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_c0e1_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_c0e1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_c0e1_vtable {
            destroy: __shared_ptr_emplace_c0e1_VTABLE_0,
            delete: __shared_ptr_emplace_c0e1_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_c0e1_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_c0e1_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_c0e1_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_35ca_VTABLE_0(p0: *mut __shared_ptr_emplace<CodeCacheForTesting, 48>) {
    __shared_ptr_emplace::<CodeCacheForTesting, 48>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_35ca_VTABLE_1(p0: *mut __shared_ptr_emplace<CodeCacheForTesting, 48>) {
    __shared_ptr_emplace::<CodeCacheForTesting, 48>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_35ca_VTABLE_2(p0: *mut __shared_ptr_emplace<CodeCacheForTesting, 48>) {
    __shared_ptr_emplace::<CodeCacheForTesting, 48>::__Cr___on_zero_shared_b44fe(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_35ca_VTABLE_3(
    p0: *const __shared_ptr_emplace<CodeCacheForTesting, 48>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_35ca_VTABLE_4(p0: *mut __shared_ptr_emplace<CodeCacheForTesting, 48>) {
    __shared_ptr_emplace::<CodeCacheForTesting, 48>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_35ca_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_35ca_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_35ca_vtable {
            destroy: __shared_ptr_emplace_35ca_VTABLE_0,
            delete: __shared_ptr_emplace_35ca_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_35ca_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_35ca_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_35ca_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_8f17_VTABLE_0(p0: *mut __shared_ptr_emplace<CppgcPlatformAdapter, 40>) {
    __shared_ptr_emplace::<CppgcPlatformAdapter, 40>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_8f17_VTABLE_1(p0: *mut __shared_ptr_emplace<CppgcPlatformAdapter, 40>) {
    __shared_ptr_emplace::<CppgcPlatformAdapter, 40>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_8f17_VTABLE_2(p0: *mut __shared_ptr_emplace<CppgcPlatformAdapter, 40>) {
    __shared_ptr_emplace::<CppgcPlatformAdapter, 40>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_8f17_VTABLE_3(
    p0: *const __shared_ptr_emplace<CppgcPlatformAdapter, 40>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_8f17_VTABLE_4(p0: *mut __shared_ptr_emplace<CppgcPlatformAdapter, 40>) {
    __shared_ptr_emplace::<CppgcPlatformAdapter, 40>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_8f17_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_8f17_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_8f17_vtable {
            destroy: __shared_ptr_emplace_8f17_VTABLE_0,
            delete: __shared_ptr_emplace_8f17_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_8f17_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_8f17_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_8f17_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_00d4_VTABLE_0(p0: *mut __shared_ptr_emplace<DefaultInSandboxAllocator, 40>) {
    __shared_ptr_emplace::<DefaultInSandboxAllocator, 40>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_00d4_VTABLE_1(p0: *mut __shared_ptr_emplace<DefaultInSandboxAllocator, 40>) {
    __shared_ptr_emplace::<DefaultInSandboxAllocator, 40>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_00d4_VTABLE_2(p0: *mut __shared_ptr_emplace<DefaultInSandboxAllocator, 40>) {
    __shared_ptr_emplace::<DefaultInSandboxAllocator, 40>::__Cr___on_zero_shared_cfd7f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_00d4_VTABLE_3(
    p0: *const __shared_ptr_emplace<DefaultInSandboxAllocator, 40>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_00d4_VTABLE_4(p0: *mut __shared_ptr_emplace<DefaultInSandboxAllocator, 40>) {
    __shared_ptr_emplace::<DefaultInSandboxAllocator, 40>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_00d4_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_00d4_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_00d4_vtable {
            destroy: __shared_ptr_emplace_00d4_VTABLE_0,
            delete: __shared_ptr_emplace_00d4_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_00d4_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_00d4_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_00d4_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_0(
    p0: *mut __shared_ptr_emplace<Counters, 8944>,
) {
    __shared_ptr_emplace::<Counters, 8944>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_1(
    p0: *mut __shared_ptr_emplace<Counters, 8944>,
) {
    __shared_ptr_emplace::<Counters, 8944>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_2(
    p0: *mut __shared_ptr_emplace<Counters, 8944>,
) {
    __shared_ptr_emplace::<Counters, 8944>::__Cr___on_zero_shared_66df2(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_3(
    p0: *const __shared_ptr_emplace<Counters, 8944>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_4(
    p0: *mut __shared_ptr_emplace<Counters, 8944>,
) {
    __shared_ptr_emplace::<Counters, 8944>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_Counters_allocator_Counters_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_Counters_allocator_Counters_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_Counters_allocator_Counters_vtable {
        destroy: __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_0,
        delete: __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_05e3_VTABLE_0(p0: *mut __shared_ptr_emplace<FutexManagedObjectWaitList, 16>) {
    __shared_ptr_emplace::<FutexManagedObjectWaitList, 16>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_05e3_VTABLE_1(p0: *mut __shared_ptr_emplace<FutexManagedObjectWaitList, 16>) {
    __shared_ptr_emplace::<FutexManagedObjectWaitList, 16>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_05e3_VTABLE_2(p0: *mut __shared_ptr_emplace<FutexManagedObjectWaitList, 16>) {
    __shared_ptr_emplace::<FutexManagedObjectWaitList, 16>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_05e3_VTABLE_3(
    p0: *const __shared_ptr_emplace<FutexManagedObjectWaitList, 16>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_05e3_VTABLE_4(p0: *mut __shared_ptr_emplace<FutexManagedObjectWaitList, 16>) {
    __shared_ptr_emplace::<FutexManagedObjectWaitList, 16>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_05e3_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_05e3_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_05e3_vtable {
            destroy: __shared_ptr_emplace_05e3_VTABLE_0,
            delete: __shared_ptr_emplace_05e3_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_05e3_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_05e3_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_05e3_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_0df9_VTABLE_0(p0: *mut __shared_ptr_emplace<IcuBreakIteratorWithText, 16>) {
    __shared_ptr_emplace::<IcuBreakIteratorWithText, 16>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_0df9_VTABLE_1(p0: *mut __shared_ptr_emplace<IcuBreakIteratorWithText, 16>) {
    __shared_ptr_emplace::<IcuBreakIteratorWithText, 16>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_0df9_VTABLE_2(p0: *mut __shared_ptr_emplace<IcuBreakIteratorWithText, 16>) {
    __shared_ptr_emplace::<IcuBreakIteratorWithText, 16>::__Cr___on_zero_shared_17482(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_0df9_VTABLE_3(
    p0: *const __shared_ptr_emplace<IcuBreakIteratorWithText, 16>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_0df9_VTABLE_4(p0: *mut __shared_ptr_emplace<IcuBreakIteratorWithText, 16>) {
    __shared_ptr_emplace::<IcuBreakIteratorWithText, 16>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_0df9_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_0df9_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_0df9_vtable {
            destroy: __shared_ptr_emplace_0df9_VTABLE_0,
            delete: __shared_ptr_emplace_0df9_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_0df9_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_0df9_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_0df9_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_52b4_VTABLE_0(p0: *mut __shared_ptr_emplace<OperationsBarrier, 32>) {
    __shared_ptr_emplace::<OperationsBarrier, 32>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_52b4_VTABLE_1(p0: *mut __shared_ptr_emplace<OperationsBarrier, 32>) {
    __shared_ptr_emplace::<OperationsBarrier, 32>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_52b4_VTABLE_2(p0: *mut __shared_ptr_emplace<OperationsBarrier, 32>) {
    __shared_ptr_emplace::<OperationsBarrier, 32>::__Cr___on_zero_shared_63c20(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_52b4_VTABLE_3(
    p0: *const __shared_ptr_emplace<OperationsBarrier, 32>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_52b4_VTABLE_4(p0: *mut __shared_ptr_emplace<OperationsBarrier, 32>) {
    __shared_ptr_emplace::<OperationsBarrier, 32>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_52b4_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_52b4_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_52b4_vtable {
            destroy: __shared_ptr_emplace_52b4_VTABLE_0,
            delete: __shared_ptr_emplace_52b4_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_52b4_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_52b4_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_52b4_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_3dd8_VTABLE_0(p0: *mut __shared_ptr_emplace<WasmDispatchTableData, 40>) {
    __shared_ptr_emplace::<WasmDispatchTableData, 40>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_3dd8_VTABLE_1(p0: *mut __shared_ptr_emplace<WasmDispatchTableData, 40>) {
    __shared_ptr_emplace::<WasmDispatchTableData, 40>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_3dd8_VTABLE_2(p0: *mut __shared_ptr_emplace<WasmDispatchTableData, 40>) {
    __shared_ptr_emplace::<WasmDispatchTableData, 40>::__Cr___on_zero_shared_a0f14(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_3dd8_VTABLE_3(
    p0: *const __shared_ptr_emplace<WasmDispatchTableData, 40>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_3dd8_VTABLE_4(p0: *mut __shared_ptr_emplace<WasmDispatchTableData, 40>) {
    __shared_ptr_emplace::<WasmDispatchTableData, 40>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_3dd8_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_3dd8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_3dd8_vtable {
            destroy: __shared_ptr_emplace_3dd8_VTABLE_0,
            delete: __shared_ptr_emplace_3dd8_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_3dd8_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_3dd8_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_3dd8_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_0(
    p0: *mut __shared_ptr_emplace<OsrHelper, 16>,
) {
    __shared_ptr_emplace::<OsrHelper, 16>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_1(
    p0: *mut __shared_ptr_emplace<OsrHelper, 16>,
) {
    __shared_ptr_emplace::<OsrHelper, 16>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_2(
    p0: *mut __shared_ptr_emplace<OsrHelper, 16>,
) {
    __shared_ptr_emplace::<OsrHelper, 16>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_3(
    p0: *const __shared_ptr_emplace<OsrHelper, 16>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_4(
    p0: *mut __shared_ptr_emplace<OsrHelper, 16>,
) {
    __shared_ptr_emplace::<OsrHelper, 16>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_OsrHelper_allocator_OsrHelper_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_vtable {
        destroy: __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_0,
        delete: __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_0(
    p0: *mut __shared_ptr_emplace<Recorder, 104>,
) {
    __shared_ptr_emplace::<Recorder, 104>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_1(
    p0: *mut __shared_ptr_emplace<Recorder, 104>,
) {
    __shared_ptr_emplace::<Recorder, 104>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_2(
    p0: *mut __shared_ptr_emplace<Recorder, 104>,
) {
    __shared_ptr_emplace::<Recorder, 104>::__Cr___on_zero_shared_6c08b(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_3(
    p0: *const __shared_ptr_emplace<Recorder, 104>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_4(
    p0: *mut __shared_ptr_emplace<Recorder, 104>,
) {
    __shared_ptr_emplace::<Recorder, 104>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_Recorder_allocator_Recorder_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_Recorder_allocator_Recorder_vtable {
        destroy: __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_0,
        delete: __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_3784_VTABLE_0(
    p0: *mut __shared_ptr_emplace<NativeModuleWireBytesStorage, 24>,
) {
    __shared_ptr_emplace::<NativeModuleWireBytesStorage, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_3784_VTABLE_1(
    p0: *mut __shared_ptr_emplace<NativeModuleWireBytesStorage, 24>,
) {
    __shared_ptr_emplace::<NativeModuleWireBytesStorage, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_3784_VTABLE_2(
    p0: *mut __shared_ptr_emplace<NativeModuleWireBytesStorage, 24>,
) {
    __shared_ptr_emplace::<NativeModuleWireBytesStorage, 24>::__Cr___on_zero_shared_a51a0(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_3784_VTABLE_3(
    p0: *const __shared_ptr_emplace<NativeModuleWireBytesStorage, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_3784_VTABLE_4(
    p0: *mut __shared_ptr_emplace<NativeModuleWireBytesStorage, 24>,
) {
    __shared_ptr_emplace::<NativeModuleWireBytesStorage, 24>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_3784_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_3784_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_3784_vtable {
            destroy: __shared_ptr_emplace_3784_VTABLE_0,
            delete: __shared_ptr_emplace_3784_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_3784_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_3784_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_3784_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_SectionBuffer_f433_VTABLE_0(
    p0: *mut __shared_ptr_emplace<StreamingDecoder_SectionBuffer, 40>,
) {
    __shared_ptr_emplace::<StreamingDecoder_SectionBuffer, 40>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_SectionBuffer_f433_VTABLE_1(
    p0: *mut __shared_ptr_emplace<StreamingDecoder_SectionBuffer, 40>,
) {
    __shared_ptr_emplace::<StreamingDecoder_SectionBuffer, 40>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_SectionBuffer_f433_VTABLE_2(
    p0: *mut __shared_ptr_emplace<StreamingDecoder_SectionBuffer, 40>,
) {
    __shared_ptr_emplace::<StreamingDecoder_SectionBuffer, 40>::__Cr___on_zero_shared_2831c(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_SectionBuffer_f433_VTABLE_3(
    p0: *const __shared_ptr_emplace<StreamingDecoder_SectionBuffer, 40>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_SectionBuffer_f433_VTABLE_4(
    p0: *mut __shared_ptr_emplace<StreamingDecoder_SectionBuffer, 40>,
) {
    __shared_ptr_emplace::<StreamingDecoder_SectionBuffer, 40>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_SectionBuffer_f433_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_SectionBuffer_f433_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_SectionBuffer_f433_vtable {
        destroy: __shared_ptr_emplace_SectionBuffer_f433_VTABLE_0,
        delete: __shared_ptr_emplace_SectionBuffer_f433_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_SectionBuffer_f433_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_SectionBuffer_f433_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_SectionBuffer_f433_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_0(
    p0: *mut __shared_ptr_emplace<WasmModule, 824>,
) {
    __shared_ptr_emplace::<WasmModule, 824>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_1(
    p0: *mut __shared_ptr_emplace<WasmModule, 824>,
) {
    __shared_ptr_emplace::<WasmModule, 824>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_2(
    p0: *mut __shared_ptr_emplace<WasmModule, 824>,
) {
    __shared_ptr_emplace::<WasmModule, 824>::__Cr___on_zero_shared_62a17(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_3(
    p0: *const __shared_ptr_emplace<WasmModule, 824>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_4(
    p0: *mut __shared_ptr_emplace<WasmModule, 824>,
) {
    __shared_ptr_emplace::<WasmModule, 824>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_WasmModule_allocator_WasmModule_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_WasmModule_allocator_WasmModule_vtable {
        destroy: __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_0,
        delete: __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_65ea_VTABLE_0(p0: *mut __shared_ptr_emplace<WasmModuleCoverageData, 24>) {
    __shared_ptr_emplace::<WasmModuleCoverageData, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_65ea_VTABLE_1(p0: *mut __shared_ptr_emplace<WasmModuleCoverageData, 24>) {
    __shared_ptr_emplace::<WasmModuleCoverageData, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_65ea_VTABLE_2(p0: *mut __shared_ptr_emplace<WasmModuleCoverageData, 24>) {
    __shared_ptr_emplace::<WasmModuleCoverageData, 24>::__Cr___on_zero_shared_673d0(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_65ea_VTABLE_3(
    p0: *const __shared_ptr_emplace<WasmModuleCoverageData, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_65ea_VTABLE_4(p0: *mut __shared_ptr_emplace<WasmModuleCoverageData, 24>) {
    __shared_ptr_emplace::<WasmModuleCoverageData, 24>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_65ea_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_65ea_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_65ea_vtable {
            destroy: __shared_ptr_emplace_65ea_VTABLE_0,
            delete: __shared_ptr_emplace_65ea_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_65ea_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_65ea_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_65ea_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_9d0a_VTABLE_0(p0: *mut __shared_ptr_emplace<WasmWrapperHandle, 16>) {
    __shared_ptr_emplace::<WasmWrapperHandle, 16>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_9d0a_VTABLE_1(p0: *mut __shared_ptr_emplace<WasmWrapperHandle, 16>) {
    __shared_ptr_emplace::<WasmWrapperHandle, 16>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_9d0a_VTABLE_2(p0: *mut __shared_ptr_emplace<WasmWrapperHandle, 16>) {
    __shared_ptr_emplace::<WasmWrapperHandle, 16>::__Cr___on_zero_shared_02ec7(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_9d0a_VTABLE_3(
    p0: *const __shared_ptr_emplace<WasmWrapperHandle, 16>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_9d0a_VTABLE_4(p0: *mut __shared_ptr_emplace<WasmWrapperHandle, 16>) {
    __shared_ptr_emplace::<WasmWrapperHandle, 16>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_9d0a_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_9d0a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_9d0a_vtable {
            destroy: __shared_ptr_emplace_9d0a_VTABLE_0,
            delete: __shared_ptr_emplace_9d0a_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_9d0a_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_9d0a_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_9d0a_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_ecb4_VTABLE_0(
    p0: *mut __shared_ptr_emplace<DefaultForegroundTaskRunner, 184>,
) {
    __shared_ptr_emplace::<DefaultForegroundTaskRunner, 184>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ecb4_VTABLE_1(
    p0: *mut __shared_ptr_emplace<DefaultForegroundTaskRunner, 184>,
) {
    __shared_ptr_emplace::<DefaultForegroundTaskRunner, 184>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_ecb4_VTABLE_2(
    p0: *mut __shared_ptr_emplace<DefaultForegroundTaskRunner, 184>,
) {
    __shared_ptr_emplace::<DefaultForegroundTaskRunner, 184>::__Cr___on_zero_shared_7253b(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ecb4_VTABLE_3(
    p0: *const __shared_ptr_emplace<DefaultForegroundTaskRunner, 184>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_ecb4_VTABLE_4(
    p0: *mut __shared_ptr_emplace<DefaultForegroundTaskRunner, 184>,
) {
    __shared_ptr_emplace::<DefaultForegroundTaskRunner, 184>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_ecb4_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_ecb4_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_ecb4_vtable {
            destroy: __shared_ptr_emplace_ecb4_VTABLE_0,
            delete: __shared_ptr_emplace_ecb4_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_ecb4_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_ecb4_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_ecb4_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_0(
    p0: *mut __shared_ptr_emplace<DefaultJobState, 104>,
) {
    __shared_ptr_emplace::<DefaultJobState, 104>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_1(
    p0: *mut __shared_ptr_emplace<DefaultJobState, 104>,
) {
    __shared_ptr_emplace::<DefaultJobState, 104>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_2(
    p0: *mut __shared_ptr_emplace<DefaultJobState, 104>,
) {
    __shared_ptr_emplace::<DefaultJobState, 104>::__Cr___on_zero_shared_30f00(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_3(
    p0: *const __shared_ptr_emplace<DefaultJobState, 104>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_4(
    p0: *mut __shared_ptr_emplace<DefaultJobState, 104>,
) {
    __shared_ptr_emplace::<DefaultJobState, 104>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_DefaultJobState_f6ca_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_DefaultJobState_f6ca_vtable {
        destroy: __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_0,
        delete: __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_2614_VTABLE_0(
    p0: *mut __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner, 216>,
) {
    __shared_ptr_emplace::<DefaultWorkerThreadsTaskRunner, 216>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_2614_VTABLE_1(
    p0: *mut __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner, 216>,
) {
    __shared_ptr_emplace::<DefaultWorkerThreadsTaskRunner, 216>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_2614_VTABLE_2(
    p0: *mut __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner, 216>,
) {
    __shared_ptr_emplace::<DefaultWorkerThreadsTaskRunner, 216>::__Cr___on_zero_shared_23951(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_2614_VTABLE_3(
    p0: *const __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner, 216>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_2614_VTABLE_4(
    p0: *mut __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner, 216>,
) {
    __shared_ptr_emplace::<DefaultWorkerThreadsTaskRunner, 216>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_2614_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_2614_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_2614_vtable {
            destroy: __shared_ptr_emplace_2614_VTABLE_0,
            delete: __shared_ptr_emplace_2614_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_2614_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_2614_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_2614_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_InjectedScript_02af_VTABLE_0(
    p0: *mut __shared_ptr_emplace<InjectedScript, 208>,
) {
    __shared_ptr_emplace::<InjectedScript, 208>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_InjectedScript_02af_VTABLE_1(
    p0: *mut __shared_ptr_emplace<InjectedScript, 208>,
) {
    __shared_ptr_emplace::<InjectedScript, 208>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_InjectedScript_02af_VTABLE_2(
    p0: *mut __shared_ptr_emplace<InjectedScript, 208>,
) {
    __shared_ptr_emplace::<InjectedScript, 208>::__Cr___on_zero_shared_6ab7e(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_InjectedScript_02af_VTABLE_3(
    p0: *const __shared_ptr_emplace<InjectedScript, 208>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_InjectedScript_02af_VTABLE_4(
    p0: *mut __shared_ptr_emplace<InjectedScript, 208>,
) {
    __shared_ptr_emplace::<InjectedScript, 208>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_InjectedScript_02af_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_InjectedScript_02af_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_InjectedScript_02af_vtable {
        destroy: __shared_ptr_emplace_InjectedScript_02af_VTABLE_0,
        delete: __shared_ptr_emplace_InjectedScript_02af_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_InjectedScript_02af_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_InjectedScript_02af_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_InjectedScript_02af_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_0(
    p0: *mut __shared_ptr_emplace<StackFrame, 88>,
) {
    __shared_ptr_emplace::<StackFrame, 88>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_1(
    p0: *mut __shared_ptr_emplace<StackFrame, 88>,
) {
    __shared_ptr_emplace::<StackFrame, 88>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_2(
    p0: *mut __shared_ptr_emplace<StackFrame, 88>,
) {
    __shared_ptr_emplace::<StackFrame, 88>::__Cr___on_zero_shared_661dc(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_3(
    p0: *const __shared_ptr_emplace<StackFrame, 88>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_4(
    p0: *mut __shared_ptr_emplace<StackFrame, 88>,
) {
    __shared_ptr_emplace::<StackFrame, 88>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_StackFrame_allocator_StackFrame_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_StackFrame_allocator_StackFrame_vtable {
        destroy: __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_0,
        delete: __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_6989_VTABLE_0(p0: *mut __shared_ptr_emplace<V8DebuggerBarrier, 16>) {
    __shared_ptr_emplace::<V8DebuggerBarrier, 16>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_6989_VTABLE_1(p0: *mut __shared_ptr_emplace<V8DebuggerBarrier, 16>) {
    __shared_ptr_emplace::<V8DebuggerBarrier, 16>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_6989_VTABLE_2(p0: *mut __shared_ptr_emplace<V8DebuggerBarrier, 16>) {
    __shared_ptr_emplace::<V8DebuggerBarrier, 16>::__Cr___on_zero_shared_59394(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_6989_VTABLE_3(
    p0: *const __shared_ptr_emplace<V8DebuggerBarrier, 16>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_6989_VTABLE_4(p0: *mut __shared_ptr_emplace<V8DebuggerBarrier, 16>) {
    __shared_ptr_emplace::<V8DebuggerBarrier, 16>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_6989_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_6989_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_6989_vtable {
            destroy: __shared_ptr_emplace_6989_VTABLE_0,
            delete: __shared_ptr_emplace_6989_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_6989_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_6989_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_6989_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_0(
    p0: *mut __shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>,
) {
    __shared_ptr_emplace::<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_1(
    p0: *mut __shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>,
) {
    __shared_ptr_emplace::<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_2(
    p0: *mut __shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>,
) {
    __shared_ptr_emplace::<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>::__Cr___on_zero_shared_70b19(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_3(
    p0: *const __shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_4(
    p0: *mut __shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>,
) {
    __shared_ptr_emplace::<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_AsyncCallbacks_4194_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_AsyncCallbacks_4194_vtable {
        destroy: __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_0,
        delete: __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

impl __shared_ptr_emplace<bool, 1> {
    #[inline]
    pub unsafe fn ctor_bool(this: *mut Self, __a: allocator<bool>, __args: bool) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_bool_allocator_bool_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<bool>>::__Cr_construct_T_T_T_361_17111::<allocator<bool>, bool>(
            allocator::<bool> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<RelativeDateTimeFormatter, 88> {
    #[inline]
    pub unsafe fn ctor_Locale_ref_f3d6(
        this: *mut Self,
        __a: allocator<RelativeDateTimeFormatter>,
        __args: *mut Locale,
        __args_3: *mut NumberFormat,
        __args_4: UDateRelativeDateTimeFormatterStyle,
        __args_5: UDisplayContext,
        __args_6: *mut UErrorCode,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_dbc6_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<RelativeDateTimeFormatter>>::construct_abeb(
            allocator::<RelativeDateTimeFormatter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_60c4b(this: *mut Self) {
        allocator_traits::<allocator<RelativeDateTimeFormatter>>::destroy_RelativeDateTimeFormatter_0(
            allocator::<RelativeDateTimeFormatter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<LocalizedNumberFormatter, 312> {
    #[inline]
    pub unsafe fn ctor_LocalizedNumberFormatter_ref(
        this: *mut Self,
        __a: allocator<LocalizedNumberFormatter>,
        __args: *mut LocalizedNumberFormatter,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_d581_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<LocalizedNumberFormatter>>::construct_9fa1(
            allocator::<LocalizedNumberFormatter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_35874(this: *mut Self) {
        allocator_traits::<allocator<LocalizedNumberFormatter>>::destroy_LocalizedNumberFormatter_0(
            allocator::<LocalizedNumberFormatter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<string, 24> {
    #[inline]
    pub unsafe fn ctor_allocator_string_136(this: *mut Self, __a: allocator<string>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_string_allocator_string_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<string>>::__Cr_construct_string_0_allocator_string_ref_string_ptr_361_0a9d0(
            allocator::<string> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_00396(this: *mut Self) {
        allocator_traits::<allocator<string>>::destroy_string_ptr(
            allocator::<string> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<vector_JsType, 24> {
    #[inline]
    pub unsafe fn ctor_allocator_vector_u8(this: *mut Self, __a: allocator<vector_JsType>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<vector_JsType>>::__Cr_construct_T_T_361_d3d7f(
            allocator::<vector_JsType> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_5222(
        this: *mut Self,
        __a: allocator<vector_JsType>,
        __args: __wrap_iter<*const u8>,
        __args_3: __wrap_iter<*const u8>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<vector_JsType>>::__Cr_construct_T_T_T_T_361_b28e1(
            allocator::<vector_JsType> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_u8(this: *mut Self, __a: allocator<vector_JsType>, __args: *mut vector_JsType) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<vector_JsType>>::__Cr_construct_T_T_T_361_26b4f::<u8>(
            allocator::<vector_JsType> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<__Cr_vector_Chunk_9d677, 24> {
    #[inline]
    pub unsafe fn __Cr_ctor_allocator_vector_Chunk_136_08d02(this: *mut Self, __a: allocator<__Cr_vector_Chunk_9d677>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<__Cr_vector_Chunk_9d677>>::__Cr_construct_T_T_361_d3d7f(
            allocator::<__Cr_vector_Chunk_9d677> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<__Cr_vector_Chunk_a85c2, 24> {
    #[inline]
    pub unsafe fn __Cr_ctor_allocator_vector_Chunk_136_d5e8d(this: *mut Self, __a: allocator<__Cr_vector_Chunk_a85c2>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_vector_Chunk_26cb_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<__Cr_vector_Chunk_a85c2>>::__Cr_construct_T_T_361_d3d7f(
            allocator::<__Cr_vector_Chunk_a85c2> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<__Cr_vector_Chunk_72ce0, 24> {
    #[inline]
    pub unsafe fn __Cr_ctor_allocator_vector_Chunk_136_e04ca(this: *mut Self, __a: allocator<__Cr_vector_Chunk_72ce0>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<__Cr_vector_Chunk_72ce0>>::__Cr_construct_T_T_361_d3d7f(
            allocator::<__Cr_vector_Chunk_72ce0> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<__Cr_vector_Chunk_c13ac, 24> {
    #[inline]
    pub unsafe fn __Cr_ctor_allocator_vector_Chunk_136_e1237(this: *mut Self, __a: allocator<__Cr_vector_Chunk_c13ac>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<__Cr_vector_Chunk_c13ac>>::__Cr_construct_T_T_361_d3d7f(
            allocator::<__Cr_vector_Chunk_c13ac> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_66509(this: *mut Self) {
        allocator_traits::<allocator<__Cr_vector_Chunk_c13ac>>::destroy_vector_Chunk_0(
            allocator::<__Cr_vector_Chunk_c13ac> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_Global_Value_b758 {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_Local_Value_ref(
        this: *mut Self,
        __a: allocator<Global<Value>>,
        __args: *mut Isolate,
        __args_3: Local<Value>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_Global_Value_b758_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_Global_Value::construct_Isolate_ptr_ref(
            allocator::<Global<Value>> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_3ac82(this: *mut Self) {
        allocator_traits_allocator_Global_Value::__Cr_destroy_T_T_372_58101(
            allocator::<Global<Value>> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver, 40> {
    #[inline]
    pub unsafe fn __Cr_ctor_allocator_Resolver_136_d768e(
        this: *mut Self,
        __a: allocator<WasmModuleCompilation_Impl_Resolver>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<WasmModuleCompilation_Impl_Resolver>>::__Cr_construct_Resolver_0_allocator_Resolver_ref_Resolver_ptr_361_3edf9(allocator::<WasmModuleCompilation_Impl_Resolver> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_eadc5(this: *mut Self) {
        allocator_traits::<allocator<WasmModuleCompilation_Impl_Resolver>>::destroy_Resolver_0(
            allocator::<WasmModuleCompilation_Impl_Resolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<WasmStreaming, 8> {
    #[inline]
    pub unsafe fn ctor_unique_ptr_WasmStreamingImpl(
        this: *mut Self,
        __a: allocator<WasmStreaming>,
        __args: *mut unique_ptr_WasmStreamingImpl,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_WasmStreaming_68c6_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<WasmStreaming>>::construct_WasmStreaming_ce6b(
            allocator::<WasmStreaming> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_3996b(this: *mut Self) {
        allocator_traits::<allocator<WasmStreaming>>::destroy_WasmStreaming_0(
            allocator::<WasmStreaming> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_19cc {
    #[inline]
    pub unsafe fn ctor_UniqueArray_const_u8(
        this: *mut Self,
        __a: allocator_UniqueArray_const_u8,
        __args: *mut UniqueArray<u8, *const u8>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_19cc_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator_UniqueArray_const_u8>::construct_b298(
            allocator_UniqueArray_const_u8 { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_5a341(this: *mut Self) {
        allocator_traits::<allocator_UniqueArray_const_u8>::destroy_UniqueArray_const_u8_0(
            allocator_UniqueArray_const_u8 { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<AsyncCompilationResolver, 40> {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_9aee(
        this: *mut Self,
        __a: allocator<AsyncCompilationResolver>,
        __args: *mut Isolate,
        __args_3: Local<Context>,
        __args_4: Local<Promise_Resolver>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_8159_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<AsyncCompilationResolver>>::construct_f2c7(
            allocator::<AsyncCompilationResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_2fc4b(this: *mut Self) {
        allocator_traits::<allocator<AsyncCompilationResolver>>::destroy_AsyncCompilationResolver_0(
            allocator::<AsyncCompilationResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<AsyncInstantiateCompileResultResolver, 48> {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_376c(
        this: *mut Self,
        __a: allocator<AsyncInstantiateCompileResultResolver>,
        __args: *mut Isolate,
        __args_3: Local<Context>,
        __args_4: Local<Promise_Resolver>,
        __args_5: Local<Value>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_c0e1_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<AsyncInstantiateCompileResultResolver>>::construct_2b5b(
            allocator::<AsyncInstantiateCompileResultResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_834e2(this: *mut Self) {
        allocator_traits::<allocator<AsyncInstantiateCompileResultResolver>>::destroy_dfa4(
            allocator::<AsyncInstantiateCompileResultResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<CodeCacheForTesting, 48> {
    #[inline]
    pub unsafe fn ctor_allocator_CodeCacheForTesting(this: *mut Self, __a: allocator<CodeCacheForTesting>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_35ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<CodeCacheForTesting>>::construct_CodeCacheForTesting_0(
            allocator::<CodeCacheForTesting> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_b44fe(this: *mut Self) {
        allocator_traits::<allocator<CodeCacheForTesting>>::destroy_CodeCacheForTesting_0(
            allocator::<CodeCacheForTesting> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<CppgcPlatformAdapter, 40> {
    #[inline]
    pub unsafe fn ctor_Platform_ptr_ref(this: *mut Self, __a: allocator<CppgcPlatformAdapter>, __args: *mut Platform) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_8f17_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<CppgcPlatformAdapter>>::construct_782f(
            allocator::<CppgcPlatformAdapter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<DefaultInSandboxAllocator, 40> {
    #[inline]
    pub unsafe fn ctor_Sandbox_ptr(this: *mut Self, __a: allocator<DefaultInSandboxAllocator>, __args: *mut Sandbox) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_00d4_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DefaultInSandboxAllocator>>::construct_1d83(
            allocator::<DefaultInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_cfd7f(this: *mut Self) {
        allocator_traits::<allocator<DefaultInSandboxAllocator>>::destroy_DefaultInSandboxAllocator_0(
            allocator::<DefaultInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<Counters, 8944> {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr(
        this: *mut Self,
        __a: allocator<Counters>,
        __args: *mut crate::src::execution::isolate::Isolate,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_Counters_allocator_Counters_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<Counters>>::construct_Counters_Isolate_ptr_0(
            allocator::<Counters> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_66df2(this: *mut Self) {
        allocator_traits::<allocator<Counters>>::destroy_Counters_0(
            allocator::<Counters> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<FutexManagedObjectWaitList, 16> {
    #[inline]
    pub unsafe fn ctor_allocator_FutexManagedObjectWaitList(
        this: *mut Self,
        __a: allocator<FutexManagedObjectWaitList>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_05e3_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<FutexManagedObjectWaitList>>::construct_FutexManagedObjectWaitList_0(
            allocator::<FutexManagedObjectWaitList> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<IcuBreakIteratorWithText, 16> {
    #[inline]
    pub unsafe fn ctor_unique_ptr_BreakIterator(
        this: *mut Self,
        __a: allocator<IcuBreakIteratorWithText>,
        __args: *mut unique_ptr_BreakIterator,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_0df9_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<IcuBreakIteratorWithText>>::construct_d651(
            allocator::<IcuBreakIteratorWithText> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_1e1b(
        this: *mut Self,
        __a: allocator<IcuBreakIteratorWithText>,
        __args: *mut crate::src::execution::isolate::Isolate,
        __args_3: *mut unique_ptr_BreakIterator,
        __args_4: *mut DirectHandle<String_>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_0df9_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<IcuBreakIteratorWithText>>::construct_c6d1(
            allocator::<IcuBreakIteratorWithText> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_17482(this: *mut Self) {
        allocator_traits::<allocator<IcuBreakIteratorWithText>>::destroy_IcuBreakIteratorWithText_0(
            allocator::<IcuBreakIteratorWithText> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<OperationsBarrier, 32> {
    #[inline]
    pub unsafe fn ctor_allocator_OperationsBarrier(this: *mut Self, __a: allocator<OperationsBarrier>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_52b4_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<OperationsBarrier>>::construct_OperationsBarrier_0(
            allocator::<OperationsBarrier> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_63c20(this: *mut Self) {
        allocator_traits::<allocator<OperationsBarrier>>::destroy_OperationsBarrier_0(
            allocator::<OperationsBarrier> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<WasmDispatchTableData, 40> {
    #[inline]
    pub unsafe fn ctor_allocator_WasmDispatchTableData(this: *mut Self, __a: allocator<WasmDispatchTableData>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_3dd8_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<WasmDispatchTableData>>::construct_WasmDispatchTableData_0(
            allocator::<WasmDispatchTableData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_a0f14(this: *mut Self) {
        allocator_traits::<allocator<WasmDispatchTableData>>::destroy_WasmDispatchTableData_0(
            allocator::<WasmDispatchTableData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<OsrHelper, 16> {
    #[inline]
    pub unsafe fn ctor_OptimizedCompilationInfo_ptr(
        this: *mut Self,
        __a: allocator<OsrHelper>,
        __args: *mut OptimizedCompilationInfo,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<OsrHelper>>::construct_OsrHelper_ed13(
            allocator::<OsrHelper> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<Recorder, 104> {
    #[inline]
    pub unsafe fn ctor_allocator_Recorder(this: *mut Self, __a: allocator<Recorder>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<Recorder>>::construct_Recorder_0(
            allocator::<Recorder> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_6c08b(this: *mut Self) {
        allocator_traits::<allocator<Recorder>>::destroy_Recorder_0(
            allocator::<Recorder> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<NativeModuleWireBytesStorage, 24> {
    #[inline]
    pub unsafe fn ctor_shared_ptr_UniqueArray_const_u8(
        this: *mut Self,
        __a: allocator<NativeModuleWireBytesStorage>,
        __args: *mut shared_ptr_UniqueArray_const_u8,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_3784_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<NativeModuleWireBytesStorage>>::construct_0023(
            allocator::<NativeModuleWireBytesStorage> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_a51a0(this: *mut Self) {
        allocator_traits::<allocator<NativeModuleWireBytesStorage>>::destroy_NativeModuleWireBytesStorage_0(
            allocator::<NativeModuleWireBytesStorage> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<StreamingDecoder_SectionBuffer, 40> {
    #[inline]
    pub unsafe fn ctor_u32_ref_u8_ref_c6db(
        this: *mut Self,
        __a: allocator<StreamingDecoder_SectionBuffer>,
        __args: u32,
        __args_3: u8,
        __args_4: usize,
        __args_5: base_Vector_d161b<u8>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_SectionBuffer_f433_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<StreamingDecoder_SectionBuffer>>::construct_SectionBuffer_f33a(
            allocator::<StreamingDecoder_SectionBuffer> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_2831c(this: *mut Self) {
        allocator_traits::<allocator<StreamingDecoder_SectionBuffer>>::destroy_SectionBuffer_0(
            allocator::<StreamingDecoder_SectionBuffer> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<WasmModule, 824> {
    #[inline]
    pub unsafe fn ctor_allocator_WasmModule(this: *mut Self, __a: allocator<WasmModule>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<WasmModule>>::construct_WasmModule_0(
            allocator::<WasmModule> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_62a17(this: *mut Self) {
        allocator_traits::<allocator<WasmModule>>::destroy_WasmModule_0(
            allocator::<WasmModule> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<WasmModuleCoverageData, 24> {
    #[inline]
    pub unsafe fn ctor_u32_ref(this: *mut Self, __a: allocator<WasmModuleCoverageData>, __args: u32) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_65ea_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<WasmModuleCoverageData>>::construct_WasmModuleCoverageData_u32_ref_0(
            allocator::<WasmModuleCoverageData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_673d0(this: *mut Self) {
        allocator_traits::<allocator<WasmModuleCoverageData>>::destroy_WasmModuleCoverageData_0(
            allocator::<WasmModuleCoverageData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<DefaultForegroundTaskRunner, 184> {
    #[inline]
    pub unsafe fn ctor_IdleTaskSupport_ref_fn(
        this: *mut Self,
        __a: allocator<DefaultForegroundTaskRunner>,
        __args: IdleTaskSupport,
        __args_3: Option<unsafe fn() -> f64>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_ecb4_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DefaultForegroundTaskRunner>>::construct_881a(
            allocator::<DefaultForegroundTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_7253b(this: *mut Self) {
        allocator_traits::<allocator<DefaultForegroundTaskRunner>>::destroy_DefaultForegroundTaskRunner_0(
            allocator::<DefaultForegroundTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<DefaultJobState, 104> {
    #[inline]
    pub unsafe fn ctor_Platform_ptr_ref_67ec(
        this: *mut Self,
        __a: allocator<DefaultJobState>,
        __args: *mut Platform,
        __args_3: *mut __Cr_unique_ptr_JobTask_1a2db,
        __args_4: *mut TaskPriority,
        __args_5: *mut usize,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DefaultJobState>>::construct_DefaultJobState_96f3(
            allocator::<DefaultJobState> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_30f00(this: *mut Self) {
        allocator_traits::<allocator<DefaultJobState>>::destroy_DefaultJobState_0(
            allocator::<DefaultJobState> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<DefaultWorkerThreadsTaskRunner, 216> {
    #[inline]
    pub unsafe fn ctor_i32_ref_fn_Priority(
        this: *mut Self,
        __a: allocator<DefaultWorkerThreadsTaskRunner>,
        __args: i32,
        __args_3: Option<unsafe fn() -> f64>,
        __args_4: Thread_Priority,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_2614_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DefaultWorkerThreadsTaskRunner>>::construct_223a(
            allocator::<DefaultWorkerThreadsTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_23951(this: *mut Self) {
        allocator_traits::<allocator<DefaultWorkerThreadsTaskRunner>>::destroy_DefaultWorkerThreadsTaskRunner_0(
            allocator::<DefaultWorkerThreadsTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<InjectedScript, 208> {
    #[inline]
    pub unsafe fn ctor_InspectedContext_ptr_i32_ref(
        this: *mut Self,
        __a: allocator<InjectedScript>,
        __args: *mut InspectedContext,
        __args_3: i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_InjectedScript_02af_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<InjectedScript>>::construct_InjectedScript_2f0a(
            allocator::<InjectedScript> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_6ab7e(this: *mut Self) {
        allocator_traits::<allocator<InjectedScript>>::destroy_InjectedScript_0(
            allocator::<InjectedScript> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<StackFrame, 88> {
    #[inline]
    pub unsafe fn ctor_String16_i32_ref_016d(
        this: *mut Self,
        __a: allocator<StackFrame>,
        __args: *mut String16,
        __args_3: i32,
        __args_4: *mut String16,
        __args_5: i32,
        __args_6: i32,
        __args_7: bool,
        __args_8: bool,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<StackFrame>>::construct_StackFrame_77d0(
            allocator::<StackFrame> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
            __args_7,
            __args_8,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_661dc(this: *mut Self) {
        allocator_traits::<allocator<StackFrame>>::destroy_StackFrame_0(
            allocator::<StackFrame> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<V8DebuggerBarrier, 16> {
    #[inline]
    pub unsafe fn ctor_0afa(
        this: *mut Self,
        __a: allocator<V8DebuggerBarrier>,
        __args: *mut V8InspectorClient,
        __args_3: i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_6989_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<V8DebuggerBarrier>>::construct_8bcd(
            allocator::<V8DebuggerBarrier> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_59394(this: *mut Self) {
        allocator_traits::<allocator<V8DebuggerBarrier>>::destroy_V8DebuggerBarrier_0(
            allocator::<V8DebuggerBarrier> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks, 64> {
    #[inline]
    pub unsafe fn ctor_allocator_AsyncCallbacks(
        this: *mut Self,
        __a: allocator<V8HeapProfilerAgentImpl_AsyncCallbacks>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<V8HeapProfilerAgentImpl_AsyncCallbacks>>::construct_AsyncCallbacks_0(
            allocator::<V8HeapProfilerAgentImpl_AsyncCallbacks> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_70b19(this: *mut Self) {
        allocator_traits::<allocator<V8HeapProfilerAgentImpl_AsyncCallbacks>>::destroy_AsyncCallbacks_0(
            allocator::<V8HeapProfilerAgentImpl_AsyncCallbacks> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<WasmWrapperHandle, 16> {
    #[inline]
    pub unsafe fn __Cr___on_zero_shared_02ec7(this: *mut Self) {
        allocator_traits::<allocator<WasmWrapperHandle>>::destroy_WasmWrapperHandle_0(
            allocator::<WasmWrapperHandle> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl shared_ptr<vector_JsType, *const vector_JsType> {
    #[inline]
    pub unsafe fn new_vector_u8_0(__p: *mut vector_JsType) -> Self {
        let mut hold = unique_ptr_vector_u8::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_vector_u8_ptr_2732>())
                    as *mut __shared_ptr_pointer_vector_u8_ptr_2732,
                __shared_ptr_pointer_vector_u8_ptr_2732::new_vector_u8_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<vector_JsType, vector_JsType>),
                    rt::zeroed!(allocator<vector_JsType>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_vector_u8::release(&raw mut hold);
        this
    }
}

impl shared_ptr<ListFormatter, *mut ListFormatter> {
    #[inline]
    pub unsafe fn new_ListFormatter_0(__p: *mut ListFormatter) -> Self {
        let mut hold = unique_ptr_ListFormatter::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_a244>()) as *mut __shared_ptr_pointer_a244,
                __shared_ptr_pointer_a244::new_ListFormatter_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ListFormatter, ListFormatter>),
                    rt::zeroed!(allocator<ListFormatter>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_ListFormatter::release(&raw mut hold);
        this
    }
}

impl shared_ptr<Locale, *mut Locale> {
    #[inline]
    pub unsafe fn new_Locale_0(__p: *mut Locale) -> Self {
        let mut hold = unique_ptr_Locale::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Locale_ptr_4ded>())
                    as *mut __shared_ptr_pointer_Locale_ptr_4ded,
                __shared_ptr_pointer_Locale_ptr_4ded::new_Locale_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<Locale, Locale>),
                    rt::zeroed!(allocator<Locale>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_Locale::release(&raw mut hold);
        this
    }
}

impl shared_ptr<__empty_state_i8, *mut __empty_state_i8> {
    #[inline]
    pub unsafe fn new___empty_state_i8_0(__p: *mut __empty_state_i8) -> Self {
        let mut hold = unique_ptr___empty_state_i8::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_8991>()) as *mut __shared_ptr_pointer_8991,
                __shared_ptr_pointer_8991::new___empty_state_i8_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<__empty_state_i8, __empty_state_i8>),
                    rt::zeroed!(allocator<__empty_state_i8>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr___empty_state_i8::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn reset___empty_state_i8_0(this: *mut Self, __p: *mut __empty_state_i8) {
        Self::swap(&mut rt::scoped(Self::new___empty_state_i8_0(__p)).0, this);
    }
}

impl shared_ptr<CompilationStatistics, *mut CompilationStatistics> {
    #[inline]
    pub unsafe fn new_CompilationStatistics_0(__p: *mut CompilationStatistics) -> Self {
        let mut hold = unique_ptr_CompilationStatistics::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_099a>()) as *mut __shared_ptr_pointer_099a,
                __shared_ptr_pointer_099a::new_CompilationStatistics_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<CompilationStatistics, CompilationStatistics>),
                    rt::zeroed!(allocator<CompilationStatistics>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_CompilationStatistics::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn reset_CompilationStatistics_0(this: *mut Self, __p: *mut CompilationStatistics) {
        Self::swap(&mut rt::scoped(Self::new_CompilationStatistics_0(__p)).0, this);
    }
}

impl shared_ptr<DisplayNamesInternal, *mut DisplayNamesInternal> {
    #[inline]
    pub unsafe fn new_DisplayNamesInternal_0(__p: *mut DisplayNamesInternal) -> Self {
        let mut hold = unique_ptr_DisplayNamesInternal::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_f6b5>()) as *mut __shared_ptr_pointer_f6b5,
                __shared_ptr_pointer_f6b5::new_DisplayNamesInternal_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<DisplayNamesInternal, DisplayNamesInternal>),
                    rt::zeroed!(allocator<DisplayNamesInternal>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_DisplayNamesInternal::release(&raw mut hold);
        this
    }
}

impl shared_ptr<JSHeapBroker, *mut JSHeapBroker> {
    #[inline]
    pub unsafe fn new_JSHeapBroker_0(__p: *mut JSHeapBroker) -> Self {
        let mut hold = unique_ptr_JSHeapBroker::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_JSHeapBroker_ptr_856b>())
                    as *mut __shared_ptr_pointer_JSHeapBroker_ptr_856b,
                __shared_ptr_pointer_JSHeapBroker_ptr_856b::new_JSHeapBroker_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<JSHeapBroker, JSHeapBroker>),
                    rt::zeroed!(allocator<JSHeapBroker>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_JSHeapBroker::release(&raw mut hold);
        this
    }
}

impl shared_ptr<CompilationResultResolver, *mut CompilationResultResolver> {
    #[inline]
    pub unsafe fn new_AsyncCompilationResolver_0(__p: *mut AsyncCompilationResolver) -> Self {
        let mut hold = unique_ptr_AsyncCompilationResolver::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut CompilationResultResolver,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_3e14>()) as *mut __shared_ptr_pointer_3e14,
                __shared_ptr_pointer_3e14::new_AsyncCompilationResolver_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<CompilationResultResolver, AsyncCompilationResolver>),
                    rt::zeroed!(allocator<AsyncCompilationResolver>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_AsyncCompilationResolver::release(&raw mut hold);
        this
    }
}

impl shared_ptr_FastApiData_array {
    #[inline]
    pub unsafe fn new_FastApiData_0(__p: *mut FastApiData) -> Self {
        let mut hold = unique_ptr_FastApiData::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_FastApiData_ptr_b585>())
                    as *mut __shared_ptr_pointer_FastApiData_ptr_b585,
                __shared_ptr_pointer_FastApiData_ptr_b585::new_FastApiData_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_FastApiData_array___shared_ptr_default_delete_FastApiData_array_FastApiData),
                    rt::zeroed!(allocator<FastApiData>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_FastApiData::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn op_index(self, __i: isize) -> *mut FastApiData { self.__ptr_.offset(__i) }
}

impl shared_ptr<NativeModule, *mut NativeModule> {
    #[inline]
    pub unsafe fn new_NativeModule_0(__p: *mut NativeModule) -> Self {
        let mut hold = unique_ptr_NativeModule::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_NativeModule_ptr_a4b4>())
                    as *mut __shared_ptr_pointer_NativeModule_ptr_a4b4,
                __shared_ptr_pointer_NativeModule_ptr_a4b4::new_NativeModule_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<NativeModule, NativeModule>),
                    rt::zeroed!(allocator<NativeModule>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_NativeModule::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn reset_NativeModule_0(this: *mut Self, __p: *mut NativeModule) {
        Self::swap(&mut rt::scoped(Self::new_NativeModule_0(__p)).0, this);
    }
}

impl shared_ptr<AsyncStackTrace, *mut AsyncStackTrace> {
    #[inline]
    pub unsafe fn new_AsyncStackTrace_0(__p: *mut AsyncStackTrace) -> Self {
        let mut hold = unique_ptr_AsyncStackTrace::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_c37f>()) as *mut __shared_ptr_pointer_c37f,
                __shared_ptr_pointer_c37f::new_AsyncStackTrace_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<AsyncStackTrace, AsyncStackTrace>),
                    rt::zeroed!(allocator<AsyncStackTrace>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_AsyncStackTrace::release(&raw mut hold);
        this
    }
}

impl shared_ptr<EvaluateCallback, *mut EvaluateCallback> {
    #[inline]
    pub unsafe fn new_91f4(__p: *mut EvaluateCallbackWrapper<Backend_AwaitPromiseCallback>) -> Self {
        let mut hold = unique_ptr_f295::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut EvaluateCallback,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_32eb>()) as *mut __shared_ptr_pointer_32eb,
                __shared_ptr_pointer_32eb::new_EvaluateCallbackWrapper_AwaitPromiseCallback_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_cee9),
                    rt::zeroed!(allocator<EvaluateCallbackWrapper<Backend_AwaitPromiseCallback>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_f295::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn new_1f9b(__p: *mut EvaluateCallbackWrapper<Backend_CallFunctionOnCallback>) -> Self {
        let mut hold = unique_ptr_4a63::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut EvaluateCallback,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_3555>()) as *mut __shared_ptr_pointer_3555,
                __shared_ptr_pointer_3555::new_EvaluateCallbackWrapper_CallFunctionOnCallback_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_62d1),
                    rt::zeroed!(allocator<EvaluateCallbackWrapper<Backend_CallFunctionOnCallback>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_4a63::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn new_14f7(__p: *mut EvaluateCallbackWrapper<Backend_EvaluateCallback>) -> Self {
        let mut hold = unique_ptr_5659::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut EvaluateCallback,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_42e5>()) as *mut __shared_ptr_pointer_42e5,
                __shared_ptr_pointer_42e5::new_EvaluateCallbackWrapper_EvaluateCallback_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_f1cc),
                    rt::zeroed!(allocator<EvaluateCallbackWrapper<Backend_EvaluateCallback>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_5659::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn new_6420(__p: *mut EvaluateCallbackWrapper<Backend_RunScriptCallback>) -> Self {
        let mut hold = __Cr_unique_ptr_8dd9_98dd9::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut EvaluateCallback,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_001c>()) as *mut __shared_ptr_pointer_001c,
                __shared_ptr_pointer_001c::new_EvaluateCallbackWrapper_RunScriptCallback_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_e890),
                    rt::zeroed!(allocator<EvaluateCallbackWrapper<Backend_RunScriptCallback>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_8dd9_98dd9::release(&raw mut hold);
        this
    }
}

impl shared_ptr<InspectedContext, *mut InspectedContext> {
    #[inline]
    pub unsafe fn new_InspectedContext_0(__p: *mut InspectedContext) -> Self {
        let mut hold = unique_ptr_InspectedContext::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_ecfa>()) as *mut __shared_ptr_pointer_ecfa,
                __shared_ptr_pointer_ecfa::new_InspectedContext_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<InspectedContext, InspectedContext>),
                    rt::zeroed!(allocator<InspectedContext>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_InspectedContext::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn reset_InspectedContext_0(this: *mut Self, __p: *mut InspectedContext) {
        Self::swap(&mut rt::scoped(Self::new_InspectedContext_0(__p)).0, this);
    }
}

impl shared_ptr<V8InspectorImpl_EvaluateScope_CancelToken, *mut V8InspectorImpl_EvaluateScope_CancelToken> {
    #[inline]
    pub unsafe fn new_CancelToken_0(__p: *mut V8InspectorImpl_EvaluateScope_CancelToken) -> Self {
        let mut hold = unique_ptr_CancelToken::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_CancelToken_ptr_aa3d>())
                    as *mut __shared_ptr_pointer_CancelToken_ptr_aa3d,
                __shared_ptr_pointer_CancelToken_ptr_aa3d::new_CancelToken_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<V8InspectorImpl_EvaluateScope_CancelToken, V8InspectorImpl_EvaluateScope_CancelToken>),
                    rt::zeroed!(allocator<V8InspectorImpl_EvaluateScope_CancelToken>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_CancelToken::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn reset_CancelToken_0(this: *mut Self, __p: *mut V8InspectorImpl_EvaluateScope_CancelToken) {
        Self::swap(&mut rt::scoped(Self::new_CancelToken_0(__p)).0, this);
    }
}

impl shared_ptr<V8InspectorSessionImpl, *mut V8InspectorSessionImpl> {
    #[inline]
    pub unsafe fn new_V8InspectorSessionImpl_0(__p: *mut V8InspectorSessionImpl) -> Self {
        let mut hold = unique_ptr_V8InspectorSessionImpl::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_8da1>()) as *mut __shared_ptr_pointer_8da1,
                __shared_ptr_pointer_8da1::new_V8InspectorSessionImpl_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<V8InspectorSessionImpl, V8InspectorSessionImpl>),
                    rt::zeroed!(allocator<V8InspectorSessionImpl>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_V8InspectorSessionImpl::release(&raw mut hold);
        this
    }
}

impl shared_ptr<UMemory, *mut UMemory> {
    #[inline]
    pub unsafe fn new_LocalizedNumberFormatter_0(
        __r: *mut shared_ptr<LocalizedNumberFormatter, *mut LocalizedNumberFormatter>,
    ) -> Self {
        let this = Self {
            __ptr_: if (*__r).__ptr_.is_null() {
                std::ptr::null_mut::<UMemory>()
            } else {
                ((*__r).__ptr_ as *mut u8).add(288) as *mut UMemory
            },
            __cntrl_: (*__r).__cntrl_,
            _of: std::marker::PhantomData,
        };
        (*__r).__ptr_ = std::ptr::null_mut::<LocalizedNumberFormatter>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_const_i8_array {
    #[inline]
    pub unsafe fn new_i8_array_0709(__r: *mut unique_ptr_i8_array) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_i8_ptr_822f>())
                    as *mut __shared_ptr_pointer_i8_ptr_822f,
                __shared_ptr_pointer_i8_ptr_822f::new(
                    (*__r).get(),
                    *unique_ptr_i8_array::get_deleter(__r),
                    rt::zeroed!(allocator<[i8; 0]>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_i8_ptr_822f>()
        } as *mut __shared_weak_count;
        unique_ptr_i8_array::__Cr_release_abd2b(__r);
        this
    }

    #[inline]
    pub unsafe fn op_assign_i8_array_1f88(this: *mut Self, __r: *mut unique_ptr_i8_array) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_i8_array_0709(__r)).0, this);
        this
    }
}

impl shared_ptr<PlainDate, *const PlainDate> {
    #[inline]
    pub unsafe fn new_PlainDate_b078(__r: *mut unique_ptr_PlainDate) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_PlainDate_ptr_93a6>())
                    as *mut __shared_ptr_pointer_PlainDate_ptr_93a6,
                __shared_ptr_pointer_PlainDate_ptr_93a6::new_PlainDate_ptr(
                    (*__r).get(),
                    *unique_ptr_PlainDate::get_deleter(__r),
                    rt::zeroed!(allocator<PlainDate>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_PlainDate_ptr_93a6>()
        } as *mut __shared_weak_count;
        unique_ptr_PlainDate::release(__r);
        this
    }

    #[inline]
    pub unsafe fn op_assign_PlainDate_39d3(this: *mut Self, __r: *mut unique_ptr_PlainDate) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_PlainDate_b078(__r)).0, this);
        this
    }
}

impl shared_ptr<ZonedDateTime, *const ZonedDateTime> {
    #[inline]
    pub unsafe fn new_ZonedDateTime_39e0(__r: *mut unique_ptr_ZonedDateTime) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_2e3b>()) as *mut __shared_ptr_pointer_2e3b,
                __shared_ptr_pointer_2e3b::new_ZonedDateTime_ptr(
                    (*__r).get(),
                    *unique_ptr_ZonedDateTime::get_deleter(__r),
                    rt::zeroed!(allocator<ZonedDateTime>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_2e3b>()
        } as *mut __shared_weak_count;
        unique_ptr_ZonedDateTime::release(__r);
        this
    }

    #[inline]
    pub unsafe fn op_assign_ZonedDateTime_f263(this: *mut Self, __r: *mut unique_ptr_ZonedDateTime) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_ZonedDateTime_39e0(__r)).0, this);
        this
    }
}

impl shared_ptr<IncrementalMarkingSchedule, *mut IncrementalMarkingSchedule> {
    #[inline]
    pub unsafe fn new_1dc4(__r: *mut unique_ptr_IncrementalMarkingSchedule) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_62d0>()) as *mut __shared_ptr_pointer_62d0,
                __shared_ptr_pointer_62d0::new_IncrementalMarkingSchedule_ptr(
                    (*__r).get(),
                    *unique_ptr_IncrementalMarkingSchedule::get_deleter(__r),
                    rt::zeroed!(allocator<IncrementalMarkingSchedule>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_62d0>()
        } as *mut __shared_weak_count;
        unique_ptr_IncrementalMarkingSchedule::release(__r);
        this
    }

    #[inline]
    pub unsafe fn op_assign_24fa(this: *mut Self, __r: *mut unique_ptr_IncrementalMarkingSchedule) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_1dc4(__r)).0, this);
        this
    }
}

impl shared_ptr<BreakIterator, *mut BreakIterator> {
    #[inline]
    pub unsafe fn new_BreakIterator_cb2a(__r: *mut unique_ptr_BreakIterator) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_0a70>()) as *mut __shared_ptr_pointer_0a70,
                __shared_ptr_pointer_0a70::new_BreakIterator_ptr(
                    (*__r).get(),
                    *unique_ptr_BreakIterator::get_deleter(__r),
                    rt::zeroed!(allocator<BreakIterator>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_0a70>()
        } as *mut __shared_weak_count;
        unique_ptr_BreakIterator::release(__r);
        this
    }
}

impl shared_ptr<Collator, *mut Collator> {
    #[inline]
    pub unsafe fn new_Collator_d3ae(__r: *mut unique_ptr_Collator) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Collator_ptr_0828>())
                    as *mut __shared_ptr_pointer_Collator_ptr_0828,
                __shared_ptr_pointer_Collator_ptr_0828::new_Collator_ptr(
                    (*__r).get(),
                    *unique_ptr_Collator::get_deleter(__r),
                    rt::zeroed!(allocator<Collator>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_Collator_ptr_0828>()
        } as *mut __shared_weak_count;
        unique_ptr_Collator::release(__r);
        this
    }
}

impl shared_ptr<DateIntervalFormat, *mut DateIntervalFormat> {
    #[inline]
    pub unsafe fn new_abef(__r: *mut unique_ptr_DateIntervalFormat) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_71ef>()) as *mut __shared_ptr_pointer_71ef,
                __shared_ptr_pointer_71ef::new_DateIntervalFormat_ptr(
                    (*__r).get(),
                    *unique_ptr_DateIntervalFormat::get_deleter(__r),
                    rt::zeroed!(allocator<DateIntervalFormat>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_71ef>()
        } as *mut __shared_weak_count;
        unique_ptr_DateIntervalFormat::release(__r);
        this
    }
}

impl shared_ptr<SimpleDateFormat, *mut SimpleDateFormat> {
    #[inline]
    pub unsafe fn new_SimpleDateFormat_9da7(__r: *mut unique_ptr_SimpleDateFormat) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_9833>()) as *mut __shared_ptr_pointer_9833,
                __shared_ptr_pointer_9833::new_SimpleDateFormat_ptr(
                    (*__r).get(),
                    *unique_ptr_SimpleDateFormat::get_deleter(__r),
                    rt::zeroed!(allocator<SimpleDateFormat>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_9833>()
        } as *mut __shared_weak_count;
        unique_ptr_SimpleDateFormat::release(__r);
        this
    }
}

impl shared_ptr<Duration, *mut Duration> {
    #[inline]
    pub unsafe fn new_Duration_87e5(__r: *mut unique_ptr_Duration) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Duration_ptr_5809>())
                    as *mut __shared_ptr_pointer_Duration_ptr_5809,
                __shared_ptr_pointer_Duration_ptr_5809::new_Duration_ptr(
                    (*__r).get(),
                    *unique_ptr_Duration::get_deleter(__r),
                    rt::zeroed!(allocator<Duration>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_Duration_ptr_5809>()
        } as *mut __shared_weak_count;
        unique_ptr_Duration::release(__r);
        this
    }
}

impl shared_ptr<Instant, *mut Instant> {
    #[inline]
    pub unsafe fn new_Instant_default_delete_Instant_0(__r: *mut unique_ptr_Instant) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Instant_ptr_822d>())
                    as *mut __shared_ptr_pointer_Instant_ptr_822d,
                __shared_ptr_pointer_Instant_ptr_822d::new_Instant_ptr(
                    (*__r).get(),
                    *unique_ptr_Instant::get_deleter(__r),
                    rt::zeroed!(allocator<Instant>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_Instant_ptr_822d>()
        } as *mut __shared_weak_count;
        unique_ptr_Instant::release(__r);
        this
    }
}

impl shared_ptr<PlainDate, *mut PlainDate> {
    #[inline]
    pub unsafe fn new_PlainDate_3eba(__r: *mut unique_ptr_PlainDate) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_PlainDate_ptr_93a6>())
                    as *mut __shared_ptr_pointer_PlainDate_ptr_93a6,
                __shared_ptr_pointer_PlainDate_ptr_93a6::new_PlainDate_ptr(
                    (*__r).get(),
                    *unique_ptr_PlainDate::get_deleter(__r),
                    rt::zeroed!(allocator<PlainDate>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_PlainDate_ptr_93a6>()
        } as *mut __shared_weak_count;
        unique_ptr_PlainDate::release(__r);
        this
    }
}

impl shared_ptr<PlainDateTime, *mut PlainDateTime> {
    #[inline]
    pub unsafe fn new_PlainDateTime_54bc(__r: *mut unique_ptr_PlainDateTime) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_7b24>()) as *mut __shared_ptr_pointer_7b24,
                __shared_ptr_pointer_7b24::new_PlainDateTime_ptr(
                    (*__r).get(),
                    *unique_ptr_PlainDateTime::get_deleter(__r),
                    rt::zeroed!(allocator<PlainDateTime>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_7b24>()
        } as *mut __shared_weak_count;
        unique_ptr_PlainDateTime::release(__r);
        this
    }
}

impl shared_ptr<PlainMonthDay, *mut PlainMonthDay> {
    #[inline]
    pub unsafe fn new_PlainMonthDay_1a24(__r: *mut unique_ptr_PlainMonthDay) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_d801>()) as *mut __shared_ptr_pointer_d801,
                __shared_ptr_pointer_d801::new_PlainMonthDay_ptr(
                    (*__r).get(),
                    *unique_ptr_PlainMonthDay::get_deleter(__r),
                    rt::zeroed!(allocator<PlainMonthDay>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_d801>()
        } as *mut __shared_weak_count;
        unique_ptr_PlainMonthDay::release(__r);
        this
    }
}

impl shared_ptr<PlainTime, *mut PlainTime> {
    #[inline]
    pub unsafe fn new_PlainTime_31b3(__r: *mut unique_ptr_PlainTime) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_PlainTime_ptr_8013>())
                    as *mut __shared_ptr_pointer_PlainTime_ptr_8013,
                __shared_ptr_pointer_PlainTime_ptr_8013::new_PlainTime_ptr(
                    (*__r).get(),
                    *unique_ptr_PlainTime::get_deleter(__r),
                    rt::zeroed!(allocator<PlainTime>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_PlainTime_ptr_8013>()
        } as *mut __shared_weak_count;
        unique_ptr_PlainTime::release(__r);
        this
    }
}

impl shared_ptr<PlainYearMonth, *mut PlainYearMonth> {
    #[inline]
    pub unsafe fn new_PlainYearMonth_eaf8(__r: *mut unique_ptr_PlainYearMonth) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_97fc>()) as *mut __shared_ptr_pointer_97fc,
                __shared_ptr_pointer_97fc::new_PlainYearMonth_ptr(
                    (*__r).get(),
                    *unique_ptr_PlainYearMonth::get_deleter(__r),
                    rt::zeroed!(allocator<PlainYearMonth>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_97fc>()
        } as *mut __shared_weak_count;
        unique_ptr_PlainYearMonth::release(__r);
        this
    }
}

impl shared_ptr<ZonedDateTime, *mut ZonedDateTime> {
    #[inline]
    pub unsafe fn new_ZonedDateTime_c8de(__r: *mut unique_ptr_ZonedDateTime) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_2e3b>()) as *mut __shared_ptr_pointer_2e3b,
                __shared_ptr_pointer_2e3b::new_ZonedDateTime_ptr(
                    (*__r).get(),
                    *unique_ptr_ZonedDateTime::get_deleter(__r),
                    rt::zeroed!(allocator<ZonedDateTime>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_2e3b>()
        } as *mut __shared_weak_count;
        unique_ptr_ZonedDateTime::release(__r);
        this
    }
}

impl shared_ptr<PageAllocator, *mut PageAllocator> {
    #[inline]
    pub unsafe fn new_8618(__r: *mut unique_ptr_VirtualAddressSpacePageAllocator) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get() as *mut PageAllocator,
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_91e1>()) as *mut __shared_ptr_pointer_91e1,
                __shared_ptr_pointer_91e1::new_VirtualAddressSpacePageAllocator_ptr(
                    (*__r).get(),
                    *unique_ptr_VirtualAddressSpacePageAllocator::get_deleter(__r),
                    rt::zeroed!(allocator<VirtualAddressSpacePageAllocator>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_91e1>()
        } as *mut __shared_weak_count;
        unique_ptr_VirtualAddressSpacePageAllocator::release(__r);
        this
    }

    #[inline]
    pub unsafe fn op_assign_45ea(this: *mut Self, __r: *mut unique_ptr_VirtualAddressSpacePageAllocator) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_8618(__r)).0, this);
        this
    }
}

impl shared_ptr<BackingStore, *mut BackingStore> {
    #[inline]
    pub unsafe fn new_BackingStore_f7ca(__r: *mut __Cr_unique_ptr_BackingStore_43bf7) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(rt::operator_new(size_of::<__shared_ptr_pointer_BackingStore_ptr_3c1f>()) as *mut __shared_ptr_pointer_BackingStore_ptr_3c1f, __shared_ptr_pointer_BackingStore_ptr_3c1f::__Cr_new_BackingStore_ptr_default_delete_BackingStore_al_43790((*__r).get(), *__Cr_unique_ptr_BackingStore_43bf7::get_deleter(__r), rt::zeroed!(allocator<BackingStore>)))
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_BackingStore_ptr_3c1f>()
        } as *mut __shared_weak_count;
        __Cr_unique_ptr_BackingStore_43bf7::release(__r);
        this
    }

    #[inline]
    pub unsafe fn op_assign_BackingStore_4c23(
        this: *mut Self,
        __r: *mut __Cr_unique_ptr_BackingStore_43bf7,
    ) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_BackingStore_f7ca(__r)).0, this);
        this
    }
}

impl shared_ptr<Coverage, *mut Coverage> {
    #[inline]
    pub unsafe fn new_Coverage_99e2(__r: *mut unique_ptr_Coverage) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Coverage_ptr_c6c3>())
                    as *mut __shared_ptr_pointer_Coverage_ptr_c6c3,
                __shared_ptr_pointer_Coverage_ptr_c6c3::new_Coverage_ptr(
                    (*__r).get(),
                    *unique_ptr_Coverage::get_deleter(__r),
                    rt::zeroed!(allocator<Coverage>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_Coverage_ptr_c6c3>()
        } as *mut __shared_weak_count;
        unique_ptr_Coverage::release(__r);
        this
    }
}

impl shared_ptr<PluralRulesInternal, *mut PluralRulesInternal> {
    #[inline]
    pub unsafe fn new_63bb(__r: *mut unique_ptr_PluralRulesInternal) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_ac3c>()) as *mut __shared_ptr_pointer_ac3c,
                __shared_ptr_pointer_ac3c::new_PluralRulesInternal_ptr(
                    (*__r).get(),
                    *unique_ptr_PluralRulesInternal::get_deleter(__r),
                    rt::zeroed!(allocator<PluralRulesInternal>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_ac3c>()
        } as *mut __shared_weak_count;
        unique_ptr_PluralRulesInternal::release(__r);
        this
    }
}

impl shared_ptr<StreamingDecoder, *mut StreamingDecoder> {
    #[inline]
    pub unsafe fn new_StreamingDecoder_9f63(__r: *mut unique_ptr_StreamingDecoder) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_5c71>()) as *mut __shared_ptr_pointer_5c71,
                __shared_ptr_pointer_5c71::new_StreamingDecoder_ptr(
                    (*__r).get(),
                    *unique_ptr_StreamingDecoder::get_deleter(__r),
                    rt::zeroed!(allocator<StreamingDecoder>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_5c71>()
        } as *mut __shared_weak_count;
        unique_ptr_StreamingDecoder::release(__r);
        this
    }

    #[inline]
    pub unsafe fn op_assign_StreamingDecoder_a862(this: *mut Self, __r: *mut unique_ptr_StreamingDecoder) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_StreamingDecoder_9f63(__r)).0, this);
        this
    }
}

impl shared_ptr<V8DebuggerScript, *mut V8DebuggerScript> {
    #[inline]
    pub unsafe fn new_V8DebuggerScript_bc38(__r: *mut unique_ptr_V8DebuggerScript) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_7016>()) as *mut __shared_ptr_pointer_7016,
                __shared_ptr_pointer_7016::new_V8DebuggerScript_ptr(
                    (*__r).get(),
                    *unique_ptr_V8DebuggerScript::get_deleter(__r),
                    rt::zeroed!(allocator<V8DebuggerScript>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_7016>()
        } as *mut __shared_weak_count;
        unique_ptr_V8DebuggerScript::release(__r);
        this
    }

    #[inline]
    pub unsafe fn op_assign_V8DebuggerScript_c62d(this: *mut Self, __r: *mut unique_ptr_V8DebuggerScript) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_V8DebuggerScript_bc38(__r)).0, this);
        this
    }
}

impl shared_ptr<V8StackTraceImpl, *mut V8StackTraceImpl> {
    #[inline]
    pub unsafe fn new_V8StackTraceImpl_7a75(__r: *mut unique_ptr_V8StackTraceImpl) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_d3b9>()) as *mut __shared_ptr_pointer_d3b9,
                __shared_ptr_pointer_d3b9::new_V8StackTraceImpl_ptr(
                    (*__r).get(),
                    *unique_ptr_V8StackTraceImpl::get_deleter(__r),
                    rt::zeroed!(allocator<V8StackTraceImpl>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_d3b9>()
        } as *mut __shared_weak_count;
        unique_ptr_V8StackTraceImpl::release(__r);
        this
    }

    #[inline]
    pub unsafe fn op_assign_V8StackTraceImpl_91af(this: *mut Self, __r: *mut unique_ptr_V8StackTraceImpl) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_V8StackTraceImpl_7a75(__r)).0, this);
        this
    }
}

impl shared_ptr<Allocator, *mut Allocator> {
    #[inline]
    pub unsafe fn op_assign_DefaultInSandboxAllocator_0(
        this: *mut Self,
        __r: *mut shared_ptr<DefaultInSandboxAllocator, *mut DefaultInSandboxAllocator>,
    ) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_T_418_2498b::<DefaultInSandboxAllocator>(__r)).0, this);
        this
    }
}

impl shared_ptr<DefaultJobState, *mut DefaultJobState> {
    #[inline]
    pub unsafe fn __create_with_control_block_DefaultJobState_99a1(
        __p: *mut DefaultJobState,
        __cntrl: *mut __shared_ptr_emplace<DefaultJobState, 104>,
    ) -> Self {
        let mut r = Self::__Cr_new_2f63b();
        let _r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        Self::__enable_weak_this(
            &raw mut r,
            if r.__ptr_.is_null() {
                std::ptr::null_mut::<enable_shared_from_this<DefaultJobState>>()
            } else {
                &raw mut (*r.__ptr_).base
            },
            r.__ptr_,
        );
        core::mem::forget(_r);
        r
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_FastApiData_array___shared_ptr_default_delete_FastApiData_array_FastApiData {
    pub _empty: u8,
}

//
// std::allocate_shared and std::make_shared
//

pub unsafe fn __allocate_shared_impl_f686(__alloc: allocator<bool>, __args: bool) -> shared_ptr<bool, *mut bool> {
    rt::local!(guard, __allocation_guard_0739);
    __allocation_guard_0739::__Cr_ctor_T_usize_52_dbd29::<bool>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<bool, 1>::ctor_bool(__allocation_guard_0739::__get(guard), __alloc, __args);
    let control_block = __allocation_guard_0739::__release_ptr(guard);
    shared_ptr::<bool, *mut bool>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<bool, 1>>(
        __shared_ptr_emplace::<bool, 1>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_16f6(
    __alloc: allocator<RelativeDateTimeFormatter>,
    __args: *mut Locale,
    __args_3: *mut NumberFormat,
    __args_4: UDateRelativeDateTimeFormatterStyle,
    __args_5: UDisplayContext,
    __args_6: *mut UErrorCode,
) -> shared_ptr<RelativeDateTimeFormatter, *mut RelativeDateTimeFormatter> {
    rt::local!(guard, __allocation_guard_8fad);
    __allocation_guard_8fad::__Cr_ctor_T_usize_52_dbd29::<RelativeDateTimeFormatter>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<RelativeDateTimeFormatter, 88>::ctor_Locale_ref_f3d6(
        __allocation_guard_8fad::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
        __args_5,
        __args_6,
    );
    let control_block = __allocation_guard_8fad::__release_ptr(guard);
    shared_ptr::<RelativeDateTimeFormatter, *mut RelativeDateTimeFormatter>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<RelativeDateTimeFormatter, 88>>(__shared_ptr_emplace::<RelativeDateTimeFormatter, 88>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_7c1b(
    __alloc: allocator<LocalizedNumberFormatter>,
    __args: *mut LocalizedNumberFormatter,
) -> shared_ptr<LocalizedNumberFormatter, *mut LocalizedNumberFormatter> {
    rt::local!(guard, __allocation_guard_f5f4);
    __allocation_guard_f5f4::__Cr_ctor_T_usize_52_dbd29::<LocalizedNumberFormatter>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<LocalizedNumberFormatter, 312>::ctor_LocalizedNumberFormatter_ref(
        __allocation_guard_f5f4::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_f5f4::__release_ptr(guard);
    shared_ptr::<LocalizedNumberFormatter, *mut LocalizedNumberFormatter>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<LocalizedNumberFormatter, 312>>(__shared_ptr_emplace::<LocalizedNumberFormatter, 312>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_2361(__alloc: allocator<string>) -> shared_ptr<string, *mut string> {
    rt::local!(guard, __allocation_guard_c650);
    __allocation_guard_c650::__Cr_ctor_T_usize_52_dbd29::<string>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<string, 24>::ctor_allocator_string_136(__allocation_guard_c650::__get(guard), __alloc);
    let control_block = __allocation_guard_c650::__release_ptr(guard);
    shared_ptr::<string, *mut string>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<string, 24>>(
        __shared_ptr_emplace::<string, 24>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_3aed(
    __alloc: allocator<vector_JsType>,
    __args: __wrap_iter<*const u8>,
    __args_3: __wrap_iter<*const u8>,
) -> shared_ptr<vector_JsType, *mut vector_JsType> {
    rt::local!(guard, __allocation_guard_264f);
    __allocation_guard_264f::__Cr_ctor_T_usize_52_dbd29::<vector_JsType>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<vector_JsType, 24>::ctor_5222(
        __allocation_guard_264f::__get(guard),
        __alloc,
        __args,
        __args_3,
    );
    let control_block = __allocation_guard_264f::__release_ptr(guard);
    shared_ptr::<vector_JsType, *mut vector_JsType>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<vector_JsType, 24>,
    >(__shared_ptr_emplace::<vector_JsType, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_3d72(
    __alloc: allocator<vector_JsType>,
    __args: *mut vector_JsType,
) -> shared_ptr<vector_JsType, *mut vector_JsType> {
    rt::local!(guard, __allocation_guard_264f);
    __allocation_guard_264f::__Cr_ctor_T_usize_52_dbd29::<vector_JsType>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<vector_JsType, 24>::ctor_vector_u8(__allocation_guard_264f::__get(guard), __alloc, __args);
    let control_block = __allocation_guard_264f::__release_ptr(guard);
    shared_ptr::<vector_JsType, *mut vector_JsType>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<vector_JsType, 24>,
    >(__shared_ptr_emplace::<vector_JsType, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_44a2(
    __alloc: allocator<vector_JsType>,
) -> shared_ptr<vector_JsType, *mut vector_JsType> {
    rt::local!(guard, __allocation_guard_264f);
    __allocation_guard_264f::__Cr_ctor_T_usize_52_dbd29::<vector_JsType>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<vector_JsType, 24>::ctor_allocator_vector_u8(__allocation_guard_264f::__get(guard), __alloc);
    let control_block = __allocation_guard_264f::__release_ptr(guard);
    shared_ptr::<vector_JsType, *mut vector_JsType>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<vector_JsType, 24>,
    >(__shared_ptr_emplace::<vector_JsType, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_ad78(
    __alloc: allocator<__Cr_vector_Chunk_9d677>,
) -> shared_ptr<__Cr_vector_Chunk_9d677, *mut __Cr_vector_Chunk_9d677> {
    rt::local!(guard, __allocation_guard_e1d4);
    __allocation_guard_e1d4::__Cr_ctor_T_usize_52_dbd29::<__Cr_vector_Chunk_9d677>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<__Cr_vector_Chunk_9d677, 24>::__Cr_ctor_allocator_vector_Chunk_136_08d02(
        __allocation_guard_e1d4::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_e1d4::__release_ptr(guard);
    shared_ptr::<__Cr_vector_Chunk_9d677, *mut __Cr_vector_Chunk_9d677>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<__Cr_vector_Chunk_9d677, 24>,
    >(__shared_ptr_emplace::<__Cr_vector_Chunk_9d677, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_da53(
    __alloc: allocator<__Cr_vector_Chunk_a85c2>,
) -> shared_ptr<__Cr_vector_Chunk_a85c2, *mut __Cr_vector_Chunk_a85c2> {
    rt::local!(guard, __allocation_guard_c050);
    __allocation_guard_c050::__Cr_ctor_T_usize_52_dbd29::<__Cr_vector_Chunk_a85c2>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<__Cr_vector_Chunk_a85c2, 24>::__Cr_ctor_allocator_vector_Chunk_136_d5e8d(
        __allocation_guard_c050::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_c050::__release_ptr(guard);
    shared_ptr::<__Cr_vector_Chunk_a85c2, *mut __Cr_vector_Chunk_a85c2>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<__Cr_vector_Chunk_a85c2, 24>,
    >(__shared_ptr_emplace::<__Cr_vector_Chunk_a85c2, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_7a68(
    __alloc: allocator<__Cr_vector_Chunk_72ce0>,
) -> shared_ptr<__Cr_vector_Chunk_72ce0, *mut __Cr_vector_Chunk_72ce0> {
    rt::local!(guard, __allocation_guard_8590);
    __allocation_guard_8590::__Cr_ctor_T_usize_52_dbd29::<__Cr_vector_Chunk_72ce0>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<__Cr_vector_Chunk_72ce0, 24>::__Cr_ctor_allocator_vector_Chunk_136_e04ca(
        __allocation_guard_8590::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_8590::__release_ptr(guard);
    shared_ptr::<__Cr_vector_Chunk_72ce0, *mut __Cr_vector_Chunk_72ce0>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<__Cr_vector_Chunk_72ce0, 24>,
    >(__shared_ptr_emplace::<__Cr_vector_Chunk_72ce0, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_fc29(
    __alloc: allocator<__Cr_vector_Chunk_c13ac>,
) -> shared_ptr<__Cr_vector_Chunk_c13ac, *mut __Cr_vector_Chunk_c13ac> {
    rt::local!(guard, __allocation_guard_acf8);
    __allocation_guard_acf8::__Cr_ctor_T_usize_52_dbd29::<__Cr_vector_Chunk_c13ac>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<__Cr_vector_Chunk_c13ac, 24>::__Cr_ctor_allocator_vector_Chunk_136_e1237(
        __allocation_guard_acf8::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_acf8::__release_ptr(guard);
    shared_ptr::<__Cr_vector_Chunk_c13ac, *mut __Cr_vector_Chunk_c13ac>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<__Cr_vector_Chunk_c13ac, 24>,
    >(__shared_ptr_emplace::<__Cr_vector_Chunk_c13ac, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_89ea(
    __alloc: allocator<Global<Value>>,
    __args: *mut Isolate,
    __args_3: Local<Value>,
) -> shared_ptr_Global_Value {
    rt::local!(guard, __allocation_guard_6195);
    __allocation_guard_6195::__Cr_ctor_T_usize_52_dbd29::<Global<Value>>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace_Global_Value_b758::ctor_Isolate_ptr_ref_Local_Value_ref(
        __allocation_guard_6195::__get(guard),
        __alloc,
        __args,
        __args_3,
    );
    let control_block = __allocation_guard_6195::__release_ptr(guard);
    shared_ptr_Global_Value::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace_Global_Value_b758>(
        __shared_ptr_emplace_Global_Value_b758::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_12d6(
    __alloc: allocator<WasmModuleCompilation_Impl_Resolver>,
) -> shared_ptr<WasmModuleCompilation_Impl_Resolver, *mut WasmModuleCompilation_Impl_Resolver> {
    rt::local!(guard, __allocation_guard_3003);
    __allocation_guard_3003::__Cr_ctor_T_usize_52_dbd29::<WasmModuleCompilation_Impl_Resolver>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<WasmModuleCompilation_Impl_Resolver, 40>::__Cr_ctor_allocator_Resolver_136_d768e(
        __allocation_guard_3003::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_3003::__release_ptr(guard);
    shared_ptr::<WasmModuleCompilation_Impl_Resolver, *mut WasmModuleCompilation_Impl_Resolver>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<WasmModuleCompilation_Impl_Resolver, 40>>(__shared_ptr_emplace::<WasmModuleCompilation_Impl_Resolver, 40>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_fe9e(
    __alloc: allocator<WasmStreaming>,
    __args: *mut unique_ptr_WasmStreamingImpl,
) -> shared_ptr<WasmStreaming, *mut WasmStreaming> {
    rt::local!(guard, __allocation_guard_49b3);
    __allocation_guard_49b3::__Cr_ctor_T_usize_52_dbd29::<WasmStreaming>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<WasmStreaming, 8>::ctor_unique_ptr_WasmStreamingImpl(
        __allocation_guard_49b3::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_49b3::__release_ptr(guard);
    shared_ptr::<WasmStreaming, *mut WasmStreaming>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<WasmStreaming, 8>,
    >(__shared_ptr_emplace::<WasmStreaming, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_4d1f(
    __alloc: allocator_UniqueArray_const_u8,
    __args: *mut UniqueArray<u8, *const u8>,
) -> shared_ptr_UniqueArray_const_u8 {
    rt::local!(guard, __allocation_guard_17de);
    __allocation_guard_17de::__Cr_ctor_T_usize_52_dbd29::<UniqueArray<u8, *const u8>>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace_19cc::ctor_UniqueArray_const_u8(__allocation_guard_17de::__get(guard), __alloc, __args);
    let control_block = __allocation_guard_17de::__release_ptr(guard);
    shared_ptr_UniqueArray_const_u8::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace_19cc>(
        __shared_ptr_emplace_19cc::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_9ec6(
    __alloc: allocator<AsyncCompilationResolver>,
    __args: *mut Isolate,
    __args_3: Local<Context>,
    __args_4: Local<Promise_Resolver>,
) -> shared_ptr<AsyncCompilationResolver, *mut AsyncCompilationResolver> {
    rt::local!(guard, __allocation_guard_7cfb);
    __allocation_guard_7cfb::__Cr_ctor_T_usize_52_dbd29::<AsyncCompilationResolver>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<AsyncCompilationResolver, 40>::ctor_Isolate_ptr_ref_9aee(
        __allocation_guard_7cfb::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
    );
    let control_block = __allocation_guard_7cfb::__release_ptr(guard);
    shared_ptr::<AsyncCompilationResolver, *mut AsyncCompilationResolver>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<AsyncCompilationResolver, 40>>(__shared_ptr_emplace::<AsyncCompilationResolver, 40>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_dd18(
    __alloc: allocator<AsyncInstantiateCompileResultResolver>,
    __args: *mut Isolate,
    __args_3: Local<Context>,
    __args_4: Local<Promise_Resolver>,
    __args_5: Local<Value>,
) -> shared_ptr<AsyncInstantiateCompileResultResolver, *mut AsyncInstantiateCompileResultResolver> {
    rt::local!(guard, __allocation_guard_78e4);
    __allocation_guard_78e4::__Cr_ctor_T_usize_52_dbd29::<AsyncInstantiateCompileResultResolver>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<AsyncInstantiateCompileResultResolver, 48>::ctor_Isolate_ptr_ref_376c(
        __allocation_guard_78e4::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
        __args_5,
    );
    let control_block = __allocation_guard_78e4::__release_ptr(guard);
    shared_ptr::<AsyncInstantiateCompileResultResolver, *mut AsyncInstantiateCompileResultResolver>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<AsyncInstantiateCompileResultResolver, 48>>(__shared_ptr_emplace::<AsyncInstantiateCompileResultResolver, 48>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_ff13(
    __alloc: allocator<CodeCacheForTesting>,
) -> shared_ptr<CodeCacheForTesting, *mut CodeCacheForTesting> {
    rt::local!(guard, __allocation_guard_1d9f);
    __allocation_guard_1d9f::__Cr_ctor_T_usize_52_dbd29::<CodeCacheForTesting>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<CodeCacheForTesting, 48>::ctor_allocator_CodeCacheForTesting(
        __allocation_guard_1d9f::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_1d9f::__release_ptr(guard);
    shared_ptr::<CodeCacheForTesting, *mut CodeCacheForTesting>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<CodeCacheForTesting, 48>,
    >(__shared_ptr_emplace::<CodeCacheForTesting, 48>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_fdb6(
    __alloc: allocator<CppgcPlatformAdapter>,
    __args: *mut Platform,
) -> shared_ptr<CppgcPlatformAdapter, *mut CppgcPlatformAdapter> {
    rt::local!(guard, __allocation_guard_816e);
    __allocation_guard_816e::__Cr_ctor_T_usize_52_dbd29::<CppgcPlatformAdapter>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<CppgcPlatformAdapter, 40>::ctor_Platform_ptr_ref(
        __allocation_guard_816e::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_816e::__release_ptr(guard);
    shared_ptr::<CppgcPlatformAdapter, *mut CppgcPlatformAdapter>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<CppgcPlatformAdapter, 40>,
    >(__shared_ptr_emplace::<CppgcPlatformAdapter, 40>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_56de(
    __alloc: allocator<DefaultInSandboxAllocator>,
    __args: *mut Sandbox,
) -> shared_ptr<DefaultInSandboxAllocator, *mut DefaultInSandboxAllocator> {
    rt::local!(guard, __allocation_guard_4097);
    __allocation_guard_4097::__Cr_ctor_T_usize_52_dbd29::<DefaultInSandboxAllocator>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<DefaultInSandboxAllocator, 40>::ctor_Sandbox_ptr(
        __allocation_guard_4097::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_4097::__release_ptr(guard);
    shared_ptr::<DefaultInSandboxAllocator, *mut DefaultInSandboxAllocator>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<DefaultInSandboxAllocator, 40>>(__shared_ptr_emplace::<DefaultInSandboxAllocator, 40>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_0229(
    __alloc: allocator<Counters>,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> shared_ptr<Counters, *mut Counters> {
    rt::local!(guard, __allocation_guard_252f);
    __allocation_guard_252f::__Cr_ctor_T_usize_52_dbd29::<Counters>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<Counters, 8944>::ctor_Isolate_ptr(__allocation_guard_252f::__get(guard), __alloc, __args);
    let control_block = __allocation_guard_252f::__release_ptr(guard);
    shared_ptr::<Counters, *mut Counters>::__Cr___create_with_control_block_T_T_590_df481::<8944>(
        __shared_ptr_emplace::<Counters, 8944>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_bf43(
    __alloc: allocator<FutexManagedObjectWaitList>,
) -> shared_ptr<FutexManagedObjectWaitList, *mut FutexManagedObjectWaitList> {
    rt::local!(guard, __allocation_guard_0839);
    __allocation_guard_0839::__Cr_ctor_T_usize_52_dbd29::<FutexManagedObjectWaitList>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<FutexManagedObjectWaitList, 16>::ctor_allocator_FutexManagedObjectWaitList(
        __allocation_guard_0839::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_0839::__release_ptr(guard);
    shared_ptr::<FutexManagedObjectWaitList, *mut FutexManagedObjectWaitList>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<FutexManagedObjectWaitList, 16>>(__shared_ptr_emplace::<FutexManagedObjectWaitList, 16>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_6d89(
    __alloc: allocator<IcuBreakIteratorWithText>,
    __args: *mut unique_ptr_BreakIterator,
) -> shared_ptr<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText> {
    rt::local!(guard, __allocation_guard_6dd2);
    __allocation_guard_6dd2::__Cr_ctor_T_usize_52_dbd29::<IcuBreakIteratorWithText>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<IcuBreakIteratorWithText, 16>::ctor_unique_ptr_BreakIterator(
        __allocation_guard_6dd2::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_6dd2::__release_ptr(guard);
    shared_ptr::<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<IcuBreakIteratorWithText, 16>>(__shared_ptr_emplace::<IcuBreakIteratorWithText, 16>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_33d2(
    __alloc: allocator<IcuBreakIteratorWithText>,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: *mut unique_ptr_BreakIterator,
    __args_4: *mut DirectHandle<String_>,
) -> shared_ptr<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText> {
    rt::local!(guard, __allocation_guard_6dd2);
    __allocation_guard_6dd2::__Cr_ctor_T_usize_52_dbd29::<IcuBreakIteratorWithText>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<IcuBreakIteratorWithText, 16>::ctor_Isolate_ptr_ref_1e1b(
        __allocation_guard_6dd2::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
    );
    let control_block = __allocation_guard_6dd2::__release_ptr(guard);
    shared_ptr::<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<IcuBreakIteratorWithText, 16>>(__shared_ptr_emplace::<IcuBreakIteratorWithText, 16>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_9289(
    __alloc: allocator<OperationsBarrier>,
) -> shared_ptr<OperationsBarrier, *mut OperationsBarrier> {
    rt::local!(guard, __allocation_guard_ee67);
    __allocation_guard_ee67::__Cr_ctor_T_usize_52_dbd29::<OperationsBarrier>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<OperationsBarrier, 32>::ctor_allocator_OperationsBarrier(
        __allocation_guard_ee67::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_ee67::__release_ptr(guard);
    shared_ptr::<OperationsBarrier, *mut OperationsBarrier>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<OperationsBarrier, 32>,
    >(__shared_ptr_emplace::<OperationsBarrier, 32>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_ef42(
    __alloc: allocator<WasmDispatchTableData>,
) -> shared_ptr<WasmDispatchTableData, *mut WasmDispatchTableData> {
    rt::local!(guard, __allocation_guard_15d9);
    __allocation_guard_15d9::__Cr_ctor_T_usize_52_dbd29::<WasmDispatchTableData>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<WasmDispatchTableData, 40>::ctor_allocator_WasmDispatchTableData(
        __allocation_guard_15d9::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_15d9::__release_ptr(guard);
    shared_ptr::<WasmDispatchTableData, *mut WasmDispatchTableData>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<WasmDispatchTableData, 40>,
    >(__shared_ptr_emplace::<WasmDispatchTableData, 40>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_7974(
    __alloc: allocator<OsrHelper>,
    __args: *mut OptimizedCompilationInfo,
) -> shared_ptr<OsrHelper, *mut OsrHelper> {
    rt::local!(guard, __Cr___allocation_guard_3a6e_c3a6e);
    __Cr___allocation_guard_3a6e_c3a6e::__Cr_ctor_T_usize_52_dbd29::<OsrHelper>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<OsrHelper, 16>::ctor_OptimizedCompilationInfo_ptr(
        __Cr___allocation_guard_3a6e_c3a6e::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __Cr___allocation_guard_3a6e_c3a6e::__release_ptr(guard);
    shared_ptr::<OsrHelper, *mut OsrHelper>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<OsrHelper, 16>,
    >(__shared_ptr_emplace::<OsrHelper, 16>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_375b(__alloc: allocator<Recorder>) -> shared_ptr<Recorder, *mut Recorder> {
    rt::local!(guard, __allocation_guard_d683);
    __allocation_guard_d683::__Cr_ctor_T_usize_52_dbd29::<Recorder>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<Recorder, 104>::ctor_allocator_Recorder(__allocation_guard_d683::__get(guard), __alloc);
    let control_block = __allocation_guard_d683::__release_ptr(guard);
    shared_ptr::<Recorder, *mut Recorder>::__Cr___create_with_control_block_T_T_590_df481::<104>(
        __shared_ptr_emplace::<Recorder, 104>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_83ee(
    __alloc: allocator<NativeModuleWireBytesStorage>,
    __args: *mut shared_ptr_UniqueArray_const_u8,
) -> shared_ptr<NativeModuleWireBytesStorage, *mut NativeModuleWireBytesStorage> {
    rt::local!(guard, __allocation_guard_7916);
    __allocation_guard_7916::__Cr_ctor_T_usize_52_dbd29::<NativeModuleWireBytesStorage>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<NativeModuleWireBytesStorage, 24>::ctor_shared_ptr_UniqueArray_const_u8(
        __allocation_guard_7916::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_7916::__release_ptr(guard);
    shared_ptr::<NativeModuleWireBytesStorage, *mut NativeModuleWireBytesStorage>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<NativeModuleWireBytesStorage, 24>>(__shared_ptr_emplace::<NativeModuleWireBytesStorage, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_85b9(
    __alloc: allocator<StreamingDecoder_SectionBuffer>,
    __args: u32,
    __args_3: u8,
    __args_4: usize,
    __args_5: base_Vector_d161b<u8>,
) -> shared_ptr<StreamingDecoder_SectionBuffer, *mut StreamingDecoder_SectionBuffer> {
    rt::local!(guard, __allocation_guard_3dfa);
    __allocation_guard_3dfa::__Cr_ctor_T_usize_52_dbd29::<StreamingDecoder_SectionBuffer>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<StreamingDecoder_SectionBuffer, 40>::ctor_u32_ref_u8_ref_c6db(
        __allocation_guard_3dfa::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
        __args_5,
    );
    let control_block = __allocation_guard_3dfa::__release_ptr(guard);
    shared_ptr::<StreamingDecoder_SectionBuffer, *mut StreamingDecoder_SectionBuffer>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<StreamingDecoder_SectionBuffer, 40>>(__shared_ptr_emplace::<StreamingDecoder_SectionBuffer, 40>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_34fd(__alloc: allocator<WasmModule>) -> shared_ptr<WasmModule, *mut WasmModule> {
    rt::local!(guard, __allocation_guard_b26c);
    __allocation_guard_b26c::__Cr_ctor_T_usize_52_dbd29::<WasmModule>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<WasmModule, 824>::ctor_allocator_WasmModule(__allocation_guard_b26c::__get(guard), __alloc);
    let control_block = __allocation_guard_b26c::__release_ptr(guard);
    shared_ptr::<WasmModule, *mut WasmModule>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<WasmModule, 824>,
    >(__shared_ptr_emplace::<WasmModule, 824>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_19f2(
    __alloc: allocator<WasmModuleCoverageData>,
    __args: u32,
) -> shared_ptr<WasmModuleCoverageData, *mut WasmModuleCoverageData> {
    rt::local!(guard, __allocation_guard_3db0);
    __allocation_guard_3db0::__Cr_ctor_T_usize_52_dbd29::<WasmModuleCoverageData>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<WasmModuleCoverageData, 24>::ctor_u32_ref(
        __allocation_guard_3db0::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_3db0::__release_ptr(guard);
    shared_ptr::<WasmModuleCoverageData, *mut WasmModuleCoverageData>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<WasmModuleCoverageData, 24>,
    >(__shared_ptr_emplace::<WasmModuleCoverageData, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_ed1d(
    __alloc: allocator<DefaultForegroundTaskRunner>,
    __args: IdleTaskSupport,
    __args_3: Option<unsafe fn() -> f64>,
) -> shared_ptr<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner> {
    rt::local!(guard, __allocation_guard_c080);
    __allocation_guard_c080::__Cr_ctor_T_usize_52_dbd29::<DefaultForegroundTaskRunner>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<DefaultForegroundTaskRunner, 184>::ctor_IdleTaskSupport_ref_fn(
        __allocation_guard_c080::__get(guard),
        __alloc,
        __args,
        __args_3,
    );
    let control_block = __allocation_guard_c080::__release_ptr(guard);
    shared_ptr::<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<DefaultForegroundTaskRunner, 184>>(__shared_ptr_emplace::<DefaultForegroundTaskRunner, 184>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_97ce(
    __alloc: allocator<DefaultJobState>,
    __args: *mut Platform,
    __args_3: *mut __Cr_unique_ptr_JobTask_1a2db,
    __args_4: *mut TaskPriority,
    __args_5: *mut usize,
) -> shared_ptr<DefaultJobState, *mut DefaultJobState> {
    rt::local!(guard, __allocation_guard_fa51);
    __allocation_guard_fa51::__Cr_ctor_T_usize_52_dbd29::<DefaultJobState>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<DefaultJobState, 104>::ctor_Platform_ptr_ref_67ec(
        __allocation_guard_fa51::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
        __args_5,
    );
    let control_block = __allocation_guard_fa51::__release_ptr(guard);
    shared_ptr::<DefaultJobState, *mut DefaultJobState>::__create_with_control_block_DefaultJobState_99a1(
        __shared_ptr_emplace::<DefaultJobState, 104>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_95cd(
    __alloc: allocator<DefaultWorkerThreadsTaskRunner>,
    __args: i32,
    __args_3: Option<unsafe fn() -> f64>,
    __args_4: Thread_Priority,
) -> shared_ptr<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner> {
    rt::local!(guard, __allocation_guard_a1fe);
    __allocation_guard_a1fe::__Cr_ctor_T_usize_52_dbd29::<DefaultWorkerThreadsTaskRunner>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<DefaultWorkerThreadsTaskRunner, 216>::ctor_i32_ref_fn_Priority(
        __allocation_guard_a1fe::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
    );
    let control_block = __allocation_guard_a1fe::__release_ptr(guard);
    shared_ptr::<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<DefaultWorkerThreadsTaskRunner, 216>>(__shared_ptr_emplace::<DefaultWorkerThreadsTaskRunner, 216>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_23ae(
    __alloc: allocator<InjectedScript>,
    __args: *mut InspectedContext,
    __args_3: i32,
) -> shared_ptr<InjectedScript, *mut InjectedScript> {
    rt::local!(guard, __allocation_guard_27dc);
    __allocation_guard_27dc::__Cr_ctor_T_usize_52_dbd29::<InjectedScript>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<InjectedScript, 208>::ctor_InspectedContext_ptr_i32_ref(
        __allocation_guard_27dc::__get(guard),
        __alloc,
        __args,
        __args_3,
    );
    let control_block = __allocation_guard_27dc::__release_ptr(guard);
    shared_ptr::<InjectedScript, *mut InjectedScript>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<InjectedScript, 208>,
    >(__shared_ptr_emplace::<InjectedScript, 208>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_ba71(
    __alloc: allocator<StackFrame>,
    __args: *mut String16,
    __args_3: i32,
    __args_4: *mut String16,
    __args_5: i32,
    __args_6: i32,
    __args_7: bool,
    __args_8: bool,
) -> shared_ptr<StackFrame, *mut StackFrame> {
    rt::local!(guard, __allocation_guard_d2be);
    __allocation_guard_d2be::__Cr_ctor_T_usize_52_dbd29::<StackFrame>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<StackFrame, 88>::ctor_String16_i32_ref_016d(
        __allocation_guard_d2be::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
        __args_5,
        __args_6,
        __args_7,
        __args_8,
    );
    let control_block = __allocation_guard_d2be::__release_ptr(guard);
    shared_ptr::<StackFrame, *mut StackFrame>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<StackFrame, 88>,
    >(__shared_ptr_emplace::<StackFrame, 88>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_edfa(
    __alloc: allocator<V8DebuggerBarrier>,
    __args: *mut V8InspectorClient,
    __args_3: i32,
) -> shared_ptr<V8DebuggerBarrier, *mut V8DebuggerBarrier> {
    rt::local!(guard, __allocation_guard_9210);
    __allocation_guard_9210::__Cr_ctor_T_usize_52_dbd29::<V8DebuggerBarrier>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<V8DebuggerBarrier, 16>::ctor_0afa(
        __allocation_guard_9210::__get(guard),
        __alloc,
        __args,
        __args_3,
    );
    let control_block = __allocation_guard_9210::__release_ptr(guard);
    shared_ptr::<V8DebuggerBarrier, *mut V8DebuggerBarrier>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<V8DebuggerBarrier, 16>,
    >(__shared_ptr_emplace::<V8DebuggerBarrier, 16>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_810b(
    __alloc: allocator<V8HeapProfilerAgentImpl_AsyncCallbacks>,
) -> shared_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks, *mut V8HeapProfilerAgentImpl_AsyncCallbacks> {
    rt::local!(guard, __allocation_guard_6806);
    __allocation_guard_6806::__Cr_ctor_T_usize_52_dbd29::<V8HeapProfilerAgentImpl_AsyncCallbacks>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>::ctor_allocator_AsyncCallbacks(
        __allocation_guard_6806::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_6806::__release_ptr(guard);
    shared_ptr::<V8HeapProfilerAgentImpl_AsyncCallbacks, *mut V8HeapProfilerAgentImpl_AsyncCallbacks>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>>(__shared_ptr_emplace::<V8HeapProfilerAgentImpl_AsyncCallbacks, 64>::__get_elem(control_block), control_block)
}

pub unsafe fn allocate_shared_bool_allocator_bool_bool_0(
    __a: allocator<bool>,
    __args: bool,
) -> shared_ptr<bool, *mut bool> {
    __allocate_shared_impl_f686(__a, __args)
}

pub unsafe fn allocate_shared_0169(
    __a: allocator<RelativeDateTimeFormatter>,
    __args: *mut Locale,
    __args_3: *mut NumberFormat,
    __args_4: UDateRelativeDateTimeFormatterStyle,
    __args_5: UDisplayContext,
    __args_6: *mut UErrorCode,
) -> shared_ptr<RelativeDateTimeFormatter, *mut RelativeDateTimeFormatter> {
    __allocate_shared_impl_16f6(__a, __args, __args_3, __args_4, __args_5, __args_6)
}

pub unsafe fn allocate_shared_f8d6(
    __a: allocator<LocalizedNumberFormatter>,
    __args: *mut LocalizedNumberFormatter,
) -> shared_ptr<LocalizedNumberFormatter, *mut LocalizedNumberFormatter> {
    __allocate_shared_impl_7c1b(__a, __args)
}

pub unsafe fn allocate_shared_string_allocator_string_0(__a: allocator<string>) -> shared_ptr<string, *mut string> {
    __allocate_shared_impl_2361(__a)
}

pub unsafe fn allocate_shared_vector_u8_allocator_vector_u8_0(
    __a: allocator<vector_JsType>,
) -> shared_ptr<vector_JsType, *mut vector_JsType> {
    __allocate_shared_impl_44a2(__a)
}

pub unsafe fn allocate_shared_vector_u8_c94c(
    __a: allocator<vector_JsType>,
    __args: __wrap_iter<*const u8>,
    __args_3: __wrap_iter<*const u8>,
) -> shared_ptr<vector_JsType, *mut vector_JsType> {
    __allocate_shared_impl_3aed(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_vector_u8_8b2e(
    __a: allocator<vector_JsType>,
    __args: *mut vector_JsType,
) -> shared_ptr<vector_JsType, *mut vector_JsType> {
    __allocate_shared_impl_3d72(__a, __args)
}

pub unsafe fn allocate_shared_vector_Chunk_fd8c(
    __a: allocator<__Cr_vector_Chunk_9d677>,
) -> shared_ptr<__Cr_vector_Chunk_9d677, *mut __Cr_vector_Chunk_9d677> {
    __allocate_shared_impl_ad78(__a)
}

pub unsafe fn allocate_shared_vector_Chunk_44f5(
    __a: allocator<__Cr_vector_Chunk_a85c2>,
) -> shared_ptr<__Cr_vector_Chunk_a85c2, *mut __Cr_vector_Chunk_a85c2> {
    __allocate_shared_impl_da53(__a)
}

pub unsafe fn allocate_shared_vector_Chunk_4e10(
    __a: allocator<__Cr_vector_Chunk_72ce0>,
) -> shared_ptr<__Cr_vector_Chunk_72ce0, *mut __Cr_vector_Chunk_72ce0> {
    __allocate_shared_impl_7a68(__a)
}

pub unsafe fn allocate_shared_vector_Chunk_3f6a(
    __a: allocator<__Cr_vector_Chunk_c13ac>,
) -> shared_ptr<__Cr_vector_Chunk_c13ac, *mut __Cr_vector_Chunk_c13ac> {
    __allocate_shared_impl_fc29(__a)
}

pub unsafe fn allocate_shared_Global_Value_1d55(
    __a: allocator<Global<Value>>,
    __args: *mut Isolate,
    __args_3: Local<Value>,
) -> shared_ptr_Global_Value {
    __allocate_shared_impl_89ea(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_Resolver_allocator_Resolver_0(
    __a: allocator<WasmModuleCompilation_Impl_Resolver>,
) -> shared_ptr<WasmModuleCompilation_Impl_Resolver, *mut WasmModuleCompilation_Impl_Resolver> {
    __allocate_shared_impl_12d6(__a)
}

pub unsafe fn allocate_shared_WasmStreaming_ad4d(
    __a: allocator<WasmStreaming>,
    __args: *mut unique_ptr_WasmStreamingImpl,
) -> shared_ptr<WasmStreaming, *mut WasmStreaming> {
    __allocate_shared_impl_fe9e(__a, __args)
}

pub unsafe fn allocate_shared_d50a(
    __a: allocator_UniqueArray_const_u8,
    __args: *mut UniqueArray<u8, *const u8>,
) -> shared_ptr_UniqueArray_const_u8 {
    __allocate_shared_impl_4d1f(__a, __args)
}

pub unsafe fn allocate_shared_a1d8(
    __a: allocator<AsyncCompilationResolver>,
    __args: *mut Isolate,
    __args_3: Local<Context>,
    __args_4: Local<Promise_Resolver>,
) -> shared_ptr<AsyncCompilationResolver, *mut AsyncCompilationResolver> {
    __allocate_shared_impl_9ec6(__a, __args, __args_3, __args_4)
}

pub unsafe fn allocate_shared_db89(
    __a: allocator<AsyncInstantiateCompileResultResolver>,
    __args: *mut Isolate,
    __args_3: Local<Context>,
    __args_4: Local<Promise_Resolver>,
    __args_5: Local<Value>,
) -> shared_ptr<AsyncInstantiateCompileResultResolver, *mut AsyncInstantiateCompileResultResolver> {
    __allocate_shared_impl_dd18(__a, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_98bb(
    __a: allocator<CodeCacheForTesting>,
) -> shared_ptr<CodeCacheForTesting, *mut CodeCacheForTesting> {
    __allocate_shared_impl_ff13(__a)
}

pub unsafe fn allocate_shared_d8a5(
    __a: allocator<CppgcPlatformAdapter>,
    __args: *mut Platform,
) -> shared_ptr<CppgcPlatformAdapter, *mut CppgcPlatformAdapter> {
    __allocate_shared_impl_fdb6(__a, __args)
}

pub unsafe fn allocate_shared_8e3e(
    __a: allocator<DefaultInSandboxAllocator>,
    __args: *mut Sandbox,
) -> shared_ptr<DefaultInSandboxAllocator, *mut DefaultInSandboxAllocator> {
    __allocate_shared_impl_56de(__a, __args)
}

pub unsafe fn allocate_shared_Counters_692f(
    __a: allocator<Counters>,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> shared_ptr<Counters, *mut Counters> {
    __allocate_shared_impl_0229(__a, __args)
}

pub unsafe fn allocate_shared_d20a(
    __a: allocator<FutexManagedObjectWaitList>,
) -> shared_ptr<FutexManagedObjectWaitList, *mut FutexManagedObjectWaitList> {
    __allocate_shared_impl_bf43(__a)
}

pub unsafe fn allocate_shared_c686(
    __a: allocator<IcuBreakIteratorWithText>,
    __args: *mut unique_ptr_BreakIterator,
) -> shared_ptr<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText> {
    __allocate_shared_impl_6d89(__a, __args)
}

pub unsafe fn allocate_shared_29ad(
    __a: allocator<IcuBreakIteratorWithText>,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: *mut unique_ptr_BreakIterator,
    __args_4: *mut DirectHandle<String_>,
) -> shared_ptr<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText> {
    __allocate_shared_impl_33d2(__a, __args, __args_3, __args_4)
}

pub unsafe fn allocate_shared_eda5(
    __a: allocator<OperationsBarrier>,
) -> shared_ptr<OperationsBarrier, *mut OperationsBarrier> {
    __allocate_shared_impl_9289(__a)
}

pub unsafe fn allocate_shared_1211(
    __a: allocator<WasmDispatchTableData>,
) -> shared_ptr<WasmDispatchTableData, *mut WasmDispatchTableData> {
    __allocate_shared_impl_ef42(__a)
}

pub unsafe fn allocate_shared_OsrHelper_f8f4(
    __a: allocator<OsrHelper>,
    __args: *mut OptimizedCompilationInfo,
) -> shared_ptr<OsrHelper, *mut OsrHelper> {
    __allocate_shared_impl_7974(__a, __args)
}

pub unsafe fn allocate_shared_Recorder_allocator_Recorder_0(
    __a: allocator<Recorder>,
) -> shared_ptr<Recorder, *mut Recorder> {
    __allocate_shared_impl_375b(__a)
}

pub unsafe fn allocate_shared_4502(
    __a: allocator<NativeModuleWireBytesStorage>,
    __args: *mut shared_ptr_UniqueArray_const_u8,
) -> shared_ptr<NativeModuleWireBytesStorage, *mut NativeModuleWireBytesStorage> {
    __allocate_shared_impl_83ee(__a, __args)
}

pub unsafe fn allocate_shared_SectionBuffer_218c(
    __a: allocator<StreamingDecoder_SectionBuffer>,
    __args: u32,
    __args_3: u8,
    __args_4: usize,
    __args_5: base_Vector_d161b<u8>,
) -> shared_ptr<StreamingDecoder_SectionBuffer, *mut StreamingDecoder_SectionBuffer> {
    __allocate_shared_impl_85b9(__a, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_WasmModule_f3ab(__a: allocator<WasmModule>) -> shared_ptr<WasmModule, *mut WasmModule> {
    __allocate_shared_impl_34fd(__a)
}

pub unsafe fn allocate_shared_35d7(
    __a: allocator<WasmModuleCoverageData>,
    __args: u32,
) -> shared_ptr<WasmModuleCoverageData, *mut WasmModuleCoverageData> {
    __allocate_shared_impl_19f2(__a, __args)
}

pub unsafe fn allocate_shared_3374(
    __a: allocator<DefaultForegroundTaskRunner>,
    __args: IdleTaskSupport,
    __args_3: Option<unsafe fn() -> f64>,
) -> shared_ptr<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner> {
    __allocate_shared_impl_ed1d(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_DefaultJobState_233b(
    __a: allocator<DefaultJobState>,
    __args: *mut Platform,
    __args_3: *mut __Cr_unique_ptr_JobTask_1a2db,
    __args_4: *mut TaskPriority,
    __args_5: *mut usize,
) -> shared_ptr<DefaultJobState, *mut DefaultJobState> {
    __allocate_shared_impl_97ce(__a, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_1b77(
    __a: allocator<DefaultWorkerThreadsTaskRunner>,
    __args: i32,
    __args_3: Option<unsafe fn() -> f64>,
    __args_4: Thread_Priority,
) -> shared_ptr<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner> {
    __allocate_shared_impl_95cd(__a, __args, __args_3, __args_4)
}

pub unsafe fn allocate_shared_InjectedScript_95ba(
    __a: allocator<InjectedScript>,
    __args: *mut InspectedContext,
    __args_3: i32,
) -> shared_ptr<InjectedScript, *mut InjectedScript> {
    __allocate_shared_impl_23ae(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_StackFrame_faaa(
    __a: allocator<StackFrame>,
    __args: *mut String16,
    __args_3: i32,
    __args_4: *mut String16,
    __args_5: i32,
    __args_6: i32,
    __args_7: bool,
    __args_8: bool,
) -> shared_ptr<StackFrame, *mut StackFrame> {
    __allocate_shared_impl_ba71(__a, __args, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

pub unsafe fn allocate_shared_7fa4(
    __a: allocator<V8DebuggerBarrier>,
    __args: *mut V8InspectorClient,
    __args_3: i32,
) -> shared_ptr<V8DebuggerBarrier, *mut V8DebuggerBarrier> {
    __allocate_shared_impl_edfa(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_AsyncCallbacks_3967(
    __a: allocator<V8HeapProfilerAgentImpl_AsyncCallbacks>,
) -> shared_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks, *mut V8HeapProfilerAgentImpl_AsyncCallbacks> {
    __allocate_shared_impl_810b(__a)
}

pub unsafe fn make_shared_bool_bool_0(__args: bool) -> shared_ptr<bool, *mut bool> {
    allocate_shared_bool_allocator_bool_bool_0(rt::zeroed!(allocator<bool>), __args)
}

pub unsafe fn make_shared_5f73(
    __args: *mut Locale,
    __args_2: *mut NumberFormat,
    __args_3: UDateRelativeDateTimeFormatterStyle,
    __args_4: UDisplayContext,
    __args_5: *mut UErrorCode,
) -> shared_ptr<RelativeDateTimeFormatter, *mut RelativeDateTimeFormatter> {
    allocate_shared_0169(
        rt::zeroed!(allocator<RelativeDateTimeFormatter>),
        __args,
        __args_2,
        __args_3,
        __args_4,
        __args_5,
    )
}

pub unsafe fn make_shared_4656(
    __args: *mut LocalizedNumberFormatter,
) -> shared_ptr<LocalizedNumberFormatter, *mut LocalizedNumberFormatter> {
    allocate_shared_f8d6(rt::zeroed!(allocator<LocalizedNumberFormatter>), __args)
}

pub unsafe fn make_shared_string_0() -> shared_ptr<string, *mut string> {
    allocate_shared_string_allocator_string_0(rt::zeroed!(allocator<string>))
}

pub unsafe fn make_shared_vector_u8_0() -> shared_ptr<vector_JsType, *mut vector_JsType> {
    allocate_shared_vector_u8_allocator_vector_u8_0(rt::zeroed!(allocator<vector_JsType>))
}

pub unsafe fn make_shared_vector_u8_447d(
    __args: __wrap_iter<*const u8>,
    __args_2: __wrap_iter<*const u8>,
) -> shared_ptr<vector_JsType, *mut vector_JsType> {
    allocate_shared_vector_u8_c94c(rt::zeroed!(allocator<vector_JsType>), __args, __args_2)
}

pub unsafe fn make_shared_vector_u8_vector_u8_0(
    __args: *mut vector_JsType,
) -> shared_ptr<vector_JsType, *mut vector_JsType> {
    allocate_shared_vector_u8_8b2e(rt::zeroed!(allocator<vector_JsType>), __args)
}

pub unsafe fn __Cr_make_shared_vector_Chunk_0_684_ee18f()
-> shared_ptr<__Cr_vector_Chunk_9d677, *mut __Cr_vector_Chunk_9d677> {
    allocate_shared_vector_Chunk_fd8c(rt::zeroed!(allocator<__Cr_vector_Chunk_9d677>))
}

pub unsafe fn __Cr_make_shared_vector_Chunk_0_684_a175d()
-> shared_ptr<__Cr_vector_Chunk_a85c2, *mut __Cr_vector_Chunk_a85c2> {
    allocate_shared_vector_Chunk_44f5(rt::zeroed!(allocator<__Cr_vector_Chunk_a85c2>))
}

pub unsafe fn __Cr_make_shared_vector_Chunk_0_684_3a78b()
-> shared_ptr<__Cr_vector_Chunk_72ce0, *mut __Cr_vector_Chunk_72ce0> {
    allocate_shared_vector_Chunk_4e10(rt::zeroed!(allocator<__Cr_vector_Chunk_72ce0>))
}

pub unsafe fn __Cr_make_shared_vector_Chunk_0_684_f355f()
-> shared_ptr<__Cr_vector_Chunk_c13ac, *mut __Cr_vector_Chunk_c13ac> {
    allocate_shared_vector_Chunk_3f6a(rt::zeroed!(allocator<__Cr_vector_Chunk_c13ac>))
}

pub unsafe fn make_shared_Global_Value_5f29(__args: *mut Isolate, __args_2: Local<Value>) -> shared_ptr_Global_Value {
    allocate_shared_Global_Value_1d55(rt::zeroed!(allocator<Global<Value>>), __args, __args_2)
}

pub unsafe fn make_shared_Resolver_0()
-> shared_ptr<WasmModuleCompilation_Impl_Resolver, *mut WasmModuleCompilation_Impl_Resolver> {
    allocate_shared_Resolver_allocator_Resolver_0(rt::zeroed!(allocator<WasmModuleCompilation_Impl_Resolver>))
}

pub unsafe fn make_shared_WasmStreaming_fe6d(
    __args: *mut unique_ptr_WasmStreamingImpl,
) -> shared_ptr<WasmStreaming, *mut WasmStreaming> {
    allocate_shared_WasmStreaming_ad4d(rt::zeroed!(allocator<WasmStreaming>), __args)
}

pub unsafe fn make_shared_9e0b(__args: *mut UniqueArray<u8, *const u8>) -> shared_ptr_UniqueArray_const_u8 {
    allocate_shared_d50a(rt::zeroed!(allocator_UniqueArray_const_u8), __args)
}

pub unsafe fn make_shared_c6fe(
    __args: *mut Isolate,
    __args_2: Local<Context>,
    __args_3: Local<Promise_Resolver>,
) -> shared_ptr<AsyncCompilationResolver, *mut AsyncCompilationResolver> {
    allocate_shared_a1d8(rt::zeroed!(allocator<AsyncCompilationResolver>), __args, __args_2, __args_3)
}

pub unsafe fn make_shared_7b50(
    __args: *mut Isolate,
    __args_2: Local<Context>,
    __args_3: Local<Promise_Resolver>,
    __args_4: Local<Value>,
) -> shared_ptr<AsyncInstantiateCompileResultResolver, *mut AsyncInstantiateCompileResultResolver> {
    allocate_shared_db89(
        rt::zeroed!(allocator<AsyncInstantiateCompileResultResolver>),
        __args,
        __args_2,
        __args_3,
        __args_4,
    )
}

pub unsafe fn make_shared_CodeCacheForTesting_0() -> shared_ptr<CodeCacheForTesting, *mut CodeCacheForTesting> {
    allocate_shared_98bb(rt::zeroed!(allocator<CodeCacheForTesting>))
}

pub unsafe fn make_shared_804c(__args: *mut Platform) -> shared_ptr<CppgcPlatformAdapter, *mut CppgcPlatformAdapter> {
    allocate_shared_d8a5(rt::zeroed!(allocator<CppgcPlatformAdapter>), __args)
}

pub unsafe fn make_shared_2b21(
    __args: *mut Sandbox,
) -> shared_ptr<DefaultInSandboxAllocator, *mut DefaultInSandboxAllocator> {
    allocate_shared_8e3e(rt::zeroed!(allocator<DefaultInSandboxAllocator>), __args)
}

pub unsafe fn make_shared_Counters_Isolate_ptr_0(
    __args: *mut crate::src::execution::isolate::Isolate,
) -> shared_ptr<Counters, *mut Counters> {
    allocate_shared_Counters_692f(rt::zeroed!(allocator<Counters>), __args)
}

pub unsafe fn make_shared_FutexManagedObjectWaitList_0()
-> shared_ptr<FutexManagedObjectWaitList, *mut FutexManagedObjectWaitList> {
    allocate_shared_d20a(rt::zeroed!(allocator<FutexManagedObjectWaitList>))
}

pub unsafe fn make_shared_74c5(
    __args: *mut unique_ptr_BreakIterator,
) -> shared_ptr<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText> {
    allocate_shared_c686(rt::zeroed!(allocator<IcuBreakIteratorWithText>), __args)
}

pub unsafe fn make_shared_adca(
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_2: *mut unique_ptr_BreakIterator,
    __args_3: *mut DirectHandle<String_>,
) -> shared_ptr<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText> {
    allocate_shared_29ad(rt::zeroed!(allocator<IcuBreakIteratorWithText>), __args, __args_2, __args_3)
}

pub unsafe fn make_shared_OperationsBarrier_0() -> shared_ptr<OperationsBarrier, *mut OperationsBarrier> {
    allocate_shared_eda5(rt::zeroed!(allocator<OperationsBarrier>))
}

pub unsafe fn make_shared_WasmDispatchTableData_0() -> shared_ptr<WasmDispatchTableData, *mut WasmDispatchTableData> {
    allocate_shared_1211(rt::zeroed!(allocator<WasmDispatchTableData>))
}

pub unsafe fn make_shared_OsrHelper_d9a6(
    __args: *mut OptimizedCompilationInfo,
) -> shared_ptr<OsrHelper, *mut OsrHelper> {
    allocate_shared_OsrHelper_f8f4(rt::zeroed!(allocator<OsrHelper>), __args)
}

pub unsafe fn make_shared_Recorder_0() -> shared_ptr<Recorder, *mut Recorder> {
    allocate_shared_Recorder_allocator_Recorder_0(rt::zeroed!(allocator<Recorder>))
}

pub unsafe fn make_shared_61bc(
    __args: *mut shared_ptr_UniqueArray_const_u8,
) -> shared_ptr<NativeModuleWireBytesStorage, *mut NativeModuleWireBytesStorage> {
    allocate_shared_4502(rt::zeroed!(allocator<NativeModuleWireBytesStorage>), __args)
}

pub unsafe fn make_shared_SectionBuffer_2de4(
    __args: u32,
    __args_2: u8,
    __args_3: usize,
    __args_4: base_Vector_d161b<u8>,
) -> shared_ptr<StreamingDecoder_SectionBuffer, *mut StreamingDecoder_SectionBuffer> {
    allocate_shared_SectionBuffer_218c(
        rt::zeroed!(allocator<StreamingDecoder_SectionBuffer>),
        __args,
        __args_2,
        __args_3,
        __args_4,
    )
}

pub unsafe fn make_shared_WasmModule_0() -> shared_ptr<WasmModule, *mut WasmModule> {
    allocate_shared_WasmModule_f3ab(rt::zeroed!(allocator<WasmModule>))
}

pub unsafe fn make_shared_WasmModuleCoverageData_u32_ref_0(
    __args: u32,
) -> shared_ptr<WasmModuleCoverageData, *mut WasmModuleCoverageData> {
    allocate_shared_35d7(rt::zeroed!(allocator<WasmModuleCoverageData>), __args)
}

pub unsafe fn make_shared_5b27(
    __args: IdleTaskSupport,
    __args_2: Option<unsafe fn() -> f64>,
) -> shared_ptr<DefaultForegroundTaskRunner, *mut DefaultForegroundTaskRunner> {
    allocate_shared_3374(rt::zeroed!(allocator<DefaultForegroundTaskRunner>), __args, __args_2)
}

pub unsafe fn make_shared_DefaultJobState_0a29(
    __args: *mut Platform,
    __args_2: *mut __Cr_unique_ptr_JobTask_1a2db,
    __args_3: *mut TaskPriority,
    __args_4: *mut usize,
) -> shared_ptr<DefaultJobState, *mut DefaultJobState> {
    allocate_shared_DefaultJobState_233b(rt::zeroed!(allocator<DefaultJobState>), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_a8b2(
    __args: i32,
    __args_2: Option<unsafe fn() -> f64>,
    __args_3: Thread_Priority,
) -> shared_ptr<DefaultWorkerThreadsTaskRunner, *mut DefaultWorkerThreadsTaskRunner> {
    allocate_shared_1b77(rt::zeroed!(allocator<DefaultWorkerThreadsTaskRunner>), __args, __args_2, __args_3)
}

pub unsafe fn make_shared_InjectedScript_d95f(
    __args: *mut InspectedContext,
    __args_2: i32,
) -> shared_ptr<InjectedScript, *mut InjectedScript> {
    allocate_shared_InjectedScript_95ba(rt::zeroed!(allocator<InjectedScript>), __args, __args_2)
}

pub unsafe fn make_shared_StackFrame_3693(
    __args: *mut String16,
    __args_2: i32,
    __args_3: *mut String16,
    __args_4: i32,
    __args_5: i32,
    __args_6: bool,
    __args_7: bool,
) -> shared_ptr<StackFrame, *mut StackFrame> {
    allocate_shared_StackFrame_faaa(
        rt::zeroed!(allocator<StackFrame>),
        __args,
        __args_2,
        __args_3,
        __args_4,
        __args_5,
        __args_6,
        __args_7,
    )
}

pub unsafe fn make_shared_9805(
    __args: *mut V8InspectorClient,
    __args_2: i32,
) -> shared_ptr<V8DebuggerBarrier, *mut V8DebuggerBarrier> {
    allocate_shared_7fa4(rt::zeroed!(allocator<V8DebuggerBarrier>), __args, __args_2)
}

pub unsafe fn make_shared_AsyncCallbacks_0()
-> shared_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks, *mut V8HeapProfilerAgentImpl_AsyncCallbacks> {
    allocate_shared_AsyncCallbacks_3967(rt::zeroed!(allocator<V8HeapProfilerAgentImpl_AsyncCallbacks>))
}

// LWG-2996
// We don't backport because it is an evolutionary change.

pub unsafe fn static_pointer_cast_LocalizedNumberFormatter_UMemory(
    __r: *mut shared_ptr<UMemory, *mut UMemory>,
) -> shared_ptr<LocalizedNumberFormatter, *mut LocalizedNumberFormatter> {
    let p_1 = (*__r).get();
    shared_ptr::<LocalizedNumberFormatter, *mut LocalizedNumberFormatter>::new_shared_ptr_UMemory_ref(
        __r,
        if p_1.is_null() {
            std::ptr::null_mut::<LocalizedNumberFormatter>()
        } else {
            (p_1 as *mut u8).sub(288) as *mut LocalizedNumberFormatter
        },
    )
}

impl weak_ptr<EvaluateCallback> {
    #[inline]
    pub unsafe fn use_count(self) -> isize {
        if !self.__cntrl_.is_null() { __shared_weak_count::use_count(self.__cntrl_) } else { 0 }
    }
}

pub unsafe fn atomic_load_UniqueArray_const_u8(
    __p: *const shared_ptr_UniqueArray_const_u8,
) -> shared_ptr_UniqueArray_const_u8 {
    let m = __get_sp_mut(__p as *const rt::c_void);
    __Cr_lock_589e5(m);
    let mut q = shared_ptr_UniqueArray_const_u8::__Cr_new_T_d58d3(*__p);
    let _q = rt::guard(&raw mut q);
    __Cr_unlock_0c795(m);
    core::mem::forget(_q);
    q
}

pub unsafe fn atomic_store_UniqueArray_const_u8(
    __p: *mut shared_ptr_UniqueArray_const_u8,
    mut __r: shared_ptr_UniqueArray_const_u8,
) {
    let _r = rt::guard(&raw mut __r);
    let m = __get_sp_mut(__p as *const rt::c_void);
    __Cr_lock_589e5(m);
    shared_ptr_UniqueArray_const_u8::swap(__p, &raw mut __r);
    __Cr_unlock_0c795(m);
}
