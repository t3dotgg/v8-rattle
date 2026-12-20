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

use crate::imports::{
    __Cr_dtor_ae4bc, __Cr_lock_589e5, __Cr_lock_ee4ed, __Cr_unlock_0c795, __get_deleter, __get_sp_mut,
    __libcpp_verbose_abort_ade8d, __release_weak,
};
use crate::include::libplatform::libplatform::IdleTaskSupport;
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_inspector::{V8InspectorClient, V8InspectorSession};
use crate::include::v8_internal::BackingStoreBase;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Context, Local_Resolver, Local_Value};
use crate::include::v8_persistent_handle::Global_Value;
use crate::include::v8_platform::{Allocator, PageAllocator, Platform, TaskPriority, TaskRunner};
use crate::include::v8_wasm::WasmStreaming;
use crate::lib::__compare::compare_three_way::compare_three_way;
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__memory::allocator::allocator_string;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string;
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::unique_ptr::{default_delete_i8_array, unique_ptr_i8_array};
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
use crate::src::base::unique_array::UniqueArray_const_u8;
use crate::src::base::vector::Vector_const_u8;
use crate::src::base::virtual_address_space_page_allocator::VirtualAddressSpacePageAllocator;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::osr::OsrHelper;
use crate::src::copies::lib::__functional::hash::{hash_EvaluateCallback_ptr, hash_WasmWrapperHandle_ptr};
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_u8_ptr;
use crate::src::copies::lib::__memory::allocation_guard::{
    __allocation_guard_0739, __allocation_guard_0839, __allocation_guard_15d9, __allocation_guard_17de,
    __allocation_guard_1d9f, __allocation_guard_252f, __allocation_guard_264f, __allocation_guard_27dc,
    __allocation_guard_3003, __allocation_guard_3a6e, __allocation_guard_3db0, __allocation_guard_3dfa,
    __allocation_guard_4097, __allocation_guard_49b3, __allocation_guard_6195, __allocation_guard_6806,
    __allocation_guard_6dd2, __allocation_guard_78e4, __allocation_guard_7916, __allocation_guard_7cfb,
    __allocation_guard_816e, __allocation_guard_8590, __allocation_guard_8fad, __allocation_guard_9210,
    __allocation_guard_a1fe, __allocation_guard_acf8, __allocation_guard_b26c, __allocation_guard_bd16,
    __allocation_guard_c050, __allocation_guard_c080, __allocation_guard_c650, __allocation_guard_d2be,
    __allocation_guard_d683, __allocation_guard_e1d4, __allocation_guard_ee67, __allocation_guard_f5f4,
    __allocation_guard_fa51,
};
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_vector_Chunk_bdeb4, __Cr_allocator_vector_Chunk_e244d, __Cr_allocator_vector_Chunk_e4b84,
    __Cr_allocator_vector_Chunk_e5662, allocator_001f, allocator_02c1, allocator_0a25, allocator_0c3e, allocator_0f39,
    allocator_1299, allocator_13a6, allocator_1af6, allocator_218a, allocator_260d, allocator_2c5c, allocator_2d08,
    allocator_2e0e, allocator_2f9c, allocator_3511, allocator_3911, allocator_3977, allocator_3e03, allocator_3ea8,
    allocator_3f30, allocator_4172, allocator_44fc, allocator_458f, allocator_4de5, allocator_50cb, allocator_511a,
    allocator_511b, allocator_52fd, allocator_5b0f, allocator_5f48, allocator_6145, allocator_6724, allocator_6789,
    allocator_679e, allocator_6eef, allocator_7189, allocator_72ba, allocator_76a3, allocator_7d1e, allocator_7e11,
    allocator_80f3, allocator_80f8, allocator_813b, allocator_843f, allocator_877d, allocator_89ea, allocator_8e02,
    allocator_938f, allocator_997b, allocator_9dd9, allocator_9e5e, allocator_9f32, allocator_AsyncCallbacks,
    allocator_AsyncCompilationResolver, allocator_AsyncStackTrace, allocator_BackingStore, allocator_BreakIterator,
    allocator_CancelToken, allocator_CodeCacheForTesting, allocator_Collator, allocator_CompilationStatistics,
    allocator_Counters, allocator_Coverage, allocator_CppgcPlatformAdapter, allocator_DateIntervalFormat,
    allocator_DefaultForegroundTaskRunner, allocator_DefaultInSandboxAllocator, allocator_DefaultJobState,
    allocator_DefaultWorkerThreadsTaskRunner, allocator_DisplayNamesInternal, allocator_Duration,
    allocator_FastApiData, allocator_FutexManagedObjectWaitList, allocator_Global_Value,
    allocator_IcuBreakIteratorWithText, allocator_IncrementalMarkingSchedule, allocator_InjectedScript,
    allocator_InspectedContext, allocator_Instant, allocator_JSHeapBroker, allocator_ListFormatter, allocator_Locale,
    allocator_LocalizedNumberFormatter, allocator_NativeModule, allocator_NativeModuleWireBytesStorage,
    allocator_OperationsBarrier, allocator_OsrHelper, allocator_PlainDate, allocator_PlainDateTime,
    allocator_PlainMonthDay, allocator_PlainTime, allocator_PlainYearMonth, allocator_PluralRulesInternal,
    allocator_Recorder, allocator_RelativeDateTimeFormatter, allocator_Resolver, allocator_SectionBuffer,
    allocator_SimpleDateFormat, allocator_StackFrame, allocator_StreamingDecoder, allocator_UniqueArray_const_u8,
    allocator_V8DebuggerBarrier, allocator_V8DebuggerScript, allocator_V8InspectorSessionImpl,
    allocator_V8StackTraceImpl, allocator_VirtualAddressSpacePageAllocator, allocator_WasmDispatchTableData,
    allocator_WasmModule, allocator_WasmModuleCoverageData, allocator_WasmStreaming, allocator_WasmWrapperHandle,
    allocator_ZonedDateTime, allocator___empty_state_i8, allocator_a000, allocator_a0d3, allocator_a7c2,
    allocator_a978, allocator_acff, allocator_b354, allocator_b6ea, allocator_bool, allocator_c25c, allocator_c614,
    allocator_c63d, allocator_c661, allocator_c998, allocator_cd3d, allocator_cf35, allocator_cfcd, allocator_d242,
    allocator_d93c, allocator_e2d2, allocator_e46d, allocator_e998, allocator_ec29, allocator_ef09, allocator_f154,
    allocator_f19d, allocator_f236, allocator_f2ee, allocator_f3dd, allocator_f76d, allocator_fe69, allocator_i8_array,
    allocator_vector_u8,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_vector_Chunk_2ac82, __Cr_allocator_traits_allocator_vector_Chunk_34b2a,
    __Cr_allocator_traits_allocator_vector_Chunk_9f0cd, __Cr_allocator_traits_allocator_vector_Chunk_bcc7d,
    __Cr_allocator_traits_c8ea_bc8ea, allocator_traits_0e0c, allocator_traits_1005, allocator_traits_1311,
    allocator_traits_24dc, allocator_traits_29e5, allocator_traits_348f, allocator_traits_3490, allocator_traits_3b84,
    allocator_traits_4596, allocator_traits_4ed0, allocator_traits_5399, allocator_traits_57b8, allocator_traits_57bf,
    allocator_traits_6740, allocator_traits_6be6, allocator_traits_6ccd, allocator_traits_6f2e, allocator_traits_7124,
    allocator_traits_76a6, allocator_traits_8972, allocator_traits_8bb7, allocator_traits_8cba, allocator_traits_9109,
    allocator_traits_972e, allocator_traits_9c1e, allocator_traits_9ed3, allocator_traits_9ed7, allocator_traits_a05e,
    allocator_traits_a63a, allocator_traits_allocator_AsyncCallbacks, allocator_traits_allocator_CodeCacheForTesting,
    allocator_traits_allocator_Counters, allocator_traits_allocator_CppgcPlatformAdapter,
    allocator_traits_allocator_DefaultJobState, allocator_traits_allocator_Global_Value,
    allocator_traits_allocator_InjectedScript, allocator_traits_allocator_OperationsBarrier,
    allocator_traits_allocator_OsrHelper, allocator_traits_allocator_Recorder, allocator_traits_allocator_Resolver,
    allocator_traits_allocator_SectionBuffer, allocator_traits_allocator_StackFrame,
    allocator_traits_allocator_UniqueArray_const_u8, allocator_traits_allocator_V8DebuggerBarrier,
    allocator_traits_allocator_WasmDispatchTableData, allocator_traits_allocator_WasmModule,
    allocator_traits_allocator_WasmModuleCoverageData, allocator_traits_allocator_WasmStreaming,
    allocator_traits_allocator_WasmWrapperHandle, allocator_traits_allocator_bool,
    allocator_traits_allocator_vector_u8, allocator_traits_b142, allocator_traits_bdbc, allocator_traits_bf76,
    allocator_traits_cb75, allocator_traits_cdbc, allocator_traits_ce1a, allocator_traits_ced5, allocator_traits_cf01,
    allocator_traits_d3bc, allocator_traits_d608, allocator_traits_d72f, allocator_traits_e37a, allocator_traits_e62b,
    allocator_traits_e944, allocator_traits_f55f, allocator_traits_fdf6, allocator_traits_ffcc,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __Cr_pointer_traits_2739_52739, __Cr_pointer_traits_6895_16895, __to_address_03b6, __to_address_1111,
    __to_address_1538, __to_address_155c, __to_address_2a89, __to_address_33e4, __to_address_3ea7, __to_address_40e6,
    __to_address_675a, __to_address_700f, __to_address_7c26, __to_address_8097, __to_address_85fa, __to_address_8995,
    __to_address_8f85, __to_address_9884, __to_address_98d6, __to_address_995a, __to_address_9ed0, __to_address_a464,
    __to_address_a529, __to_address_a970, __to_address_b069, __to_address_b722, __to_address_c15c, __to_address_c1de,
    __to_address_c6ed, __to_address_ce24, __to_address_dcdb, __to_address_e5ce, __to_address_e7d4, __to_address_e87c,
    __to_address_ebf5, __to_address_edde, __to_address_ee12, __to_address_f49c, __to_address_fa58, pointer_traits_0277,
    pointer_traits_043f, pointer_traits_092c, pointer_traits_1103, pointer_traits_1116, pointer_traits_14c2,
    pointer_traits_1d2c, pointer_traits_1e94, pointer_traits_2161, pointer_traits_2398, pointer_traits_2708,
    pointer_traits_2a64, pointer_traits_2bcb, pointer_traits_2d60, pointer_traits_2fee, pointer_traits_30de,
    pointer_traits_3365, pointer_traits_35c8, pointer_traits_384a, pointer_traits_39b2, pointer_traits_3f71,
    pointer_traits_4181, pointer_traits_453d, pointer_traits_50bf, pointer_traits_52a1, pointer_traits_5375,
    pointer_traits_55b4, pointer_traits_5db4, pointer_traits_5e18, pointer_traits_6052, pointer_traits_609c,
    pointer_traits_6a5e, pointer_traits_6b14, pointer_traits_6ca1, pointer_traits_6e95, pointer_traits_6fcb,
    pointer_traits_7085, pointer_traits_71f9, pointer_traits_764a, pointer_traits_767a, pointer_traits_7770,
    pointer_traits_7a9f, pointer_traits_7b8e, pointer_traits_7eba, pointer_traits_85f6, pointer_traits_8ce5,
    pointer_traits_92ee, pointer_traits_9763, pointer_traits_99f3, pointer_traits_a307, pointer_traits_ae75,
    pointer_traits_b769, pointer_traits_be8a, pointer_traits_bfd4, pointer_traits_c489, pointer_traits_c7bc,
    pointer_traits_ca42, pointer_traits_cf59, pointer_traits_cfb2, pointer_traits_d494, pointer_traits_d783,
    pointer_traits_dd0c, pointer_traits_df14, pointer_traits_e37e, pointer_traits_e409, pointer_traits_ecfe,
    pointer_traits_edf9, pointer_traits_efa7, pointer_traits_f077, pointer_traits_f358, pointer_traits_f42f,
    pointer_traits_f78f, pointer_traits_f7f2, pointer_traits_fa35,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_BackingStore_43bf7, __Cr_unique_ptr_JobTask_1a2db, default_delete_1aaa, default_delete_48b6,
    default_delete_4d46, default_delete_9338, default_delete_AsyncCompilationResolver, default_delete_AsyncStackTrace,
    default_delete_BackingStore, default_delete_BreakIterator, default_delete_CancelToken, default_delete_Collator,
    default_delete_CompilationStatistics, default_delete_Coverage, default_delete_DateIntervalFormat,
    default_delete_DisplayNamesInternal, default_delete_Duration, default_delete_FastApiData_array,
    default_delete_IncrementalMarkingSchedule, default_delete_InspectedContext, default_delete_Instant,
    default_delete_JSHeapBroker, default_delete_ListFormatter, default_delete_Locale, default_delete_NativeModule,
    default_delete_PlainDate, default_delete_PlainDateTime, default_delete_PlainMonthDay, default_delete_PlainTime,
    default_delete_PlainYearMonth, default_delete_PluralRulesInternal, default_delete_SimpleDateFormat,
    default_delete_StreamingDecoder, default_delete_V8DebuggerScript, default_delete_V8InspectorSessionImpl,
    default_delete_V8StackTraceImpl, default_delete_VirtualAddressSpacePageAllocator, default_delete_ZonedDateTime,
    default_delete___empty_state_i8, default_delete_vector_u8, unique_ptr_4a63, unique_ptr_5659, unique_ptr_8dd9,
    unique_ptr_AsyncCompilationResolver, unique_ptr_AsyncStackTrace, unique_ptr_BreakIterator, unique_ptr_CancelToken,
    unique_ptr_Collator, unique_ptr_CompilationStatistics, unique_ptr_Coverage, unique_ptr_DateIntervalFormat,
    unique_ptr_DisplayNamesInternal, unique_ptr_Duration, unique_ptr_FastApiData,
    unique_ptr_IncrementalMarkingSchedule, unique_ptr_InspectedContext, unique_ptr_Instant, unique_ptr_JSHeapBroker,
    unique_ptr_ListFormatter, unique_ptr_Locale, unique_ptr_NativeModule, unique_ptr_PlainDate,
    unique_ptr_PlainDateTime, unique_ptr_PlainMonthDay, unique_ptr_PlainTime, unique_ptr_PlainYearMonth,
    unique_ptr_PluralRulesInternal, unique_ptr_SimpleDateFormat, unique_ptr_StreamingDecoder,
    unique_ptr_V8DebuggerScript, unique_ptr_V8InspectorSessionImpl, unique_ptr_V8StackTraceImpl,
    unique_ptr_VirtualAddressSpacePageAllocator, unique_ptr_WasmStreamingImpl, unique_ptr_ZonedDateTime,
    unique_ptr___empty_state_i8, unique_ptr_f295, unique_ptr_vector_u8,
};
use crate::src::copies::lib::__utility::swap::{
    __Cr_swap_Allocator_ptr_Allocator_ptr_ref_Allocator_ptr_ref_41_7c798,
    __Cr_swap_Allocator_ptr_Allocator_ptr_ref_Allocator_ptr_ref_41_e091c,
    __Cr_swap_Recorder_ptr_Recorder_ptr_ref_Recorder_ptr_ref_41_17b1d,
    __Cr_swap_Recorder_ptr_Recorder_ptr_ref_Recorder_ptr_ref_41_9e2f3, swap_3b88, swap_AsyncStackTrace_ptr,
    swap_BackingStore_ptr, swap_CancelToken_ptr, swap_CompilationStatistics_ptr, swap_Counters_ptr,
    swap_DefaultForegroundTaskRunner_ptr, swap_DefaultJobState_ptr, swap_EvaluateCallback_ptr,
    swap_IncrementalMarkingSchedule_ptr, swap_InjectedScript_ptr, swap_InspectedContext_ptr, swap_JSHeapBroker_ptr,
    swap_NativeModule_ptr, swap_OsrHelper_ptr, swap_PageAllocator_ptr, swap_PlainTime_ptr, swap_StackFrame_ptr,
    swap_StreamingDecoder_ptr, swap_TaskRunner_ptr, swap_UMemory_ptr, swap_UniqueArray_const_u8_ptr,
    swap_V8DebuggerBarrier_ptr, swap_V8DebuggerScript_ptr, swap_V8InspectorSessionImpl_ptr, swap_V8StackTraceImpl_ptr,
    swap_WasmModuleCoverageData_ptr, swap_WasmModule_ptr, swap_WasmStreaming_ptr, swap_WasmWrapperHandle_ptr,
    swap_WireBytesStorage_ptr, swap___empty_state_i8_ptr, swap___shared_weak_count_ptr, swap_bool_ptr,
    swap_const_PlainDate_ptr, swap_const_WasmModule_ptr, swap_const_ZonedDateTime_ptr, swap_const_i8_ptr,
    swap_vector_u8_ptr,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Chunk_72ce0, __Cr_vector_Chunk_9d677, __Cr_vector_Chunk_a85c2, __Cr_vector_Chunk_c13ac, vector_u8,
};
use crate::src::debug::debug_coverage::Coverage;
use crate::src::diagnostics::compilation_statistics::CompilationStatistics;
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::handles::handles::DirectHandle_String_;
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
use crate::src::inspector::v8_runtime_agent_impl::{
    EvaluateCallbackWrapper_AwaitPromiseCallback, EvaluateCallbackWrapper_CallFunctionOnCallback,
    EvaluateCallbackWrapper_EvaluateCallback, EvaluateCallbackWrapper_RunScriptCallback,
};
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
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::sandbox::sandbox::{DefaultInSandboxAllocator, Sandbox};
use crate::src::tasks::operations_barrier::OperationsBarrier;
use crate::src::wasm::compilation_environment::WireBytesStorage;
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

#[inline]
pub unsafe fn __throw_bad_weak_ptr() -> ! {
    __libcpp_verbose_abort_ade8d(c"bad_weak_ptr was thrown in -fno-exceptions mode".as_ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_i8_ptr_822f {
    pub base: __shared_weak_count,
    pub __ptr_: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_i8_ptr_822f_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_i8_ptr_822f),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_i8_ptr_822f),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_i8_ptr_822f),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_i8_ptr_822f, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_i8_ptr_822f),
}

unsafe extern "C" fn __shared_ptr_pointer_i8_ptr_822f_VTABLE_0(p0: *mut __shared_ptr_pointer_i8_ptr_822f) {
    __shared_ptr_pointer_i8_ptr_822f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_i8_ptr_822f_VTABLE_1(p0: *mut __shared_ptr_pointer_i8_ptr_822f) {
    __shared_ptr_pointer_i8_ptr_822f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_i8_ptr_822f_VTABLE_2(p0: *mut __shared_ptr_pointer_i8_ptr_822f) {
    __shared_ptr_pointer_i8_ptr_822f::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_i8_ptr_822f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_62d0 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut IncrementalMarkingSchedule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_62d0_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_62d0),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_62d0),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_62d0),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_62d0, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_62d0),
}

unsafe extern "C" fn __shared_ptr_pointer_62d0_VTABLE_0(p0: *mut __shared_ptr_pointer_62d0) {
    __shared_ptr_pointer_62d0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_62d0_VTABLE_1(p0: *mut __shared_ptr_pointer_62d0) {
    __shared_ptr_pointer_62d0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_62d0_VTABLE_2(p0: *mut __shared_ptr_pointer_62d0) {
    __shared_ptr_pointer_62d0::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_62d0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_0a70 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut BreakIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_0a70_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_0a70),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_0a70),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_0a70),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_0a70, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_0a70),
}

unsafe extern "C" fn __shared_ptr_pointer_0a70_VTABLE_0(p0: *mut __shared_ptr_pointer_0a70) {
    __shared_ptr_pointer_0a70::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_0a70_VTABLE_1(p0: *mut __shared_ptr_pointer_0a70) {
    __shared_ptr_pointer_0a70::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_0a70_VTABLE_2(p0: *mut __shared_ptr_pointer_0a70) {
    __shared_ptr_pointer_0a70::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_0a70 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Collator_ptr_0828 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut Collator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Collator_ptr_0828_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_Collator_ptr_0828),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_Collator_ptr_0828),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_Collator_ptr_0828),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_Collator_ptr_0828, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_Collator_ptr_0828),
}

unsafe extern "C" fn __shared_ptr_pointer_Collator_ptr_0828_VTABLE_0(p0: *mut __shared_ptr_pointer_Collator_ptr_0828) {
    __shared_ptr_pointer_Collator_ptr_0828::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Collator_ptr_0828_VTABLE_1(p0: *mut __shared_ptr_pointer_Collator_ptr_0828) {
    __shared_ptr_pointer_Collator_ptr_0828::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Collator_ptr_0828_VTABLE_2(p0: *mut __shared_ptr_pointer_Collator_ptr_0828) {
    __shared_ptr_pointer_Collator_ptr_0828::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_Collator_ptr_0828 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_71ef {
    pub base: __shared_weak_count,
    pub __ptr_: *mut DateIntervalFormat,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_71ef_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_71ef),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_71ef),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_71ef),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_71ef, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_71ef),
}

unsafe extern "C" fn __shared_ptr_pointer_71ef_VTABLE_0(p0: *mut __shared_ptr_pointer_71ef) {
    __shared_ptr_pointer_71ef::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_71ef_VTABLE_1(p0: *mut __shared_ptr_pointer_71ef) {
    __shared_ptr_pointer_71ef::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_71ef_VTABLE_2(p0: *mut __shared_ptr_pointer_71ef) {
    __shared_ptr_pointer_71ef::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_71ef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_a244 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ListFormatter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_a244_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_a244),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_a244),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_a244),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_a244, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_a244),
}

unsafe extern "C" fn __shared_ptr_pointer_a244_VTABLE_0(p0: *mut __shared_ptr_pointer_a244) {
    __shared_ptr_pointer_a244::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_a244_VTABLE_1(p0: *mut __shared_ptr_pointer_a244) {
    __shared_ptr_pointer_a244::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_a244_VTABLE_2(p0: *mut __shared_ptr_pointer_a244) {
    __shared_ptr_pointer_a244::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_a244 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Locale_ptr_4ded {
    pub base: __shared_weak_count,
    pub __ptr_: *mut Locale,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Locale_ptr_4ded_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_Locale_ptr_4ded),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_Locale_ptr_4ded),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_Locale_ptr_4ded),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_Locale_ptr_4ded, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_Locale_ptr_4ded),
}

unsafe extern "C" fn __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_0(p0: *mut __shared_ptr_pointer_Locale_ptr_4ded) {
    __shared_ptr_pointer_Locale_ptr_4ded::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_1(p0: *mut __shared_ptr_pointer_Locale_ptr_4ded) {
    __shared_ptr_pointer_Locale_ptr_4ded::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Locale_ptr_4ded_VTABLE_2(p0: *mut __shared_ptr_pointer_Locale_ptr_4ded) {
    __shared_ptr_pointer_Locale_ptr_4ded::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_Locale_ptr_4ded {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_9833 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut SimpleDateFormat,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_9833_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_9833),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_9833),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_9833),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_9833, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_9833),
}

unsafe extern "C" fn __shared_ptr_pointer_9833_VTABLE_0(p0: *mut __shared_ptr_pointer_9833) {
    __shared_ptr_pointer_9833::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_9833_VTABLE_1(p0: *mut __shared_ptr_pointer_9833) {
    __shared_ptr_pointer_9833::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_9833_VTABLE_2(p0: *mut __shared_ptr_pointer_9833) {
    __shared_ptr_pointer_9833::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_9833 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_8991 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut __empty_state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_8991_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_8991),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_8991),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_8991),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_8991, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_8991),
}

unsafe extern "C" fn __shared_ptr_pointer_8991_VTABLE_0(p0: *mut __shared_ptr_pointer_8991) {
    __shared_ptr_pointer_8991::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_8991_VTABLE_1(p0: *mut __shared_ptr_pointer_8991) {
    __shared_ptr_pointer_8991::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_8991_VTABLE_2(p0: *mut __shared_ptr_pointer_8991) {
    __shared_ptr_pointer_8991::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_8991 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_vector_u8_ptr_2732 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_vector_u8_ptr_2732_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_vector_u8_ptr_2732),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_vector_u8_ptr_2732),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_vector_u8_ptr_2732),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_vector_u8_ptr_2732, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_vector_u8_ptr_2732),
}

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
    __shared_ptr_pointer_vector_u8_ptr_2732::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_vector_u8_ptr_2732 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Duration_ptr_5809 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut Duration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Duration_ptr_5809_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_Duration_ptr_5809),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_Duration_ptr_5809),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_Duration_ptr_5809),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_Duration_ptr_5809, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_Duration_ptr_5809),
}

unsafe extern "C" fn __shared_ptr_pointer_Duration_ptr_5809_VTABLE_0(p0: *mut __shared_ptr_pointer_Duration_ptr_5809) {
    __shared_ptr_pointer_Duration_ptr_5809::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Duration_ptr_5809_VTABLE_1(p0: *mut __shared_ptr_pointer_Duration_ptr_5809) {
    __shared_ptr_pointer_Duration_ptr_5809::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Duration_ptr_5809_VTABLE_2(p0: *mut __shared_ptr_pointer_Duration_ptr_5809) {
    __shared_ptr_pointer_Duration_ptr_5809::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_Duration_ptr_5809 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Instant_ptr_822d {
    pub base: __shared_weak_count,
    pub __ptr_: *mut Instant,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Instant_ptr_822d_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_Instant_ptr_822d),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_Instant_ptr_822d),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_Instant_ptr_822d),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_Instant_ptr_822d, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_Instant_ptr_822d),
}

unsafe extern "C" fn __shared_ptr_pointer_Instant_ptr_822d_VTABLE_0(p0: *mut __shared_ptr_pointer_Instant_ptr_822d) {
    __shared_ptr_pointer_Instant_ptr_822d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Instant_ptr_822d_VTABLE_1(p0: *mut __shared_ptr_pointer_Instant_ptr_822d) {
    __shared_ptr_pointer_Instant_ptr_822d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Instant_ptr_822d_VTABLE_2(p0: *mut __shared_ptr_pointer_Instant_ptr_822d) {
    __shared_ptr_pointer_Instant_ptr_822d::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_Instant_ptr_822d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_PlainDate_ptr_93a6 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut PlainDate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_PlainDate_ptr_93a6_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_PlainDate_ptr_93a6),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_PlainDate_ptr_93a6),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_PlainDate_ptr_93a6),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_PlainDate_ptr_93a6, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_PlainDate_ptr_93a6),
}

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
    __shared_ptr_pointer_PlainDate_ptr_93a6::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_PlainDate_ptr_93a6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_7b24 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut PlainDateTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_7b24_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_7b24),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_7b24),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_7b24),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_7b24, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_7b24),
}

unsafe extern "C" fn __shared_ptr_pointer_7b24_VTABLE_0(p0: *mut __shared_ptr_pointer_7b24) {
    __shared_ptr_pointer_7b24::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_7b24_VTABLE_1(p0: *mut __shared_ptr_pointer_7b24) {
    __shared_ptr_pointer_7b24::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_7b24_VTABLE_2(p0: *mut __shared_ptr_pointer_7b24) {
    __shared_ptr_pointer_7b24::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_7b24 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_d801 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut PlainMonthDay,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_d801_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_d801),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_d801),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_d801),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_d801, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_d801),
}

unsafe extern "C" fn __shared_ptr_pointer_d801_VTABLE_0(p0: *mut __shared_ptr_pointer_d801) {
    __shared_ptr_pointer_d801::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_d801_VTABLE_1(p0: *mut __shared_ptr_pointer_d801) {
    __shared_ptr_pointer_d801::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_d801_VTABLE_2(p0: *mut __shared_ptr_pointer_d801) {
    __shared_ptr_pointer_d801::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_d801 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_PlainTime_ptr_8013 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut PlainTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_PlainTime_ptr_8013_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_PlainTime_ptr_8013),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_PlainTime_ptr_8013),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_PlainTime_ptr_8013),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_PlainTime_ptr_8013, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_PlainTime_ptr_8013),
}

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
    __shared_ptr_pointer_PlainTime_ptr_8013::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_PlainTime_ptr_8013 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_97fc {
    pub base: __shared_weak_count,
    pub __ptr_: *mut PlainYearMonth,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_97fc_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_97fc),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_97fc),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_97fc),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_97fc, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_97fc),
}

unsafe extern "C" fn __shared_ptr_pointer_97fc_VTABLE_0(p0: *mut __shared_ptr_pointer_97fc) {
    __shared_ptr_pointer_97fc::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_97fc_VTABLE_1(p0: *mut __shared_ptr_pointer_97fc) {
    __shared_ptr_pointer_97fc::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_97fc_VTABLE_2(p0: *mut __shared_ptr_pointer_97fc) {
    __shared_ptr_pointer_97fc::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_97fc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_2e3b {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ZonedDateTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_2e3b_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_2e3b),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_2e3b),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_2e3b),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_2e3b, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_2e3b),
}

unsafe extern "C" fn __shared_ptr_pointer_2e3b_VTABLE_0(p0: *mut __shared_ptr_pointer_2e3b) {
    __shared_ptr_pointer_2e3b::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_2e3b_VTABLE_1(p0: *mut __shared_ptr_pointer_2e3b) {
    __shared_ptr_pointer_2e3b::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_2e3b_VTABLE_2(p0: *mut __shared_ptr_pointer_2e3b) {
    __shared_ptr_pointer_2e3b::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_2e3b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_91e1 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut VirtualAddressSpacePageAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_91e1_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_91e1),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_91e1),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_91e1),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_91e1, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_91e1),
}

unsafe extern "C" fn __shared_ptr_pointer_91e1_VTABLE_0(p0: *mut __shared_ptr_pointer_91e1) {
    __shared_ptr_pointer_91e1::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_91e1_VTABLE_1(p0: *mut __shared_ptr_pointer_91e1) {
    __shared_ptr_pointer_91e1::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_91e1_VTABLE_2(p0: *mut __shared_ptr_pointer_91e1) {
    __shared_ptr_pointer_91e1::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_91e1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_3e14 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut AsyncCompilationResolver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_3e14_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_3e14),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_3e14),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_3e14),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_3e14, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_3e14),
}

unsafe extern "C" fn __shared_ptr_pointer_3e14_VTABLE_0(p0: *mut __shared_ptr_pointer_3e14) {
    __shared_ptr_pointer_3e14::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_3e14_VTABLE_1(p0: *mut __shared_ptr_pointer_3e14) {
    __shared_ptr_pointer_3e14::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_3e14_VTABLE_2(p0: *mut __shared_ptr_pointer_3e14) {
    __shared_ptr_pointer_3e14::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_3e14 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_BackingStore_ptr_3c1f {
    pub base: __shared_weak_count,
    pub __ptr_: *mut BackingStore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_BackingStore_ptr_3c1f_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_BackingStore_ptr_3c1f),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_BackingStore_ptr_3c1f),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_BackingStore_ptr_3c1f),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_BackingStore_ptr_3c1f, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_BackingStore_ptr_3c1f),
}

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
    __shared_ptr_pointer_BackingStore_ptr_3c1f::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_BackingStore_ptr_3c1f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_099a {
    pub base: __shared_weak_count,
    pub __ptr_: *mut CompilationStatistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_099a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_099a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_099a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_099a),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_099a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_099a),
}

unsafe extern "C" fn __shared_ptr_pointer_099a_VTABLE_0(p0: *mut __shared_ptr_pointer_099a) {
    __shared_ptr_pointer_099a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_099a_VTABLE_1(p0: *mut __shared_ptr_pointer_099a) {
    __shared_ptr_pointer_099a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_099a_VTABLE_2(p0: *mut __shared_ptr_pointer_099a) {
    __shared_ptr_pointer_099a::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_099a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Coverage_ptr_c6c3 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut Coverage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Coverage_ptr_c6c3_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_Coverage_ptr_c6c3),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_Coverage_ptr_c6c3),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_Coverage_ptr_c6c3),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_Coverage_ptr_c6c3, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_Coverage_ptr_c6c3),
}

unsafe extern "C" fn __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_0(p0: *mut __shared_ptr_pointer_Coverage_ptr_c6c3) {
    __shared_ptr_pointer_Coverage_ptr_c6c3::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_1(p0: *mut __shared_ptr_pointer_Coverage_ptr_c6c3) {
    __shared_ptr_pointer_Coverage_ptr_c6c3::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE_2(p0: *mut __shared_ptr_pointer_Coverage_ptr_c6c3) {
    __shared_ptr_pointer_Coverage_ptr_c6c3::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_Coverage_ptr_c6c3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_f6b5 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut DisplayNamesInternal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_f6b5_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_f6b5),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_f6b5),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_f6b5),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_f6b5, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_f6b5),
}

unsafe extern "C" fn __shared_ptr_pointer_f6b5_VTABLE_0(p0: *mut __shared_ptr_pointer_f6b5) {
    __shared_ptr_pointer_f6b5::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f6b5_VTABLE_1(p0: *mut __shared_ptr_pointer_f6b5) {
    __shared_ptr_pointer_f6b5::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_f6b5_VTABLE_2(p0: *mut __shared_ptr_pointer_f6b5) {
    __shared_ptr_pointer_f6b5::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_f6b5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_ac3c {
    pub base: __shared_weak_count,
    pub __ptr_: *mut PluralRulesInternal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_ac3c_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_ac3c),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_ac3c),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_ac3c),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_ac3c, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_ac3c),
}

unsafe extern "C" fn __shared_ptr_pointer_ac3c_VTABLE_0(p0: *mut __shared_ptr_pointer_ac3c) {
    __shared_ptr_pointer_ac3c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ac3c_VTABLE_1(p0: *mut __shared_ptr_pointer_ac3c) {
    __shared_ptr_pointer_ac3c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_ac3c_VTABLE_2(p0: *mut __shared_ptr_pointer_ac3c) {
    __shared_ptr_pointer_ac3c::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_ac3c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_JSHeapBroker_ptr_856b {
    pub base: __shared_weak_count,
    pub __ptr_: *mut JSHeapBroker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_JSHeapBroker_ptr_856b_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_JSHeapBroker_ptr_856b),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_JSHeapBroker_ptr_856b),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_JSHeapBroker_ptr_856b),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_JSHeapBroker_ptr_856b, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_JSHeapBroker_ptr_856b),
}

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
    __shared_ptr_pointer_JSHeapBroker_ptr_856b::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_JSHeapBroker_ptr_856b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_FastApiData_ptr_b585 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut FastApiData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_FastApiData_ptr_b585_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_FastApiData_ptr_b585),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_FastApiData_ptr_b585),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_FastApiData_ptr_b585),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_FastApiData_ptr_b585, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_FastApiData_ptr_b585),
}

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
    __shared_ptr_pointer_FastApiData_ptr_b585::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_FastApiData_ptr_b585 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_NativeModule_ptr_a4b4 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut NativeModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_NativeModule_ptr_a4b4_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_NativeModule_ptr_a4b4),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_NativeModule_ptr_a4b4),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_NativeModule_ptr_a4b4),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_NativeModule_ptr_a4b4, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_NativeModule_ptr_a4b4),
}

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
    __shared_ptr_pointer_NativeModule_ptr_a4b4::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_NativeModule_ptr_a4b4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_5c71 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut StreamingDecoder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_5c71_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_5c71),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_5c71),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_5c71),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_5c71, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_5c71),
}

unsafe extern "C" fn __shared_ptr_pointer_5c71_VTABLE_0(p0: *mut __shared_ptr_pointer_5c71) {
    __shared_ptr_pointer_5c71::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5c71_VTABLE_1(p0: *mut __shared_ptr_pointer_5c71) {
    __shared_ptr_pointer_5c71::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_5c71_VTABLE_2(p0: *mut __shared_ptr_pointer_5c71) {
    __shared_ptr_pointer_5c71::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_5c71 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_32eb {
    pub base: __shared_weak_count,
    pub __ptr_: *mut EvaluateCallbackWrapper_AwaitPromiseCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_32eb_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_32eb),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_32eb),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_32eb),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_32eb, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_32eb),
}

unsafe extern "C" fn __shared_ptr_pointer_32eb_VTABLE_0(p0: *mut __shared_ptr_pointer_32eb) {
    __shared_ptr_pointer_32eb::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_32eb_VTABLE_1(p0: *mut __shared_ptr_pointer_32eb) {
    __shared_ptr_pointer_32eb::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_32eb_VTABLE_2(p0: *mut __shared_ptr_pointer_32eb) {
    __shared_ptr_pointer_32eb::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_32eb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_3555 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut EvaluateCallbackWrapper_CallFunctionOnCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_3555_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_3555),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_3555),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_3555),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_3555, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_3555),
}

unsafe extern "C" fn __shared_ptr_pointer_3555_VTABLE_0(p0: *mut __shared_ptr_pointer_3555) {
    __shared_ptr_pointer_3555::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_3555_VTABLE_1(p0: *mut __shared_ptr_pointer_3555) {
    __shared_ptr_pointer_3555::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_3555_VTABLE_2(p0: *mut __shared_ptr_pointer_3555) {
    __shared_ptr_pointer_3555::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_3555 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_42e5 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut EvaluateCallbackWrapper_EvaluateCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_42e5_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_42e5),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_42e5),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_42e5),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_42e5, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_42e5),
}

unsafe extern "C" fn __shared_ptr_pointer_42e5_VTABLE_0(p0: *mut __shared_ptr_pointer_42e5) {
    __shared_ptr_pointer_42e5::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_42e5_VTABLE_1(p0: *mut __shared_ptr_pointer_42e5) {
    __shared_ptr_pointer_42e5::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_42e5_VTABLE_2(p0: *mut __shared_ptr_pointer_42e5) {
    __shared_ptr_pointer_42e5::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_42e5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_001c {
    pub base: __shared_weak_count,
    pub __ptr_: *mut EvaluateCallbackWrapper_RunScriptCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_001c_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_001c),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_001c),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_001c),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_001c, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_001c),
}

unsafe extern "C" fn __shared_ptr_pointer_001c_VTABLE_0(p0: *mut __shared_ptr_pointer_001c) {
    __shared_ptr_pointer_001c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_001c_VTABLE_1(p0: *mut __shared_ptr_pointer_001c) {
    __shared_ptr_pointer_001c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_001c_VTABLE_2(p0: *mut __shared_ptr_pointer_001c) {
    __shared_ptr_pointer_001c::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_001c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_c37f {
    pub base: __shared_weak_count,
    pub __ptr_: *mut AsyncStackTrace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_c37f_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_c37f),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_c37f),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_c37f),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_c37f, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_c37f),
}

unsafe extern "C" fn __shared_ptr_pointer_c37f_VTABLE_0(p0: *mut __shared_ptr_pointer_c37f) {
    __shared_ptr_pointer_c37f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_c37f_VTABLE_1(p0: *mut __shared_ptr_pointer_c37f) {
    __shared_ptr_pointer_c37f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_c37f_VTABLE_2(p0: *mut __shared_ptr_pointer_c37f) {
    __shared_ptr_pointer_c37f::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_c37f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_ecfa {
    pub base: __shared_weak_count,
    pub __ptr_: *mut InspectedContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_ecfa_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_ecfa),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_ecfa),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_ecfa),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_ecfa, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_ecfa),
}

unsafe extern "C" fn __shared_ptr_pointer_ecfa_VTABLE_0(p0: *mut __shared_ptr_pointer_ecfa) {
    __shared_ptr_pointer_ecfa::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ecfa_VTABLE_1(p0: *mut __shared_ptr_pointer_ecfa) {
    __shared_ptr_pointer_ecfa::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_ecfa_VTABLE_2(p0: *mut __shared_ptr_pointer_ecfa) {
    __shared_ptr_pointer_ecfa::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_ecfa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_7016 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut V8DebuggerScript,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_7016_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_7016),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_7016),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_7016),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_7016, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_7016),
}

unsafe extern "C" fn __shared_ptr_pointer_7016_VTABLE_0(p0: *mut __shared_ptr_pointer_7016) {
    __shared_ptr_pointer_7016::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_7016_VTABLE_1(p0: *mut __shared_ptr_pointer_7016) {
    __shared_ptr_pointer_7016::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_7016_VTABLE_2(p0: *mut __shared_ptr_pointer_7016) {
    __shared_ptr_pointer_7016::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_7016 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_CancelToken_ptr_aa3d {
    pub base: __shared_weak_count,
    pub __ptr_: *mut V8InspectorImpl_EvaluateScope_CancelToken,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_CancelToken_ptr_aa3d_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_CancelToken_ptr_aa3d),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_CancelToken_ptr_aa3d),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_CancelToken_ptr_aa3d),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_CancelToken_ptr_aa3d, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_CancelToken_ptr_aa3d),
}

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
    __shared_ptr_pointer_CancelToken_ptr_aa3d::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_CancelToken_ptr_aa3d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_8da1 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut V8InspectorSessionImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_8da1_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_8da1),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_8da1),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_8da1),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_8da1, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_8da1),
}

unsafe extern "C" fn __shared_ptr_pointer_8da1_VTABLE_0(p0: *mut __shared_ptr_pointer_8da1) {
    __shared_ptr_pointer_8da1::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_8da1_VTABLE_1(p0: *mut __shared_ptr_pointer_8da1) {
    __shared_ptr_pointer_8da1::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_8da1_VTABLE_2(p0: *mut __shared_ptr_pointer_8da1) {
    __shared_ptr_pointer_8da1::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_8da1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_d3b9 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut V8StackTraceImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_d3b9_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_d3b9),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_d3b9),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_d3b9),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_d3b9, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_d3b9),
}

unsafe extern "C" fn __shared_ptr_pointer_d3b9_VTABLE_0(p0: *mut __shared_ptr_pointer_d3b9) {
    __shared_ptr_pointer_d3b9::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_d3b9_VTABLE_1(p0: *mut __shared_ptr_pointer_d3b9) {
    __shared_ptr_pointer_d3b9::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_d3b9_VTABLE_2(p0: *mut __shared_ptr_pointer_d3b9) {
    __shared_ptr_pointer_d3b9::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_d3b9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

impl __shared_ptr_pointer_i8_ptr_822f {
    #[inline]
    pub unsafe fn new(__p: *mut i8, __d: default_delete_i8_array, __a: allocator_i8_array) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_i8_ptr_822f_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_62d0 {
    #[inline]
    pub unsafe fn new(
        __p: *mut IncrementalMarkingSchedule,
        __d: default_delete_IncrementalMarkingSchedule,
        __a: allocator_IncrementalMarkingSchedule,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_62d0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_0a70 {
    #[inline]
    pub unsafe fn new(
        __p: *mut BreakIterator,
        __d: default_delete_BreakIterator,
        __a: allocator_BreakIterator,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_0a70_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_Collator_ptr_0828 {
    #[inline]
    pub unsafe fn new(__p: *mut Collator, __d: default_delete_Collator, __a: allocator_Collator) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Collator_ptr_0828_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_71ef {
    #[inline]
    pub unsafe fn new(
        __p: *mut DateIntervalFormat,
        __d: default_delete_DateIntervalFormat,
        __a: allocator_DateIntervalFormat,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_71ef_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_a244 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ListFormatter,
        __d: shared_ptr_ListFormatter___shared_ptr_default_delete_ListFormatter_ListFormatter,
        __a: allocator_ListFormatter,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_a244_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_Locale_ptr_4ded {
    #[inline]
    pub unsafe fn new(
        __p: *mut Locale,
        __d: shared_ptr_Locale___shared_ptr_default_delete_Locale_Locale,
        __a: allocator_Locale,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Locale_ptr_4ded_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_9833 {
    #[inline]
    pub unsafe fn new(
        __p: *mut SimpleDateFormat,
        __d: default_delete_SimpleDateFormat,
        __a: allocator_SimpleDateFormat,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_9833_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_8991 {
    #[inline]
    pub unsafe fn new(
        __p: *mut __empty_state_i8,
        __d: shared_ptr___empty_state_i8___shared_ptr_default_delete___empty_state_i8_dfb5,
        __a: allocator___empty_state_i8,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_8991_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_vector_u8_ptr_2732 {
    #[inline]
    pub unsafe fn new(
        __p: *mut vector_u8,
        __d: shared_ptr_const_vector_u8___shared_ptr_default_delete_const_vector_u8_vector_u8,
        __a: allocator_vector_u8,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_vector_u8_ptr_2732_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_Duration_ptr_5809 {
    #[inline]
    pub unsafe fn new(__p: *mut Duration, __d: default_delete_Duration, __a: allocator_Duration) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Duration_ptr_5809_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_Instant_ptr_822d {
    #[inline]
    pub unsafe fn new(__p: *mut Instant, __d: default_delete_Instant, __a: allocator_Instant) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Instant_ptr_822d_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_PlainDate_ptr_93a6 {
    #[inline]
    pub unsafe fn new(__p: *mut PlainDate, __d: default_delete_PlainDate, __a: allocator_PlainDate) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_PlainDate_ptr_93a6_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_7b24 {
    #[inline]
    pub unsafe fn new(
        __p: *mut PlainDateTime,
        __d: default_delete_PlainDateTime,
        __a: allocator_PlainDateTime,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_7b24_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_d801 {
    #[inline]
    pub unsafe fn new(
        __p: *mut PlainMonthDay,
        __d: default_delete_PlainMonthDay,
        __a: allocator_PlainMonthDay,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_d801_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_PlainTime_ptr_8013 {
    #[inline]
    pub unsafe fn new(__p: *mut PlainTime, __d: default_delete_PlainTime, __a: allocator_PlainTime) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_PlainTime_ptr_8013_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_97fc {
    #[inline]
    pub unsafe fn new(
        __p: *mut PlainYearMonth,
        __d: default_delete_PlainYearMonth,
        __a: allocator_PlainYearMonth,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_97fc_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_2e3b {
    #[inline]
    pub unsafe fn new(
        __p: *mut ZonedDateTime,
        __d: default_delete_ZonedDateTime,
        __a: allocator_ZonedDateTime,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_2e3b_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_91e1 {
    #[inline]
    pub unsafe fn new(
        __p: *mut VirtualAddressSpacePageAllocator,
        __d: default_delete_VirtualAddressSpacePageAllocator,
        __a: allocator_VirtualAddressSpacePageAllocator,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_91e1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_3e14 {
    #[inline]
    pub unsafe fn new(
        __p: *mut AsyncCompilationResolver,
        __d: shared_ptr_CompilationResultResolver___shared_ptr_default_delete_b255,
        __a: allocator_AsyncCompilationResolver,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_3e14_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_BackingStore_ptr_3c1f {
    #[inline]
    pub unsafe fn new(__p: *mut BackingStore, __d: default_delete_BackingStore, __a: allocator_BackingStore) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr =
            &raw const __shared_ptr_pointer_BackingStore_ptr_3c1f_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_099a {
    #[inline]
    pub unsafe fn new(
        __p: *mut CompilationStatistics,
        __d: shared_ptr_CompilationStatistics___shared_ptr_default_delete_2999,
        __a: allocator_CompilationStatistics,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_099a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_Coverage_ptr_c6c3 {
    #[inline]
    pub unsafe fn new(__p: *mut Coverage, __d: default_delete_Coverage, __a: allocator_Coverage) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Coverage_ptr_c6c3_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_f6b5 {
    #[inline]
    pub unsafe fn new(
        __p: *mut DisplayNamesInternal,
        __d: shared_ptr_DisplayNamesInternal___shared_ptr_default_delete_1253,
        __a: allocator_DisplayNamesInternal,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_f6b5_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_ac3c {
    #[inline]
    pub unsafe fn new(
        __p: *mut PluralRulesInternal,
        __d: default_delete_PluralRulesInternal,
        __a: allocator_PluralRulesInternal,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_ac3c_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_JSHeapBroker_ptr_856b {
    #[inline]
    pub unsafe fn new(
        __p: *mut JSHeapBroker,
        __d: shared_ptr_JSHeapBroker___shared_ptr_default_delete_JSHeapBroker_JSHeapBroker,
        __a: allocator_JSHeapBroker,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr =
            &raw const __shared_ptr_pointer_JSHeapBroker_ptr_856b_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_FastApiData_ptr_b585 {
    #[inline]
    pub unsafe fn new(
        __p: *mut FastApiData,
        __d: shared_ptr_FastApiData_array___shared_ptr_default_delete_FastApiData_array_FastApiData,
        __a: allocator_FastApiData,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_FastApiData_ptr_b585_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_NativeModule_ptr_a4b4 {
    #[inline]
    pub unsafe fn new(
        __p: *mut NativeModule,
        __d: shared_ptr_NativeModule___shared_ptr_default_delete_NativeModule_NativeModule,
        __a: allocator_NativeModule,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr =
            &raw const __shared_ptr_pointer_NativeModule_ptr_a4b4_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_5c71 {
    #[inline]
    pub unsafe fn new(
        __p: *mut StreamingDecoder,
        __d: default_delete_StreamingDecoder,
        __a: allocator_StreamingDecoder,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_5c71_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_32eb {
    #[inline]
    pub unsafe fn new(
        __p: *mut EvaluateCallbackWrapper_AwaitPromiseCallback,
        __d: shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_cee9,
        __a: allocator_7d1e,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_32eb_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_3555 {
    #[inline]
    pub unsafe fn new(
        __p: *mut EvaluateCallbackWrapper_CallFunctionOnCallback,
        __d: shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_62d1,
        __a: allocator_b6ea,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_3555_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_42e5 {
    #[inline]
    pub unsafe fn new(
        __p: *mut EvaluateCallbackWrapper_EvaluateCallback,
        __d: shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_f1cc,
        __a: allocator_cf35,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_42e5_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_001c {
    #[inline]
    pub unsafe fn new(
        __p: *mut EvaluateCallbackWrapper_RunScriptCallback,
        __d: shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_e890,
        __a: allocator_2f9c,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_001c_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_c37f {
    #[inline]
    pub unsafe fn new(
        __p: *mut AsyncStackTrace,
        __d: shared_ptr_AsyncStackTrace___shared_ptr_default_delete_AsyncStackTrace_AsyncStackTrace,
        __a: allocator_AsyncStackTrace,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_c37f_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_ecfa {
    #[inline]
    pub unsafe fn new(
        __p: *mut InspectedContext,
        __d: shared_ptr_InspectedContext___shared_ptr_default_delete_InspectedContext_4e2c,
        __a: allocator_InspectedContext,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_ecfa_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_7016 {
    #[inline]
    pub unsafe fn new(
        __p: *mut V8DebuggerScript,
        __d: default_delete_V8DebuggerScript,
        __a: allocator_V8DebuggerScript,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_7016_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_CancelToken_ptr_aa3d {
    #[inline]
    pub unsafe fn new(
        __p: *mut V8InspectorImpl_EvaluateScope_CancelToken,
        __d: shared_ptr_CancelToken___shared_ptr_default_delete_CancelToken_CancelToken,
        __a: allocator_CancelToken,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_CancelToken_ptr_aa3d_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_8da1 {
    #[inline]
    pub unsafe fn new(
        __p: *mut V8InspectorSessionImpl,
        __d: shared_ptr_V8InspectorSessionImpl___shared_ptr_default_delete_5ac8,
        __a: allocator_V8InspectorSessionImpl,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_8da1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_d3b9 {
    #[inline]
    pub unsafe fn new(
        __p: *mut V8StackTraceImpl,
        __d: default_delete_V8StackTraceImpl,
        __a: allocator_V8StackTraceImpl,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_d3b9_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_i8_ptr_822f {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_i8_array)).call_i8_0((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_62d0 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_IncrementalMarkingSchedule)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_0a70 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_BreakIterator)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Collator_ptr_0828 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_Collator)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_71ef {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_DateIntervalFormat)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_a244 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_ListFormatter)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Locale_ptr_4ded {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_Locale)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_9833 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_SimpleDateFormat)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_8991 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete___empty_state_i8)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_vector_u8_ptr_2732 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_vector_u8)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Duration_ptr_5809 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_Duration)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Instant_ptr_822d {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_Instant)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_PlainDate_ptr_93a6 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_PlainDate)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_7b24 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_PlainDateTime)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_d801 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_PlainMonthDay)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_PlainTime_ptr_8013 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_PlainTime)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_97fc {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_PlainYearMonth)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_2e3b {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_ZonedDateTime)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_91e1 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_VirtualAddressSpacePageAllocator)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_3e14 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_AsyncCompilationResolver)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_BackingStore_ptr_3c1f {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_BackingStore)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_099a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_CompilationStatistics)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Coverage_ptr_c6c3 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_Coverage)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_f6b5 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_DisplayNamesInternal)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_ac3c {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_PluralRulesInternal)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_JSHeapBroker_ptr_856b {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_JSHeapBroker)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_FastApiData_ptr_b585 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_FastApiData_array)).call_FastApiData_0((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_NativeModule_ptr_a4b4 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_NativeModule)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_5c71 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_StreamingDecoder)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_32eb {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_48b6)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_3555 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_9338)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_42e5 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_4d46)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_001c {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_1aaa)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_c37f {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_AsyncStackTrace)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_ecfa {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_InspectedContext)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_7016 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_V8DebuggerScript)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_CancelToken_ptr_aa3d {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_CancelToken)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_8da1 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_V8InspectorSessionImpl)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_d3b9 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_V8StackTraceImpl)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_i8_ptr_822f {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_e46d::new_i8_array(*(this as *mut allocator_i8_array));
        allocator_e46d::deallocate(&raw mut a, pointer_traits_5375::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_62d0 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a =
            allocator_3ea8::new_IncrementalMarkingSchedule(*(this as *mut allocator_IncrementalMarkingSchedule));
        allocator_3ea8::deallocate(&raw mut a, pointer_traits_7770::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_0a70 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_4de5::new_BreakIterator(*(this as *mut allocator_BreakIterator));
        allocator_4de5::deallocate(&raw mut a, pointer_traits_7b8e::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_Collator_ptr_0828 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_89ea::new_Collator(*(this as *mut allocator_Collator));
        allocator_89ea::deallocate(&raw mut a, pointer_traits_52a1::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_71ef {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_6789::new_DateIntervalFormat(*(this as *mut allocator_DateIntervalFormat));
        allocator_6789::deallocate(&raw mut a, pointer_traits_4181::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_a244 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_001f::new_ListFormatter(*(this as *mut allocator_ListFormatter));
        allocator_001f::deallocate(&raw mut a, pointer_traits_55b4::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_Locale_ptr_4ded {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_938f::new_Locale(*(this as *mut allocator_Locale));
        allocator_938f::deallocate(&raw mut a, pointer_traits_be8a::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_9833 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_458f::new_SimpleDateFormat(*(this as *mut allocator_SimpleDateFormat));
        allocator_458f::deallocate(&raw mut a, pointer_traits_764a::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_8991 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_80f3::new___empty_state_i8(*(this as *mut allocator___empty_state_i8));
        allocator_80f3::deallocate(&raw mut a, pointer_traits_e409::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_vector_u8_ptr_2732 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_3e03::new_vector_u8(*(this as *mut allocator_vector_u8));
        allocator_3e03::deallocate(&raw mut a, pointer_traits_609c::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_Duration_ptr_5809 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_acff::new_Duration(*(this as *mut allocator_Duration));
        allocator_acff::deallocate(&raw mut a, pointer_traits_ecfe::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_Instant_ptr_822d {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_260d::new_Instant(*(this as *mut allocator_Instant));
        allocator_260d::deallocate(&raw mut a, pointer_traits_8ce5::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_PlainDate_ptr_93a6 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_72ba::new_PlainDate(*(this as *mut allocator_PlainDate));
        allocator_72ba::deallocate(&raw mut a, pointer_traits_2bcb::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_7b24 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_52fd::new_PlainDateTime(*(this as *mut allocator_PlainDateTime));
        allocator_52fd::deallocate(&raw mut a, pointer_traits_5db4::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_d801 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_3977::new_PlainMonthDay(*(this as *mut allocator_PlainMonthDay));
        allocator_3977::deallocate(&raw mut a, pointer_traits_c489::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_PlainTime_ptr_8013 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_2d08::new_PlainTime(*(this as *mut allocator_PlainTime));
        allocator_2d08::deallocate(&raw mut a, pointer_traits_bfd4::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_97fc {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_cd3d::new_PlainYearMonth(*(this as *mut allocator_PlainYearMonth));
        allocator_cd3d::deallocate(&raw mut a, pointer_traits_3365::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_2e3b {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_f3dd::new_ZonedDateTime(*(this as *mut allocator_ZonedDateTime));
        allocator_f3dd::deallocate(&raw mut a, pointer_traits_dd0c::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_91e1 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_3511::new_VirtualAddressSpacePageAllocator(
            *(this as *mut allocator_VirtualAddressSpacePageAllocator),
        );
        allocator_3511::deallocate(&raw mut a, pointer_traits_14c2::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_3e14 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_f19d::new_AsyncCompilationResolver(*(this as *mut allocator_AsyncCompilationResolver));
        allocator_f19d::deallocate(&raw mut a, pointer_traits_6ca1::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_BackingStore_ptr_3c1f {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_f2ee::new_BackingStore(*(this as *mut allocator_BackingStore));
        allocator_f2ee::deallocate(&raw mut a, pointer_traits_1e94::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_099a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_7189::new_CompilationStatistics(*(this as *mut allocator_CompilationStatistics));
        allocator_7189::deallocate(&raw mut a, pointer_traits_1116::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_Coverage_ptr_c6c3 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_0f39::new_Coverage(*(this as *mut allocator_Coverage));
        allocator_0f39::deallocate(&raw mut a, pointer_traits_6b14::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_f6b5 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_1af6::new_DisplayNamesInternal(*(this as *mut allocator_DisplayNamesInternal));
        allocator_1af6::deallocate(&raw mut a, pointer_traits_71f9::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_ac3c {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_218a::new_PluralRulesInternal(*(this as *mut allocator_PluralRulesInternal));
        allocator_218a::deallocate(&raw mut a, pointer_traits_2161::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_JSHeapBroker_ptr_856b {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_9f32::new_JSHeapBroker(*(this as *mut allocator_JSHeapBroker));
        allocator_9f32::deallocate(&raw mut a, pointer_traits_ca42::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_FastApiData_ptr_b585 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_1299::new_FastApiData(*(this as *mut allocator_FastApiData));
        allocator_1299::deallocate(&raw mut a, pointer_traits_2398::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_NativeModule_ptr_a4b4 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_8e02::new_NativeModule(*(this as *mut allocator_NativeModule));
        allocator_8e02::deallocate(&raw mut a, __Cr_pointer_traits_2739_52739::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_5c71 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_0a25::new_StreamingDecoder(*(this as *mut allocator_StreamingDecoder));
        allocator_0a25::deallocate(&raw mut a, pointer_traits_ae75::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_32eb {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_80f8::new_ad3d(*(this as *mut allocator_7d1e));
        allocator_80f8::deallocate(&raw mut a, pointer_traits_d783::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_3555 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_a000::new_7a36(*(this as *mut allocator_b6ea));
        allocator_a000::deallocate(&raw mut a, pointer_traits_1103::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_42e5 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_4172::new_77c6(*(this as *mut allocator_cf35));
        allocator_4172::deallocate(&raw mut a, pointer_traits_d494::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_001c {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_13a6::new_a121(*(this as *mut allocator_2f9c));
        allocator_13a6::deallocate(&raw mut a, pointer_traits_6fcb::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_c37f {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_a0d3::new_AsyncStackTrace(*(this as *mut allocator_AsyncStackTrace));
        allocator_a0d3::deallocate(&raw mut a, pointer_traits_2d60::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_ecfa {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_0c3e::new_InspectedContext(*(this as *mut allocator_InspectedContext));
        allocator_0c3e::deallocate(&raw mut a, pointer_traits_50bf::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_7016 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_6145::new_V8DebuggerScript(*(this as *mut allocator_V8DebuggerScript));
        allocator_6145::deallocate(&raw mut a, pointer_traits_0277::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_CancelToken_ptr_aa3d {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_fe69::new_CancelToken(*(this as *mut allocator_CancelToken));
        allocator_fe69::deallocate(&raw mut a, pointer_traits_767a::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_8da1 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_9e5e::new_V8InspectorSessionImpl(*(this as *mut allocator_V8InspectorSessionImpl));
        allocator_9e5e::deallocate(&raw mut a, pointer_traits_f7f2::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_d3b9 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_679e::new_V8StackTraceImpl(*(this as *mut allocator_V8StackTraceImpl));
        allocator_679e::deallocate(&raw mut a, pointer_traits_092c::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_bool_allocator_bool {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_bool_allocator_bool_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_bool_allocator_bool),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_bool_allocator_bool),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_bool_allocator_bool),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_bool_allocator_bool, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_bool_allocator_bool),
}

unsafe extern "C" fn __shared_ptr_emplace_bool_allocator_bool_VTABLE_0(
    p0: *mut __shared_ptr_emplace_bool_allocator_bool,
) {
    __shared_ptr_emplace_bool_allocator_bool::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_bool_allocator_bool_VTABLE_1(
    p0: *mut __shared_ptr_emplace_bool_allocator_bool,
) {
    __shared_ptr_emplace_bool_allocator_bool::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_bool_allocator_bool_VTABLE_2(
    p0: *mut __shared_ptr_emplace_bool_allocator_bool,
) {
    __shared_ptr_emplace_bool_allocator_bool::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_bool_allocator_bool_VTABLE_3(
    p0: *const __shared_ptr_emplace_bool_allocator_bool,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_bool_allocator_bool_VTABLE_4(
    p0: *mut __shared_ptr_emplace_bool_allocator_bool,
) {
    __shared_ptr_emplace_bool_allocator_bool::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_bool_allocator_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_dbc6 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 88],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_dbc6_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_dbc6),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_dbc6),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_dbc6),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_dbc6, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_dbc6),
}

unsafe extern "C" fn __shared_ptr_emplace_dbc6_VTABLE_0(p0: *mut __shared_ptr_emplace_dbc6) {
    __shared_ptr_emplace_dbc6::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_dbc6_VTABLE_1(p0: *mut __shared_ptr_emplace_dbc6) {
    __shared_ptr_emplace_dbc6::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_dbc6_VTABLE_2(p0: *mut __shared_ptr_emplace_dbc6) {
    __shared_ptr_emplace_dbc6::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_dbc6_VTABLE_3(
    p0: *const __shared_ptr_emplace_dbc6,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_dbc6_VTABLE_4(p0: *mut __shared_ptr_emplace_dbc6) {
    __shared_ptr_emplace_dbc6::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_dbc6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_d581 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 312],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_d581_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_d581),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_d581),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_d581),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_d581, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_d581),
}

unsafe extern "C" fn __shared_ptr_emplace_d581_VTABLE_0(p0: *mut __shared_ptr_emplace_d581) {
    __shared_ptr_emplace_d581::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_d581_VTABLE_1(p0: *mut __shared_ptr_emplace_d581) {
    __shared_ptr_emplace_d581::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_d581_VTABLE_2(p0: *mut __shared_ptr_emplace_d581) {
    __shared_ptr_emplace_d581::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_d581_VTABLE_3(
    p0: *const __shared_ptr_emplace_d581,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_d581_VTABLE_4(p0: *mut __shared_ptr_emplace_d581) {
    __shared_ptr_emplace_d581::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_d581 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_string_allocator_string {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_string_allocator_string_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_string_allocator_string),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_string_allocator_string),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_string_allocator_string),
    pub __get_deleter: unsafe extern "C" fn(
        *const __shared_ptr_emplace_string_allocator_string,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_string_allocator_string),
}

unsafe extern "C" fn __shared_ptr_emplace_string_allocator_string_VTABLE_0(
    p0: *mut __shared_ptr_emplace_string_allocator_string,
) {
    __shared_ptr_emplace_string_allocator_string::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_string_allocator_string_VTABLE_1(
    p0: *mut __shared_ptr_emplace_string_allocator_string,
) {
    __shared_ptr_emplace_string_allocator_string::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_string_allocator_string_VTABLE_2(
    p0: *mut __shared_ptr_emplace_string_allocator_string,
) {
    __shared_ptr_emplace_string_allocator_string::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_string_allocator_string_VTABLE_3(
    p0: *const __shared_ptr_emplace_string_allocator_string,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_string_allocator_string_VTABLE_4(
    p0: *mut __shared_ptr_emplace_string_allocator_string,
) {
    __shared_ptr_emplace_string_allocator_string::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_string_allocator_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_vector_u8_allocator_vector_u8 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_vector_u8_allocator_vector_u8_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_u8_allocator_vector_u8),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_u8_allocator_vector_u8),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_u8_allocator_vector_u8),
    pub __get_deleter: unsafe extern "C" fn(
        *const __shared_ptr_emplace_vector_u8_allocator_vector_u8,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_u8_allocator_vector_u8),
}

unsafe extern "C" fn __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_0(
    p0: *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8,
) {
    __shared_ptr_emplace_vector_u8_allocator_vector_u8::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_1(
    p0: *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8,
) {
    __shared_ptr_emplace_vector_u8_allocator_vector_u8::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_2(
    p0: *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8,
) {
    __shared_ptr_emplace_vector_u8_allocator_vector_u8::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_3(
    p0: *const __shared_ptr_emplace_vector_u8_allocator_vector_u8,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE_4(
    p0: *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8,
) {
    __shared_ptr_emplace_vector_u8_allocator_vector_u8::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_vector_u8_allocator_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_vector_Chunk_ad4f {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_vector_Chunk_ad4f_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_ad4f),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_ad4f),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_ad4f),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_vector_Chunk_ad4f, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_ad4f),
}

unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_0(p0: *mut __shared_ptr_emplace_vector_Chunk_ad4f) {
    __shared_ptr_emplace_vector_Chunk_ad4f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_1(p0: *mut __shared_ptr_emplace_vector_Chunk_ad4f) {
    __shared_ptr_emplace_vector_Chunk_ad4f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_2(p0: *mut __shared_ptr_emplace_vector_Chunk_ad4f) {
    __shared_ptr_emplace_vector_Chunk_ad4f::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_3(
    p0: *const __shared_ptr_emplace_vector_Chunk_ad4f,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE_4(p0: *mut __shared_ptr_emplace_vector_Chunk_ad4f) {
    __shared_ptr_emplace_vector_Chunk_ad4f::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_vector_Chunk_ad4f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_vector_Chunk_26cb {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_vector_Chunk_26cb_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_26cb),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_26cb),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_26cb),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_vector_Chunk_26cb, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_26cb),
}

unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_0(p0: *mut __shared_ptr_emplace_vector_Chunk_26cb) {
    __shared_ptr_emplace_vector_Chunk_26cb::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_1(p0: *mut __shared_ptr_emplace_vector_Chunk_26cb) {
    __shared_ptr_emplace_vector_Chunk_26cb::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_2(p0: *mut __shared_ptr_emplace_vector_Chunk_26cb) {
    __shared_ptr_emplace_vector_Chunk_26cb::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_3(
    p0: *const __shared_ptr_emplace_vector_Chunk_26cb,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_26cb_VTABLE_4(p0: *mut __shared_ptr_emplace_vector_Chunk_26cb) {
    __shared_ptr_emplace_vector_Chunk_26cb::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_vector_Chunk_26cb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_vector_Chunk_fc5d {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_vector_Chunk_fc5d_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_fc5d),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_fc5d),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_fc5d),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_vector_Chunk_fc5d, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_fc5d),
}

unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_0(p0: *mut __shared_ptr_emplace_vector_Chunk_fc5d) {
    __shared_ptr_emplace_vector_Chunk_fc5d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_1(p0: *mut __shared_ptr_emplace_vector_Chunk_fc5d) {
    __shared_ptr_emplace_vector_Chunk_fc5d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_2(p0: *mut __shared_ptr_emplace_vector_Chunk_fc5d) {
    __shared_ptr_emplace_vector_Chunk_fc5d::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_3(
    p0: *const __shared_ptr_emplace_vector_Chunk_fc5d,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE_4(p0: *mut __shared_ptr_emplace_vector_Chunk_fc5d) {
    __shared_ptr_emplace_vector_Chunk_fc5d::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_vector_Chunk_fc5d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_vector_Chunk_bdc7 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_vector_Chunk_bdc7_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_bdc7),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_bdc7),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_bdc7),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_vector_Chunk_bdc7, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_vector_Chunk_bdc7),
}

unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_0(p0: *mut __shared_ptr_emplace_vector_Chunk_bdc7) {
    __shared_ptr_emplace_vector_Chunk_bdc7::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_1(p0: *mut __shared_ptr_emplace_vector_Chunk_bdc7) {
    __shared_ptr_emplace_vector_Chunk_bdc7::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_2(p0: *mut __shared_ptr_emplace_vector_Chunk_bdc7) {
    __shared_ptr_emplace_vector_Chunk_bdc7::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_3(
    p0: *const __shared_ptr_emplace_vector_Chunk_bdc7,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE_4(p0: *mut __shared_ptr_emplace_vector_Chunk_bdc7) {
    __shared_ptr_emplace_vector_Chunk_bdc7::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_vector_Chunk_bdc7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_Global_Value_b758 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_Global_Value_b758_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_Global_Value_b758),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_Global_Value_b758),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_Global_Value_b758),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_Global_Value_b758, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_Global_Value_b758),
}

unsafe extern "C" fn __shared_ptr_emplace_Global_Value_b758_VTABLE_0(p0: *mut __shared_ptr_emplace_Global_Value_b758) {
    __shared_ptr_emplace_Global_Value_b758::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Global_Value_b758_VTABLE_1(p0: *mut __shared_ptr_emplace_Global_Value_b758) {
    __shared_ptr_emplace_Global_Value_b758::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_Global_Value_b758_VTABLE_2(p0: *mut __shared_ptr_emplace_Global_Value_b758) {
    __shared_ptr_emplace_Global_Value_b758::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Global_Value_b758_VTABLE_3(
    p0: *const __shared_ptr_emplace_Global_Value_b758,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_Global_Value_b758_VTABLE_4(p0: *mut __shared_ptr_emplace_Global_Value_b758) {
    __shared_ptr_emplace_Global_Value_b758::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_Global_Value_b758 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_Resolver_allocator_Resolver {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_Resolver_allocator_Resolver_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_Resolver_allocator_Resolver),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_Resolver_allocator_Resolver),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_Resolver_allocator_Resolver),
    pub __get_deleter: unsafe extern "C" fn(
        *const __shared_ptr_emplace_Resolver_allocator_Resolver,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_Resolver_allocator_Resolver),
}

unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_0(
    p0: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
) {
    __shared_ptr_emplace_Resolver_allocator_Resolver::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_1(
    p0: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
) {
    __shared_ptr_emplace_Resolver_allocator_Resolver::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_2(
    p0: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
) {
    __shared_ptr_emplace_Resolver_allocator_Resolver::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_3(
    p0: *const __shared_ptr_emplace_Resolver_allocator_Resolver,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_4(
    p0: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
) {
    __shared_ptr_emplace_Resolver_allocator_Resolver::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_Resolver_allocator_Resolver_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_Resolver_allocator_Resolver_vtable {
        destroy: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_0,
        delete: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_Resolver_allocator_Resolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_WasmStreaming_68c6 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_WasmStreaming_68c6_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_WasmStreaming_68c6),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_WasmStreaming_68c6),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_WasmStreaming_68c6),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_WasmStreaming_68c6, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_WasmStreaming_68c6),
}

unsafe extern "C" fn __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_0(
    p0: *mut __shared_ptr_emplace_WasmStreaming_68c6,
) {
    __shared_ptr_emplace_WasmStreaming_68c6::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_1(
    p0: *mut __shared_ptr_emplace_WasmStreaming_68c6,
) {
    __shared_ptr_emplace_WasmStreaming_68c6::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_2(
    p0: *mut __shared_ptr_emplace_WasmStreaming_68c6,
) {
    __shared_ptr_emplace_WasmStreaming_68c6::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_3(
    p0: *const __shared_ptr_emplace_WasmStreaming_68c6,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_WasmStreaming_68c6_VTABLE_4(
    p0: *mut __shared_ptr_emplace_WasmStreaming_68c6,
) {
    __shared_ptr_emplace_WasmStreaming_68c6::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_WasmStreaming_68c6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_19cc {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_19cc_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_19cc),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_19cc),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_19cc),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_19cc, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_19cc),
}

unsafe extern "C" fn __shared_ptr_emplace_19cc_VTABLE_0(p0: *mut __shared_ptr_emplace_19cc) {
    __shared_ptr_emplace_19cc::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_19cc_VTABLE_1(p0: *mut __shared_ptr_emplace_19cc) {
    __shared_ptr_emplace_19cc::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_19cc_VTABLE_2(p0: *mut __shared_ptr_emplace_19cc) {
    __shared_ptr_emplace_19cc::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_19cc_VTABLE_3(
    p0: *const __shared_ptr_emplace_19cc,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_19cc_VTABLE_4(p0: *mut __shared_ptr_emplace_19cc) {
    __shared_ptr_emplace_19cc::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_19cc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_8159 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_8159_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_8159),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_8159),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_8159),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_8159, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_8159),
}

unsafe extern "C" fn __shared_ptr_emplace_8159_VTABLE_0(p0: *mut __shared_ptr_emplace_8159) {
    __shared_ptr_emplace_8159::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_8159_VTABLE_1(p0: *mut __shared_ptr_emplace_8159) {
    __shared_ptr_emplace_8159::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_8159_VTABLE_2(p0: *mut __shared_ptr_emplace_8159) {
    __shared_ptr_emplace_8159::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_8159_VTABLE_3(
    p0: *const __shared_ptr_emplace_8159,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_8159_VTABLE_4(p0: *mut __shared_ptr_emplace_8159) {
    __shared_ptr_emplace_8159::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_8159 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_c0e1 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 48],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_c0e1_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_c0e1),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_c0e1),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_c0e1),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_c0e1, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_c0e1),
}

unsafe extern "C" fn __shared_ptr_emplace_c0e1_VTABLE_0(p0: *mut __shared_ptr_emplace_c0e1) {
    __shared_ptr_emplace_c0e1::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_c0e1_VTABLE_1(p0: *mut __shared_ptr_emplace_c0e1) {
    __shared_ptr_emplace_c0e1::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_c0e1_VTABLE_2(p0: *mut __shared_ptr_emplace_c0e1) {
    __shared_ptr_emplace_c0e1::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_c0e1_VTABLE_3(
    p0: *const __shared_ptr_emplace_c0e1,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_c0e1_VTABLE_4(p0: *mut __shared_ptr_emplace_c0e1) {
    __shared_ptr_emplace_c0e1::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_c0e1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_35ca {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 48],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_35ca_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_35ca),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_35ca),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_35ca),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_35ca, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_35ca),
}

unsafe extern "C" fn __shared_ptr_emplace_35ca_VTABLE_0(p0: *mut __shared_ptr_emplace_35ca) {
    __shared_ptr_emplace_35ca::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_35ca_VTABLE_1(p0: *mut __shared_ptr_emplace_35ca) {
    __shared_ptr_emplace_35ca::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_35ca_VTABLE_2(p0: *mut __shared_ptr_emplace_35ca) {
    __shared_ptr_emplace_35ca::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_35ca_VTABLE_3(
    p0: *const __shared_ptr_emplace_35ca,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_35ca_VTABLE_4(p0: *mut __shared_ptr_emplace_35ca) {
    __shared_ptr_emplace_35ca::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_35ca {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_8f17 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_8f17_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_8f17),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_8f17),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_8f17),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_8f17, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_8f17),
}

unsafe extern "C" fn __shared_ptr_emplace_8f17_VTABLE_0(p0: *mut __shared_ptr_emplace_8f17) {
    __shared_ptr_emplace_8f17::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_8f17_VTABLE_1(p0: *mut __shared_ptr_emplace_8f17) {
    __shared_ptr_emplace_8f17::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_8f17_VTABLE_2(p0: *mut __shared_ptr_emplace_8f17) {
    __shared_ptr_emplace_8f17::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_8f17_VTABLE_3(
    p0: *const __shared_ptr_emplace_8f17,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_8f17_VTABLE_4(p0: *mut __shared_ptr_emplace_8f17) {
    __shared_ptr_emplace_8f17::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_8f17 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_00d4 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_00d4_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_00d4),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_00d4),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_00d4),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_00d4, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_00d4),
}

unsafe extern "C" fn __shared_ptr_emplace_00d4_VTABLE_0(p0: *mut __shared_ptr_emplace_00d4) {
    __shared_ptr_emplace_00d4::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_00d4_VTABLE_1(p0: *mut __shared_ptr_emplace_00d4) {
    __shared_ptr_emplace_00d4::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_00d4_VTABLE_2(p0: *mut __shared_ptr_emplace_00d4) {
    __shared_ptr_emplace_00d4::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_00d4_VTABLE_3(
    p0: *const __shared_ptr_emplace_00d4,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_00d4_VTABLE_4(p0: *mut __shared_ptr_emplace_00d4) {
    __shared_ptr_emplace_00d4::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_00d4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_Counters_allocator_Counters {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8944],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_Counters_allocator_Counters_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_Counters_allocator_Counters),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_Counters_allocator_Counters),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_Counters_allocator_Counters),
    pub __get_deleter: unsafe extern "C" fn(
        *const __shared_ptr_emplace_Counters_allocator_Counters,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_Counters_allocator_Counters),
}

unsafe extern "C" fn __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_0(
    p0: *mut __shared_ptr_emplace_Counters_allocator_Counters,
) {
    __shared_ptr_emplace_Counters_allocator_Counters::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_1(
    p0: *mut __shared_ptr_emplace_Counters_allocator_Counters,
) {
    __shared_ptr_emplace_Counters_allocator_Counters::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_2(
    p0: *mut __shared_ptr_emplace_Counters_allocator_Counters,
) {
    __shared_ptr_emplace_Counters_allocator_Counters::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_3(
    p0: *const __shared_ptr_emplace_Counters_allocator_Counters,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_Counters_allocator_Counters_VTABLE_4(
    p0: *mut __shared_ptr_emplace_Counters_allocator_Counters,
) {
    __shared_ptr_emplace_Counters_allocator_Counters::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_Counters_allocator_Counters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_05e3 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_05e3_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_05e3),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_05e3),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_05e3),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_05e3, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_05e3),
}

unsafe extern "C" fn __shared_ptr_emplace_05e3_VTABLE_0(p0: *mut __shared_ptr_emplace_05e3) {
    __shared_ptr_emplace_05e3::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_05e3_VTABLE_1(p0: *mut __shared_ptr_emplace_05e3) {
    __shared_ptr_emplace_05e3::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_05e3_VTABLE_2(p0: *mut __shared_ptr_emplace_05e3) {
    __shared_ptr_emplace_05e3::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_05e3_VTABLE_3(
    p0: *const __shared_ptr_emplace_05e3,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_05e3_VTABLE_4(p0: *mut __shared_ptr_emplace_05e3) {
    __shared_ptr_emplace_05e3::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_05e3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_0df9 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_0df9_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_0df9),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_0df9),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_0df9),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_0df9, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_0df9),
}

unsafe extern "C" fn __shared_ptr_emplace_0df9_VTABLE_0(p0: *mut __shared_ptr_emplace_0df9) {
    __shared_ptr_emplace_0df9::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_0df9_VTABLE_1(p0: *mut __shared_ptr_emplace_0df9) {
    __shared_ptr_emplace_0df9::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_0df9_VTABLE_2(p0: *mut __shared_ptr_emplace_0df9) {
    __shared_ptr_emplace_0df9::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_0df9_VTABLE_3(
    p0: *const __shared_ptr_emplace_0df9,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_0df9_VTABLE_4(p0: *mut __shared_ptr_emplace_0df9) {
    __shared_ptr_emplace_0df9::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_0df9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_52b4 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_52b4_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_52b4),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_52b4),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_52b4),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_52b4, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_52b4),
}

unsafe extern "C" fn __shared_ptr_emplace_52b4_VTABLE_0(p0: *mut __shared_ptr_emplace_52b4) {
    __shared_ptr_emplace_52b4::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_52b4_VTABLE_1(p0: *mut __shared_ptr_emplace_52b4) {
    __shared_ptr_emplace_52b4::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_52b4_VTABLE_2(p0: *mut __shared_ptr_emplace_52b4) {
    __shared_ptr_emplace_52b4::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_52b4_VTABLE_3(
    p0: *const __shared_ptr_emplace_52b4,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_52b4_VTABLE_4(p0: *mut __shared_ptr_emplace_52b4) {
    __shared_ptr_emplace_52b4::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_52b4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_3dd8 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_3dd8_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_3dd8),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_3dd8),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_3dd8),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_3dd8, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_3dd8),
}

unsafe extern "C" fn __shared_ptr_emplace_3dd8_VTABLE_0(p0: *mut __shared_ptr_emplace_3dd8) {
    __shared_ptr_emplace_3dd8::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_3dd8_VTABLE_1(p0: *mut __shared_ptr_emplace_3dd8) {
    __shared_ptr_emplace_3dd8::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_3dd8_VTABLE_2(p0: *mut __shared_ptr_emplace_3dd8) {
    __shared_ptr_emplace_3dd8::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_3dd8_VTABLE_3(
    p0: *const __shared_ptr_emplace_3dd8,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_3dd8_VTABLE_4(p0: *mut __shared_ptr_emplace_3dd8) {
    __shared_ptr_emplace_3dd8::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_3dd8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OsrHelper_allocator_OsrHelper {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper),
    pub __get_deleter: unsafe extern "C" fn(
        *const __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper),
}

unsafe extern "C" fn __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_0(
    p0: *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
) {
    __shared_ptr_emplace_OsrHelper_allocator_OsrHelper::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_1(
    p0: *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
) {
    __shared_ptr_emplace_OsrHelper_allocator_OsrHelper::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_2(
    p0: *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
) {
    __shared_ptr_emplace_OsrHelper_allocator_OsrHelper::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_3(
    p0: *const __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE_4(
    p0: *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
) {
    __shared_ptr_emplace_OsrHelper_allocator_OsrHelper::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_OsrHelper_allocator_OsrHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_Recorder_allocator_Recorder {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 104],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_Recorder_allocator_Recorder_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_Recorder_allocator_Recorder),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_Recorder_allocator_Recorder),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_Recorder_allocator_Recorder),
    pub __get_deleter: unsafe extern "C" fn(
        *const __shared_ptr_emplace_Recorder_allocator_Recorder,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_Recorder_allocator_Recorder),
}

unsafe extern "C" fn __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_0(
    p0: *mut __shared_ptr_emplace_Recorder_allocator_Recorder,
) {
    __shared_ptr_emplace_Recorder_allocator_Recorder::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_1(
    p0: *mut __shared_ptr_emplace_Recorder_allocator_Recorder,
) {
    __shared_ptr_emplace_Recorder_allocator_Recorder::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_2(
    p0: *mut __shared_ptr_emplace_Recorder_allocator_Recorder,
) {
    __shared_ptr_emplace_Recorder_allocator_Recorder::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_3(
    p0: *const __shared_ptr_emplace_Recorder_allocator_Recorder,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE_4(
    p0: *mut __shared_ptr_emplace_Recorder_allocator_Recorder,
) {
    __shared_ptr_emplace_Recorder_allocator_Recorder::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_Recorder_allocator_Recorder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_3784 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_3784_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_3784),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_3784),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_3784),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_3784, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_3784),
}

unsafe extern "C" fn __shared_ptr_emplace_3784_VTABLE_0(p0: *mut __shared_ptr_emplace_3784) {
    __shared_ptr_emplace_3784::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_3784_VTABLE_1(p0: *mut __shared_ptr_emplace_3784) {
    __shared_ptr_emplace_3784::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_3784_VTABLE_2(p0: *mut __shared_ptr_emplace_3784) {
    __shared_ptr_emplace_3784::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_3784_VTABLE_3(
    p0: *const __shared_ptr_emplace_3784,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_3784_VTABLE_4(p0: *mut __shared_ptr_emplace_3784) {
    __shared_ptr_emplace_3784::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_3784 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_SectionBuffer_f433 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_SectionBuffer_f433_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_SectionBuffer_f433),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_SectionBuffer_f433),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_SectionBuffer_f433),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_SectionBuffer_f433, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_SectionBuffer_f433),
}

unsafe extern "C" fn __shared_ptr_emplace_SectionBuffer_f433_VTABLE_0(
    p0: *mut __shared_ptr_emplace_SectionBuffer_f433,
) {
    __shared_ptr_emplace_SectionBuffer_f433::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_SectionBuffer_f433_VTABLE_1(
    p0: *mut __shared_ptr_emplace_SectionBuffer_f433,
) {
    __shared_ptr_emplace_SectionBuffer_f433::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_SectionBuffer_f433_VTABLE_2(
    p0: *mut __shared_ptr_emplace_SectionBuffer_f433,
) {
    __shared_ptr_emplace_SectionBuffer_f433::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_SectionBuffer_f433_VTABLE_3(
    p0: *const __shared_ptr_emplace_SectionBuffer_f433,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_SectionBuffer_f433_VTABLE_4(
    p0: *mut __shared_ptr_emplace_SectionBuffer_f433,
) {
    __shared_ptr_emplace_SectionBuffer_f433::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_SectionBuffer_f433 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_WasmModule_allocator_WasmModule {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 824],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_WasmModule_allocator_WasmModule_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_WasmModule_allocator_WasmModule),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_WasmModule_allocator_WasmModule),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_WasmModule_allocator_WasmModule),
    pub __get_deleter: unsafe extern "C" fn(
        *const __shared_ptr_emplace_WasmModule_allocator_WasmModule,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_WasmModule_allocator_WasmModule),
}

unsafe extern "C" fn __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_0(
    p0: *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule,
) {
    __shared_ptr_emplace_WasmModule_allocator_WasmModule::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_1(
    p0: *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule,
) {
    __shared_ptr_emplace_WasmModule_allocator_WasmModule::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_2(
    p0: *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule,
) {
    __shared_ptr_emplace_WasmModule_allocator_WasmModule::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_3(
    p0: *const __shared_ptr_emplace_WasmModule_allocator_WasmModule,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE_4(
    p0: *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule,
) {
    __shared_ptr_emplace_WasmModule_allocator_WasmModule::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_WasmModule_allocator_WasmModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_65ea {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_65ea_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_65ea),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_65ea),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_65ea),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_65ea, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_65ea),
}

unsafe extern "C" fn __shared_ptr_emplace_65ea_VTABLE_0(p0: *mut __shared_ptr_emplace_65ea) {
    __shared_ptr_emplace_65ea::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_65ea_VTABLE_1(p0: *mut __shared_ptr_emplace_65ea) {
    __shared_ptr_emplace_65ea::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_65ea_VTABLE_2(p0: *mut __shared_ptr_emplace_65ea) {
    __shared_ptr_emplace_65ea::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_65ea_VTABLE_3(
    p0: *const __shared_ptr_emplace_65ea,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_65ea_VTABLE_4(p0: *mut __shared_ptr_emplace_65ea) {
    __shared_ptr_emplace_65ea::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_65ea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_9d0a {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_9d0a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_9d0a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_9d0a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_9d0a),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_9d0a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_9d0a),
}

unsafe extern "C" fn __shared_ptr_emplace_9d0a_VTABLE_0(p0: *mut __shared_ptr_emplace_9d0a) {
    __shared_ptr_emplace_9d0a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_9d0a_VTABLE_1(p0: *mut __shared_ptr_emplace_9d0a) {
    __shared_ptr_emplace_9d0a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_9d0a_VTABLE_2(p0: *mut __shared_ptr_emplace_9d0a) {
    __shared_ptr_emplace_9d0a::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_9d0a_VTABLE_3(
    p0: *const __shared_ptr_emplace_9d0a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_9d0a_VTABLE_4(p0: *mut __shared_ptr_emplace_9d0a) {
    __shared_ptr_emplace_9d0a::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_9d0a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_ecb4 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 184],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_ecb4_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_ecb4),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_ecb4),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_ecb4),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_ecb4, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_ecb4),
}

unsafe extern "C" fn __shared_ptr_emplace_ecb4_VTABLE_0(p0: *mut __shared_ptr_emplace_ecb4) {
    __shared_ptr_emplace_ecb4::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ecb4_VTABLE_1(p0: *mut __shared_ptr_emplace_ecb4) {
    __shared_ptr_emplace_ecb4::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_ecb4_VTABLE_2(p0: *mut __shared_ptr_emplace_ecb4) {
    __shared_ptr_emplace_ecb4::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ecb4_VTABLE_3(
    p0: *const __shared_ptr_emplace_ecb4,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_ecb4_VTABLE_4(p0: *mut __shared_ptr_emplace_ecb4) {
    __shared_ptr_emplace_ecb4::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_ecb4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_DefaultJobState_f6ca {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 104],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_DefaultJobState_f6ca_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_DefaultJobState_f6ca),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_DefaultJobState_f6ca),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_DefaultJobState_f6ca),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_DefaultJobState_f6ca, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_DefaultJobState_f6ca),
}

unsafe extern "C" fn __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_0(
    p0: *mut __shared_ptr_emplace_DefaultJobState_f6ca,
) {
    __shared_ptr_emplace_DefaultJobState_f6ca::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_1(
    p0: *mut __shared_ptr_emplace_DefaultJobState_f6ca,
) {
    __shared_ptr_emplace_DefaultJobState_f6ca::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_2(
    p0: *mut __shared_ptr_emplace_DefaultJobState_f6ca,
) {
    __shared_ptr_emplace_DefaultJobState_f6ca::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_3(
    p0: *const __shared_ptr_emplace_DefaultJobState_f6ca,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE_4(
    p0: *mut __shared_ptr_emplace_DefaultJobState_f6ca,
) {
    __shared_ptr_emplace_DefaultJobState_f6ca::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_DefaultJobState_f6ca {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_2614 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 216],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_2614_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_2614),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_2614),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_2614),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_2614, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_2614),
}

unsafe extern "C" fn __shared_ptr_emplace_2614_VTABLE_0(p0: *mut __shared_ptr_emplace_2614) {
    __shared_ptr_emplace_2614::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_2614_VTABLE_1(p0: *mut __shared_ptr_emplace_2614) {
    __shared_ptr_emplace_2614::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_2614_VTABLE_2(p0: *mut __shared_ptr_emplace_2614) {
    __shared_ptr_emplace_2614::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_2614_VTABLE_3(
    p0: *const __shared_ptr_emplace_2614,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_2614_VTABLE_4(p0: *mut __shared_ptr_emplace_2614) {
    __shared_ptr_emplace_2614::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_2614 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_InjectedScript_02af {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 208],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_InjectedScript_02af_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_InjectedScript_02af),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_InjectedScript_02af),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_InjectedScript_02af),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_InjectedScript_02af, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_InjectedScript_02af),
}

unsafe extern "C" fn __shared_ptr_emplace_InjectedScript_02af_VTABLE_0(
    p0: *mut __shared_ptr_emplace_InjectedScript_02af,
) {
    __shared_ptr_emplace_InjectedScript_02af::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_InjectedScript_02af_VTABLE_1(
    p0: *mut __shared_ptr_emplace_InjectedScript_02af,
) {
    __shared_ptr_emplace_InjectedScript_02af::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_InjectedScript_02af_VTABLE_2(
    p0: *mut __shared_ptr_emplace_InjectedScript_02af,
) {
    __shared_ptr_emplace_InjectedScript_02af::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_InjectedScript_02af_VTABLE_3(
    p0: *const __shared_ptr_emplace_InjectedScript_02af,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_InjectedScript_02af_VTABLE_4(
    p0: *mut __shared_ptr_emplace_InjectedScript_02af,
) {
    __shared_ptr_emplace_InjectedScript_02af::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_InjectedScript_02af {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_StackFrame_allocator_StackFrame {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 88],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_StackFrame_allocator_StackFrame_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_StackFrame_allocator_StackFrame),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_StackFrame_allocator_StackFrame),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_StackFrame_allocator_StackFrame),
    pub __get_deleter: unsafe extern "C" fn(
        *const __shared_ptr_emplace_StackFrame_allocator_StackFrame,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_StackFrame_allocator_StackFrame),
}

unsafe extern "C" fn __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_0(
    p0: *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame,
) {
    __shared_ptr_emplace_StackFrame_allocator_StackFrame::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_1(
    p0: *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame,
) {
    __shared_ptr_emplace_StackFrame_allocator_StackFrame::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_2(
    p0: *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame,
) {
    __shared_ptr_emplace_StackFrame_allocator_StackFrame::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_3(
    p0: *const __shared_ptr_emplace_StackFrame_allocator_StackFrame,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_StackFrame_allocator_StackFrame_VTABLE_4(
    p0: *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame,
) {
    __shared_ptr_emplace_StackFrame_allocator_StackFrame::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_StackFrame_allocator_StackFrame {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_6989 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_6989_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_6989),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_6989),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_6989),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_6989, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_6989),
}

unsafe extern "C" fn __shared_ptr_emplace_6989_VTABLE_0(p0: *mut __shared_ptr_emplace_6989) {
    __shared_ptr_emplace_6989::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_6989_VTABLE_1(p0: *mut __shared_ptr_emplace_6989) {
    __shared_ptr_emplace_6989::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_6989_VTABLE_2(p0: *mut __shared_ptr_emplace_6989) {
    __shared_ptr_emplace_6989::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_6989_VTABLE_3(
    p0: *const __shared_ptr_emplace_6989,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_6989_VTABLE_4(p0: *mut __shared_ptr_emplace_6989) {
    __shared_ptr_emplace_6989::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_6989 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_AsyncCallbacks_4194 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_AsyncCallbacks_4194_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_AsyncCallbacks_4194),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_AsyncCallbacks_4194),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_AsyncCallbacks_4194),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_AsyncCallbacks_4194, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_AsyncCallbacks_4194),
}

unsafe extern "C" fn __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_0(
    p0: *mut __shared_ptr_emplace_AsyncCallbacks_4194,
) {
    __shared_ptr_emplace_AsyncCallbacks_4194::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_1(
    p0: *mut __shared_ptr_emplace_AsyncCallbacks_4194,
) {
    __shared_ptr_emplace_AsyncCallbacks_4194::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_2(
    p0: *mut __shared_ptr_emplace_AsyncCallbacks_4194,
) {
    __shared_ptr_emplace_AsyncCallbacks_4194::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_3(
    p0: *const __shared_ptr_emplace_AsyncCallbacks_4194,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE_4(
    p0: *mut __shared_ptr_emplace_AsyncCallbacks_4194,
) {
    __shared_ptr_emplace_AsyncCallbacks_4194::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_AsyncCallbacks_4194 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

impl __shared_ptr_emplace_bool_allocator_bool {
    #[inline]
    pub unsafe fn ctor_bool(this: *mut Self, __a: allocator_bool, __args: bool) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_bool_allocator_bool_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_bool::construct_bool_bool_0(
            *(this as *mut allocator_bool),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_dbc6 {
    #[inline]
    pub unsafe fn ctor_Locale_ref_f3d6(
        this: *mut Self,
        __a: allocator_RelativeDateTimeFormatter,
        __args: *mut Locale,
        __args_3: *mut NumberFormat,
        __args_4: UDateRelativeDateTimeFormatterStyle,
        __args_5: UDisplayContext,
        __args_6: *mut UErrorCode,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_dbc6_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_29e5::construct_abeb(
            *(this as *mut allocator_RelativeDateTimeFormatter),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
            __args_6,
        );
    }
}

impl __shared_ptr_emplace_d581 {
    #[inline]
    pub unsafe fn ctor_LocalizedNumberFormatter_ref(
        this: *mut Self,
        __a: allocator_LocalizedNumberFormatter,
        __args: *mut LocalizedNumberFormatter,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_d581_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_3490::construct_9fa1(
            *(this as *mut allocator_LocalizedNumberFormatter),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_string_allocator_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_string) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_string_allocator_string_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_string::__Cr_construct_string_0_allocator_string_ref_string_ptr_361_0a9d0(
            *(this as *mut allocator_string),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_vector_u8_allocator_vector_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_vector_u8) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_vector_u8::construct_vector_u8_0(
            *(this as *mut allocator_vector_u8),
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_5222(
        this: *mut Self,
        __a: allocator_vector_u8,
        __args: __wrap_iter_const_u8_ptr,
        __args_3: __wrap_iter_const_u8_ptr,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_vector_u8::construct_vector_u8_8572(
            *(this as *mut allocator_vector_u8),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_u8(this: *mut Self, __a: allocator_vector_u8, __args: *mut vector_u8) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_vector_u8_allocator_vector_u8_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_vector_u8::construct_vector_u8_vector_u8_0(
            *(this as *mut allocator_vector_u8),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_vector_Chunk_ad4f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: __Cr_allocator_vector_Chunk_e4b84) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_vector_Chunk_ad4f_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_vector_Chunk_9f0cd::construct_vector_Chunk_0(
            *(this as *mut __Cr_allocator_vector_Chunk_e4b84),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_vector_Chunk_26cb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: __Cr_allocator_vector_Chunk_bdeb4) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_vector_Chunk_26cb_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_vector_Chunk_34b2a::construct_vector_Chunk_0(
            *(this as *mut __Cr_allocator_vector_Chunk_bdeb4),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_vector_Chunk_fc5d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: __Cr_allocator_vector_Chunk_e5662) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_vector_Chunk_fc5d_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_vector_Chunk_2ac82::construct_vector_Chunk_0(
            *(this as *mut __Cr_allocator_vector_Chunk_e5662),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_vector_Chunk_bdc7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: __Cr_allocator_vector_Chunk_e244d) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_vector_Chunk_bdc7_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_vector_Chunk_bcc7d::construct_vector_Chunk_0(
            *(this as *mut __Cr_allocator_vector_Chunk_e244d),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_Global_Value_b758 {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_Local_Value_ref(
        this: *mut Self,
        __a: allocator_Global_Value,
        __args: *mut Isolate,
        __args_3: Local_Value,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_Global_Value_b758_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_Global_Value::construct_Global_Value_3e5b(
            *(this as *mut allocator_Global_Value),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_Resolver_allocator_Resolver {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_Resolver) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_Resolver_allocator_Resolver_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_Resolver::construct_Resolver_0(
            *(this as *mut allocator_Resolver),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_WasmStreaming_68c6 {
    #[inline]
    pub unsafe fn ctor_unique_ptr_WasmStreamingImpl(
        this: *mut Self,
        __a: allocator_WasmStreaming,
        __args: *mut unique_ptr_WasmStreamingImpl,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_WasmStreaming_68c6_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_WasmStreaming::construct_WasmStreaming_ce6b(
            *(this as *mut allocator_WasmStreaming),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_19cc {
    #[inline]
    pub unsafe fn ctor_UniqueArray_const_u8(
        this: *mut Self,
        __a: allocator_UniqueArray_const_u8,
        __args: *mut UniqueArray_const_u8,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_19cc_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_UniqueArray_const_u8::construct_b298(
            *(this as *mut allocator_UniqueArray_const_u8),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_8159 {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_9aee(
        this: *mut Self,
        __a: allocator_AsyncCompilationResolver,
        __args: *mut Isolate,
        __args_3: Local_Context,
        __args_4: Local_Resolver,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_8159_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_ce1a::construct_f2c7(
            *(this as *mut allocator_AsyncCompilationResolver),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl __shared_ptr_emplace_c0e1 {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_376c(
        this: *mut Self,
        __a: allocator_c661,
        __args: *mut Isolate,
        __args_3: Local_Context,
        __args_4: Local_Resolver,
        __args_5: Local_Value,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_c0e1_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_ffcc::construct_2b5b(
            *(this as *mut allocator_c661),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }
}

impl __shared_ptr_emplace_35ca {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_CodeCacheForTesting) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_35ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_CodeCacheForTesting::construct_CodeCacheForTesting_0(
            *(this as *mut allocator_CodeCacheForTesting),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_8f17 {
    #[inline]
    pub unsafe fn ctor_Platform_ptr_ref(this: *mut Self, __a: allocator_CppgcPlatformAdapter, __args: *mut Platform) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_8f17_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_CppgcPlatformAdapter::construct_782f(
            *(this as *mut allocator_CppgcPlatformAdapter),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_00d4 {
    #[inline]
    pub unsafe fn ctor_Sandbox_ptr(this: *mut Self, __a: allocator_DefaultInSandboxAllocator, __args: *mut Sandbox) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_00d4_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_57bf::construct_1d83(
            *(this as *mut allocator_DefaultInSandboxAllocator),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_Counters_allocator_Counters {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr(
        this: *mut Self,
        __a: allocator_Counters,
        __args: *mut crate::src::execution::isolate::Isolate,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_Counters_allocator_Counters_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_Counters::construct_Counters_Isolate_ptr_0(
            *(this as *mut allocator_Counters),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_05e3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_FutexManagedObjectWaitList) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_05e3_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_e37a::construct_FutexManagedObjectWaitList_0(
            *(this as *mut allocator_FutexManagedObjectWaitList),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_0df9 {
    #[inline]
    pub unsafe fn ctor_unique_ptr_BreakIterator(
        this: *mut Self,
        __a: allocator_IcuBreakIteratorWithText,
        __args: *mut unique_ptr_BreakIterator,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_0df9_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_ced5::construct_d651(
            *(this as *mut allocator_IcuBreakIteratorWithText),
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_1e1b(
        this: *mut Self,
        __a: allocator_IcuBreakIteratorWithText,
        __args: *mut crate::src::execution::isolate::Isolate,
        __args_3: *mut unique_ptr_BreakIterator,
        __args_4: *mut DirectHandle_String_,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_0df9_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_ced5::construct_c6d1(
            *(this as *mut allocator_IcuBreakIteratorWithText),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl __shared_ptr_emplace_52b4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_OperationsBarrier) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_52b4_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_OperationsBarrier::construct_OperationsBarrier_0(
            *(this as *mut allocator_OperationsBarrier),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_3dd8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_WasmDispatchTableData) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_3dd8_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_WasmDispatchTableData::construct_WasmDispatchTableData_0(
            *(this as *mut allocator_WasmDispatchTableData),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_OsrHelper_allocator_OsrHelper {
    #[inline]
    pub unsafe fn ctor_OptimizedCompilationInfo_ptr(
        this: *mut Self,
        __a: allocator_OsrHelper,
        __args: *mut OptimizedCompilationInfo,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OsrHelper_allocator_OsrHelper_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_OsrHelper::construct_OsrHelper_ed13(
            *(this as *mut allocator_OsrHelper),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_Recorder_allocator_Recorder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_Recorder) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_Recorder_allocator_Recorder_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_Recorder::construct_Recorder_0(
            *(this as *mut allocator_Recorder),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_3784 {
    #[inline]
    pub unsafe fn ctor_shared_ptr_UniqueArray_const_u8(
        this: *mut Self,
        __a: allocator_NativeModuleWireBytesStorage,
        __args: *mut shared_ptr_UniqueArray_const_u8,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_3784_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_fdf6::construct_0023(
            *(this as *mut allocator_NativeModuleWireBytesStorage),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_SectionBuffer_f433 {
    #[inline]
    pub unsafe fn ctor_u32_ref_u8_ref_c6db(
        this: *mut Self,
        __a: allocator_SectionBuffer,
        __args: u32,
        __args_3: u8,
        __args_4: usize,
        __args_5: Vector_const_u8,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_SectionBuffer_f433_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_SectionBuffer::construct_SectionBuffer_f33a(
            *(this as *mut allocator_SectionBuffer),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }
}

impl __shared_ptr_emplace_WasmModule_allocator_WasmModule {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_WasmModule) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_WasmModule_allocator_WasmModule_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_WasmModule::construct_WasmModule_0(
            *(this as *mut allocator_WasmModule),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_65ea {
    #[inline]
    pub unsafe fn ctor_u32_ref(this: *mut Self, __a: allocator_WasmModuleCoverageData, __args: u32) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_65ea_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_WasmModuleCoverageData::construct_WasmModuleCoverageData_u32_ref_0(
            *(this as *mut allocator_WasmModuleCoverageData),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_9d0a {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_ref_usize_allocator_WasmWrapperHandle_usize_ref_usize_ref_2cdb8(
        this: *mut Self,
        __a: allocator_WasmWrapperHandle,
        __args: usize,
        __args_3: usize,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_9d0a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_WasmWrapperHandle::construct_5d66(
            *(this as *mut allocator_WasmWrapperHandle),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_usize_ref_usize_allocator_WasmWrapperHandle_usize_ref_usize_ref_eb131(
        this: *mut Self,
        __a: allocator_WasmWrapperHandle,
        __args: usize,
        __args_3: usize,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_9d0a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_WasmWrapperHandle::construct_ce48(
            *(this as *mut allocator_WasmWrapperHandle),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_ecb4 {
    #[inline]
    pub unsafe fn ctor_IdleTaskSupport_ref_fn(
        this: *mut Self,
        __a: allocator_DefaultForegroundTaskRunner,
        __args: IdleTaskSupport,
        __args_3: Option<unsafe fn() -> f64>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_ecb4_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_1311::construct_881a(
            *(this as *mut allocator_DefaultForegroundTaskRunner),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_DefaultJobState_f6ca {
    #[inline]
    pub unsafe fn ctor_Platform_ptr_ref_67ec(
        this: *mut Self,
        __a: allocator_DefaultJobState,
        __args: *mut Platform,
        __args_3: *mut __Cr_unique_ptr_JobTask_1a2db,
        __args_4: *mut TaskPriority,
        __args_5: *mut usize,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DefaultJobState::construct_DefaultJobState_96f3(
            *(this as *mut allocator_DefaultJobState),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }
}

impl __shared_ptr_emplace_2614 {
    #[inline]
    pub unsafe fn ctor_i32_ref_fn_Priority(
        this: *mut Self,
        __a: allocator_DefaultWorkerThreadsTaskRunner,
        __args: i32,
        __args_3: Option<unsafe fn() -> f64>,
        __args_4: Thread_Priority,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_2614_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_f55f::construct_223a(
            *(this as *mut allocator_DefaultWorkerThreadsTaskRunner),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl __shared_ptr_emplace_InjectedScript_02af {
    #[inline]
    pub unsafe fn ctor_InspectedContext_ptr_i32_ref(
        this: *mut Self,
        __a: allocator_InjectedScript,
        __args: *mut InspectedContext,
        __args_3: i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_InjectedScript_02af_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_InjectedScript::construct_InjectedScript_2f0a(
            *(this as *mut allocator_InjectedScript),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_StackFrame_allocator_StackFrame {
    #[inline]
    pub unsafe fn ctor_String16_i32_ref_016d(
        this: *mut Self,
        __a: allocator_StackFrame,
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
        allocator_traits_allocator_StackFrame::construct_StackFrame_77d0(
            *(this as *mut allocator_StackFrame),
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
}

impl __shared_ptr_emplace_6989 {
    #[inline]
    pub unsafe fn ctor_0afa(
        this: *mut Self,
        __a: allocator_V8DebuggerBarrier,
        __args: *mut V8InspectorClient,
        __args_3: i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_6989_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_V8DebuggerBarrier::construct_8bcd(
            *(this as *mut allocator_V8DebuggerBarrier),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_AsyncCallbacks_4194 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_AsyncCallbacks) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_AsyncCallbacks_4194_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_AsyncCallbacks::construct_AsyncCallbacks_0(
            *(this as *mut allocator_AsyncCallbacks),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_bool_allocator_bool {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut bool { &raw mut (*this).__buffer_ as *mut bool }
}

impl __shared_ptr_emplace_dbc6 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut RelativeDateTimeFormatter {
        &raw mut (*this).__buffer_ as *mut RelativeDateTimeFormatter
    }
}

impl __shared_ptr_emplace_d581 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut LocalizedNumberFormatter {
        &raw mut (*this).__buffer_ as *mut LocalizedNumberFormatter
    }
}

impl __shared_ptr_emplace_string_allocator_string {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut string { &raw mut (*this).__buffer_ as *mut string }
}

impl __shared_ptr_emplace_vector_u8_allocator_vector_u8 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut vector_u8 { &raw mut (*this).__buffer_ as *mut vector_u8 }
}

impl __shared_ptr_emplace_vector_Chunk_ad4f {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut __Cr_vector_Chunk_9d677 {
        &raw mut (*this).__buffer_ as *mut __Cr_vector_Chunk_9d677
    }
}

impl __shared_ptr_emplace_vector_Chunk_26cb {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut __Cr_vector_Chunk_a85c2 {
        &raw mut (*this).__buffer_ as *mut __Cr_vector_Chunk_a85c2
    }
}

impl __shared_ptr_emplace_vector_Chunk_fc5d {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut __Cr_vector_Chunk_72ce0 {
        &raw mut (*this).__buffer_ as *mut __Cr_vector_Chunk_72ce0
    }
}

impl __shared_ptr_emplace_vector_Chunk_bdc7 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut __Cr_vector_Chunk_c13ac {
        &raw mut (*this).__buffer_ as *mut __Cr_vector_Chunk_c13ac
    }
}

impl __shared_ptr_emplace_Global_Value_b758 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut Global_Value { &raw mut (*this).__buffer_ as *mut Global_Value }
}

impl __shared_ptr_emplace_Resolver_allocator_Resolver {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut WasmModuleCompilation_Impl_Resolver {
        &raw mut (*this).__buffer_ as *mut WasmModuleCompilation_Impl_Resolver
    }
}

impl __shared_ptr_emplace_WasmStreaming_68c6 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut WasmStreaming { &raw mut (*this).__buffer_ as *mut WasmStreaming }
}

impl __shared_ptr_emplace_19cc {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut UniqueArray_const_u8 {
        &raw mut (*this).__buffer_ as *mut UniqueArray_const_u8
    }
}

impl __shared_ptr_emplace_8159 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut AsyncCompilationResolver {
        &raw mut (*this).__buffer_ as *mut AsyncCompilationResolver
    }
}

impl __shared_ptr_emplace_c0e1 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut AsyncInstantiateCompileResultResolver {
        &raw mut (*this).__buffer_ as *mut AsyncInstantiateCompileResultResolver
    }
}

impl __shared_ptr_emplace_35ca {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut CodeCacheForTesting {
        &raw mut (*this).__buffer_ as *mut CodeCacheForTesting
    }
}

impl __shared_ptr_emplace_8f17 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut CppgcPlatformAdapter {
        &raw mut (*this).__buffer_ as *mut CppgcPlatformAdapter
    }
}

impl __shared_ptr_emplace_00d4 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut DefaultInSandboxAllocator {
        &raw mut (*this).__buffer_ as *mut DefaultInSandboxAllocator
    }
}

impl __shared_ptr_emplace_Counters_allocator_Counters {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut Counters { &raw mut (*this).__buffer_ as *mut Counters }
}

impl __shared_ptr_emplace_05e3 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut FutexManagedObjectWaitList {
        &raw mut (*this).__buffer_ as *mut FutexManagedObjectWaitList
    }
}

impl __shared_ptr_emplace_0df9 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut IcuBreakIteratorWithText {
        &raw mut (*this).__buffer_ as *mut IcuBreakIteratorWithText
    }
}

impl __shared_ptr_emplace_52b4 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut OperationsBarrier {
        &raw mut (*this).__buffer_ as *mut OperationsBarrier
    }
}

impl __shared_ptr_emplace_3dd8 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut WasmDispatchTableData {
        &raw mut (*this).__buffer_ as *mut WasmDispatchTableData
    }
}

impl __shared_ptr_emplace_OsrHelper_allocator_OsrHelper {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut OsrHelper { &raw mut (*this).__buffer_ as *mut OsrHelper }
}

impl __shared_ptr_emplace_Recorder_allocator_Recorder {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut Recorder { &raw mut (*this).__buffer_ as *mut Recorder }
}

impl __shared_ptr_emplace_3784 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut NativeModuleWireBytesStorage {
        &raw mut (*this).__buffer_ as *mut NativeModuleWireBytesStorage
    }
}

impl __shared_ptr_emplace_SectionBuffer_f433 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut StreamingDecoder_SectionBuffer {
        &raw mut (*this).__buffer_ as *mut StreamingDecoder_SectionBuffer
    }
}

impl __shared_ptr_emplace_WasmModule_allocator_WasmModule {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut WasmModule { &raw mut (*this).__buffer_ as *mut WasmModule }
}

impl __shared_ptr_emplace_65ea {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut WasmModuleCoverageData {
        &raw mut (*this).__buffer_ as *mut WasmModuleCoverageData
    }
}

impl __shared_ptr_emplace_9d0a {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut WasmWrapperHandle {
        &raw mut (*this).__buffer_ as *mut WasmWrapperHandle
    }
}

impl __shared_ptr_emplace_ecb4 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut DefaultForegroundTaskRunner {
        &raw mut (*this).__buffer_ as *mut DefaultForegroundTaskRunner
    }
}

impl __shared_ptr_emplace_DefaultJobState_f6ca {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut DefaultJobState {
        &raw mut (*this).__buffer_ as *mut DefaultJobState
    }
}

impl __shared_ptr_emplace_2614 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut DefaultWorkerThreadsTaskRunner {
        &raw mut (*this).__buffer_ as *mut DefaultWorkerThreadsTaskRunner
    }
}

impl __shared_ptr_emplace_InjectedScript_02af {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut InjectedScript {
        &raw mut (*this).__buffer_ as *mut InjectedScript
    }
}

impl __shared_ptr_emplace_StackFrame_allocator_StackFrame {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut StackFrame { &raw mut (*this).__buffer_ as *mut StackFrame }
}

impl __shared_ptr_emplace_6989 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut V8DebuggerBarrier {
        &raw mut (*this).__buffer_ as *mut V8DebuggerBarrier
    }
}

impl __shared_ptr_emplace_AsyncCallbacks_4194 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut V8HeapProfilerAgentImpl_AsyncCallbacks {
        &raw mut (*this).__buffer_ as *mut V8HeapProfilerAgentImpl_AsyncCallbacks
    }
}

impl __shared_ptr_emplace_bool_allocator_bool {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_dbc6 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_29e5::destroy_RelativeDateTimeFormatter_0(
            *(this as *mut allocator_RelativeDateTimeFormatter),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_d581 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_3490::destroy_LocalizedNumberFormatter_0(
            *(this as *mut allocator_LocalizedNumberFormatter),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_string_allocator_string {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_string::__Cr_destroy_string_0_allocator_string_ref_string_ptr_372_51522(
            *(this as *mut allocator_string),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_vector_u8_allocator_vector_u8 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_vector_u8::destroy_vector_u8_0(
            *(this as *mut allocator_vector_u8),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_vector_Chunk_ad4f {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_vector_Chunk_9f0cd::destroy_vector_Chunk_0(
            *(this as *mut __Cr_allocator_vector_Chunk_e4b84),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_vector_Chunk_26cb {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_vector_Chunk_34b2a::destroy_vector_Chunk_0(
            *(this as *mut __Cr_allocator_vector_Chunk_bdeb4),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_vector_Chunk_fc5d {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_vector_Chunk_2ac82::destroy_vector_Chunk_0(
            *(this as *mut __Cr_allocator_vector_Chunk_e5662),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_vector_Chunk_bdc7 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_vector_Chunk_bcc7d::destroy_vector_Chunk_0(
            *(this as *mut __Cr_allocator_vector_Chunk_e244d),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_Global_Value_b758 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_Global_Value::destroy_Global_Value_0(
            *(this as *mut allocator_Global_Value),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_Resolver_allocator_Resolver {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_Resolver::destroy_Resolver_0(
            *(this as *mut allocator_Resolver),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_WasmStreaming_68c6 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_WasmStreaming::destroy_WasmStreaming_0(
            *(this as *mut allocator_WasmStreaming),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_19cc {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_UniqueArray_const_u8::destroy_UniqueArray_const_u8_0(
            *(this as *mut allocator_UniqueArray_const_u8),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_8159 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_ce1a::destroy_AsyncCompilationResolver_0(
            *(this as *mut allocator_AsyncCompilationResolver),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_c0e1 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_ffcc::destroy_dfa4(*(this as *mut allocator_c661), Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace_35ca {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_CodeCacheForTesting::destroy_CodeCacheForTesting_0(
            *(this as *mut allocator_CodeCacheForTesting),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_8f17 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_00d4 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_57bf::destroy_DefaultInSandboxAllocator_0(
            *(this as *mut allocator_DefaultInSandboxAllocator),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_Counters_allocator_Counters {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_Counters::destroy_Counters_0(
            *(this as *mut allocator_Counters),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_05e3 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_0df9 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_ced5::destroy_IcuBreakIteratorWithText_0(
            *(this as *mut allocator_IcuBreakIteratorWithText),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_52b4 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_OperationsBarrier::destroy_OperationsBarrier_0(
            *(this as *mut allocator_OperationsBarrier),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_3dd8 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_WasmDispatchTableData::destroy_WasmDispatchTableData_0(
            *(this as *mut allocator_WasmDispatchTableData),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_OsrHelper_allocator_OsrHelper {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_Recorder_allocator_Recorder {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_Recorder::destroy_Recorder_0(
            *(this as *mut allocator_Recorder),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_3784 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_fdf6::destroy_NativeModuleWireBytesStorage_0(
            *(this as *mut allocator_NativeModuleWireBytesStorage),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_SectionBuffer_f433 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_SectionBuffer::destroy_SectionBuffer_0(
            *(this as *mut allocator_SectionBuffer),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_WasmModule_allocator_WasmModule {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_WasmModule::destroy_WasmModule_0(
            *(this as *mut allocator_WasmModule),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_65ea {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_WasmModuleCoverageData::destroy_WasmModuleCoverageData_0(
            *(this as *mut allocator_WasmModuleCoverageData),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_9d0a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_WasmWrapperHandle::destroy_WasmWrapperHandle_0(
            *(this as *mut allocator_WasmWrapperHandle),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_ecb4 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_1311::destroy_DefaultForegroundTaskRunner_0(
            *(this as *mut allocator_DefaultForegroundTaskRunner),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_DefaultJobState_f6ca {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_DefaultJobState::destroy_DefaultJobState_0(
            *(this as *mut allocator_DefaultJobState),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_2614 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_f55f::destroy_DefaultWorkerThreadsTaskRunner_0(
            *(this as *mut allocator_DefaultWorkerThreadsTaskRunner),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_InjectedScript_02af {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_InjectedScript::destroy_InjectedScript_0(
            *(this as *mut allocator_InjectedScript),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_StackFrame_allocator_StackFrame {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_StackFrame::destroy_StackFrame_0(
            *(this as *mut allocator_StackFrame),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_6989 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_V8DebuggerBarrier::destroy_V8DebuggerBarrier_0(
            *(this as *mut allocator_V8DebuggerBarrier),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_AsyncCallbacks_4194 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_AsyncCallbacks::destroy_AsyncCallbacks_0(
            *(this as *mut allocator_AsyncCallbacks),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_bool_allocator_bool {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_50cb::new_bool(*(this as *mut allocator_bool));
        allocator_traits_cf01::deallocate(&raw mut tmp, pointer_traits_c7bc::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_dbc6 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp =
            allocator_b354::new_RelativeDateTimeFormatter(*(this as *mut allocator_RelativeDateTimeFormatter));
        allocator_traits_d608::deallocate(&raw mut tmp, pointer_traits_35c8::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_d581 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_f154::new_LocalizedNumberFormatter(*(this as *mut allocator_LocalizedNumberFormatter));
        allocator_traits_d3bc::deallocate(&raw mut tmp, pointer_traits_f42f::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_string_allocator_string {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_44fc::new_string(*(this as *mut allocator_string));
        allocator_traits_cdbc::deallocate(&raw mut tmp, pointer_traits_384a::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_vector_u8_allocator_vector_u8 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_3f30::new_vector_u8(*(this as *mut allocator_vector_u8));
        allocator_traits_8bb7::deallocate(&raw mut tmp, pointer_traits_2fee::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_vector_Chunk_ad4f {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_2e0e::new_vector_Chunk(*(this as *mut __Cr_allocator_vector_Chunk_e4b84));
        allocator_traits_9109::deallocate(&raw mut tmp, pointer_traits_7eba::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_vector_Chunk_26cb {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_c614::new_vector_Chunk(*(this as *mut __Cr_allocator_vector_Chunk_bdeb4));
        allocator_traits_e944::deallocate(&raw mut tmp, pointer_traits_cf59::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_vector_Chunk_fc5d {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_a978::new_vector_Chunk(*(this as *mut __Cr_allocator_vector_Chunk_e5662));
        allocator_traits_1005::deallocate(&raw mut tmp, pointer_traits_99f3::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_vector_Chunk_bdc7 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_f76d::new_vector_Chunk(*(this as *mut __Cr_allocator_vector_Chunk_e244d));
        allocator_traits_6740::deallocate(&raw mut tmp, pointer_traits_453d::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_Global_Value_b758 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_ef09::new_Global_Value(*(this as *mut allocator_Global_Value));
        allocator_traits_bf76::deallocate(&raw mut tmp, pointer_traits_df14::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_Resolver_allocator_Resolver {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_c63d::new_Resolver(*(this as *mut allocator_Resolver));
        allocator_traits_9ed7::deallocate(&raw mut tmp, pointer_traits_5e18::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_WasmStreaming_68c6 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_997b::new_WasmStreaming(*(this as *mut allocator_WasmStreaming));
        allocator_traits_bdbc::deallocate(&raw mut tmp, pointer_traits_7085::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_19cc {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_e998::new_UniqueArray_const_u8(*(this as *mut allocator_UniqueArray_const_u8));
        allocator_traits_6ccd::deallocate(&raw mut tmp, pointer_traits_85f6::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_8159 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_843f::new_AsyncCompilationResolver(*(this as *mut allocator_AsyncCompilationResolver));
        allocator_traits_b142::deallocate(&raw mut tmp, pointer_traits_b769::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_c0e1 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_ec29::new_f078(*(this as *mut allocator_c661));
        allocator_traits_4596::deallocate(&raw mut tmp, pointer_traits_1d2c::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_35ca {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_a7c2::new_CodeCacheForTesting(*(this as *mut allocator_CodeCacheForTesting));
        allocator_traits_6f2e::deallocate(&raw mut tmp, pointer_traits_f077::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_8f17 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_cfcd::new_CppgcPlatformAdapter(*(this as *mut allocator_CppgcPlatformAdapter));
        __Cr_allocator_traits_c8ea_bc8ea::deallocate(&raw mut tmp, pointer_traits_e37e::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_00d4 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp =
            allocator_877d::new_DefaultInSandboxAllocator(*(this as *mut allocator_DefaultInSandboxAllocator));
        allocator_traits_0e0c::deallocate(&raw mut tmp, pointer_traits_efa7::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_Counters_allocator_Counters {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_c998::new_Counters(*(this as *mut allocator_Counters));
        allocator_traits_24dc::deallocate(&raw mut tmp, pointer_traits_fa35::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_05e3 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp =
            allocator_511a::new_FutexManagedObjectWaitList(*(this as *mut allocator_FutexManagedObjectWaitList));
        allocator_traits_d72f::deallocate(&raw mut tmp, pointer_traits_6a5e::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_0df9 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_02c1::new_IcuBreakIteratorWithText(*(this as *mut allocator_IcuBreakIteratorWithText));
        allocator_traits_7124::deallocate(&raw mut tmp, pointer_traits_6052::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_52b4 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_e2d2::new_OperationsBarrier(*(this as *mut allocator_OperationsBarrier));
        allocator_traits_972e::deallocate(&raw mut tmp, pointer_traits_a307::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_3dd8 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_7e11::new_WasmDispatchTableData(*(this as *mut allocator_WasmDispatchTableData));
        allocator_traits_6be6::deallocate(&raw mut tmp, pointer_traits_3f71::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_OsrHelper_allocator_OsrHelper {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_6eef::new_OsrHelper(*(this as *mut allocator_OsrHelper));
        allocator_traits_a05e::deallocate(&raw mut tmp, pointer_traits_f358::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_Recorder_allocator_Recorder {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_76a3::new_Recorder(*(this as *mut allocator_Recorder));
        allocator_traits_3b84::deallocate(&raw mut tmp, pointer_traits_f78f::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_3784 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp =
            allocator_d242::new_NativeModuleWireBytesStorage(*(this as *mut allocator_NativeModuleWireBytesStorage));
        allocator_traits_e62b::deallocate(&raw mut tmp, pointer_traits_edf9::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_SectionBuffer_f433 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_6724::new_SectionBuffer(*(this as *mut allocator_SectionBuffer));
        allocator_traits_9c1e::deallocate(&raw mut tmp, pointer_traits_2a64::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_WasmModule_allocator_WasmModule {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_511b::new_WasmModule(*(this as *mut allocator_WasmModule));
        allocator_traits_57b8::deallocate(&raw mut tmp, pointer_traits_2708::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_65ea {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_f236::new_WasmModuleCoverageData(*(this as *mut allocator_WasmModuleCoverageData));
        allocator_traits_348f::deallocate(&raw mut tmp, pointer_traits_39b2::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_9d0a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_5b0f::new_WasmWrapperHandle(*(this as *mut allocator_WasmWrapperHandle));
        allocator_traits_8972::deallocate(&raw mut tmp, pointer_traits_cfb2::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_ecb4 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp =
            allocator_c25c::new_DefaultForegroundTaskRunner(*(this as *mut allocator_DefaultForegroundTaskRunner));
        allocator_traits_9ed3::deallocate(&raw mut tmp, __Cr_pointer_traits_6895_16895::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_DefaultJobState_f6ca {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_5f48::new_DefaultJobState(*(this as *mut allocator_DefaultJobState));
        allocator_traits_8cba::deallocate(&raw mut tmp, pointer_traits_92ee::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_2614 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_813b::new_DefaultWorkerThreadsTaskRunner(
            *(this as *mut allocator_DefaultWorkerThreadsTaskRunner),
        );
        allocator_traits_5399::deallocate(&raw mut tmp, pointer_traits_6e95::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_InjectedScript_02af {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_d93c::new_InjectedScript(*(this as *mut allocator_InjectedScript));
        allocator_traits_76a6::deallocate(&raw mut tmp, pointer_traits_7a9f::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_StackFrame_allocator_StackFrame {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_2c5c::new_StackFrame(*(this as *mut allocator_StackFrame));
        allocator_traits_cb75::deallocate(&raw mut tmp, pointer_traits_30de::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_6989 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_9dd9::new_V8DebuggerBarrier(*(this as *mut allocator_V8DebuggerBarrier));
        allocator_traits_4ed0::deallocate(&raw mut tmp, pointer_traits_9763::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_AsyncCallbacks_4194 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_3911::new_AsyncCallbacks(*(this as *mut allocator_AsyncCallbacks));
        allocator_traits_a63a::deallocate(&raw mut tmp, pointer_traits_043f::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_bool {
    pub __ptr_: *mut bool,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_bool) { shared_ptr_bool::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_const_i8_array {
    pub __ptr_: *const i8,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_const_i8_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_const_i8_array) { shared_ptr_const_i8_array::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_const_string {
    pub __ptr_: *const string,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_const_vector_u8 {
    pub __ptr_: *const vector_u8,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_const_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_const_vector_u8) { shared_ptr_const_vector_u8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_const_PlainDate {
    pub __ptr_: *const PlainDate,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_const_PlainDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_const_PlainDate) { shared_ptr_const_PlainDate::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_const_ZonedDateTime {
    pub __ptr_: *const ZonedDateTime,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_const_ZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_const_ZonedDateTime) { shared_ptr_const_ZonedDateTime::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_const_WasmModule {
    pub __ptr_: *const WasmModule,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_const_WasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_const_WasmModule) { shared_ptr_const_WasmModule::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Platform {
    pub __ptr_: *mut crate::include::cppgc::platform::Platform,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Platform {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Platform) { shared_ptr_Platform::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_IncrementalMarkingSchedule {
    pub __ptr_: *mut IncrementalMarkingSchedule,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_IncrementalMarkingSchedule {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_IncrementalMarkingSchedule) {
        shared_ptr_IncrementalMarkingSchedule::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_BreakIterator {
    pub __ptr_: *mut BreakIterator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_BreakIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_BreakIterator) { shared_ptr_BreakIterator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Collator {
    pub __ptr_: *mut Collator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Collator {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Collator) { shared_ptr_Collator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_DateIntervalFormat {
    pub __ptr_: *mut DateIntervalFormat,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_DateIntervalFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_DateIntervalFormat) { shared_ptr_DateIntervalFormat::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ListFormatter {
    pub __ptr_: *mut ListFormatter,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_ListFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_ListFormatter) { shared_ptr_ListFormatter::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Locale {
    pub __ptr_: *mut Locale,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Locale {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Locale) { shared_ptr_Locale::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_RelativeDateTimeFormatter {
    pub __ptr_: *mut RelativeDateTimeFormatter,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_RelativeDateTimeFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_RelativeDateTimeFormatter) {
        shared_ptr_RelativeDateTimeFormatter::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_SimpleDateFormat {
    pub __ptr_: *mut SimpleDateFormat,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_SimpleDateFormat {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_SimpleDateFormat) { shared_ptr_SimpleDateFormat::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_UMemory {
    pub __ptr_: *mut UMemory,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_UMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_UMemory) { shared_ptr_UMemory::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_LocalizedNumberFormatter {
    pub __ptr_: *mut LocalizedNumberFormatter,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_LocalizedNumberFormatter {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_LocalizedNumberFormatter) {
        shared_ptr_LocalizedNumberFormatter::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr___empty_state_i8 {
    pub __ptr_: *mut __empty_state_i8,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr___empty_state_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr___empty_state_i8) { shared_ptr___empty_state_i8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_string {
    pub __ptr_: *mut string,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_string) { shared_ptr_string::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_vector_u8 {
    pub __ptr_: *mut vector_u8,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_vector_u8) { shared_ptr_vector_u8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_vector_Chunk_02c54 {
    pub __ptr_: *mut __Cr_vector_Chunk_9d677,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_vector_Chunk_02c54 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_vector_Chunk_02c54) { __Cr_shared_ptr_vector_Chunk_02c54::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_vector_Chunk_58304 {
    pub __ptr_: *mut __Cr_vector_Chunk_a85c2,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_vector_Chunk_58304 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_vector_Chunk_58304) { __Cr_shared_ptr_vector_Chunk_58304::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_vector_Chunk_573a1 {
    pub __ptr_: *mut __Cr_vector_Chunk_72ce0,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_vector_Chunk_573a1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_vector_Chunk_573a1) { __Cr_shared_ptr_vector_Chunk_573a1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_vector_Chunk_7aec7 {
    pub __ptr_: *mut __Cr_vector_Chunk_c13ac,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_vector_Chunk_7aec7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_vector_Chunk_7aec7) { __Cr_shared_ptr_vector_Chunk_7aec7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Duration {
    pub __ptr_: *mut Duration,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Duration {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Duration) { shared_ptr_Duration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Instant {
    pub __ptr_: *mut Instant,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Instant {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Instant) { shared_ptr_Instant::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_PlainDate {
    pub __ptr_: *mut PlainDate,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_PlainDate {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_PlainDate) { shared_ptr_PlainDate::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_PlainDateTime {
    pub __ptr_: *mut PlainDateTime,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_PlainDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_PlainDateTime) { shared_ptr_PlainDateTime::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_PlainMonthDay {
    pub __ptr_: *mut PlainMonthDay,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_PlainMonthDay {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_PlainMonthDay) { shared_ptr_PlainMonthDay::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_PlainTime {
    pub __ptr_: *mut PlainTime,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_PlainTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_PlainTime) { shared_ptr_PlainTime::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_PlainYearMonth {
    pub __ptr_: *mut PlainYearMonth,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_PlainYearMonth {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_PlainYearMonth) { shared_ptr_PlainYearMonth::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ZonedDateTime {
    pub __ptr_: *mut ZonedDateTime,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_ZonedDateTime {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_ZonedDateTime) { shared_ptr_ZonedDateTime::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Allocator_aebb4 {
    pub __ptr_: *mut Allocator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Allocator_aebb4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Allocator_aebb4) { __Cr_shared_ptr_Allocator_aebb4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Allocator_b4011 {
    pub __ptr_: *mut ArrayBuffer_Allocator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Allocator_b4011 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Allocator_b4011) { __Cr_shared_ptr_Allocator_b4011::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_BackingStore_e6e27 {
    pub __ptr_: *mut crate::include::v8_array_buffer::BackingStore,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_BackingStore_e6e27 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_BackingStore_e6e27) { __Cr_shared_ptr_BackingStore_e6e27::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Global_Value {
    pub __ptr_: *mut Global_Value,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Global_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Global_Value) { shared_ptr_Global_Value::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_PageAllocator {
    pub __ptr_: *mut PageAllocator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_PageAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_PageAllocator) { shared_ptr_PageAllocator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_TaskRunner {
    pub __ptr_: *mut TaskRunner,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_TaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_TaskRunner) { shared_ptr_TaskRunner::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Resolver {
    pub __ptr_: *mut WasmModuleCompilation_Impl_Resolver,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Resolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Resolver) { shared_ptr_Resolver::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_WasmStreaming {
    pub __ptr_: *mut WasmStreaming,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_WasmStreaming {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_WasmStreaming) { shared_ptr_WasmStreaming::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_UniqueArray_const_u8 {
    pub __ptr_: *mut UniqueArray_const_u8,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_UniqueArray_const_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_UniqueArray_const_u8) { shared_ptr_UniqueArray_const_u8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_AsyncCompilationResolver {
    pub __ptr_: *mut AsyncCompilationResolver,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_AsyncCompilationResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_AsyncCompilationResolver) {
        shared_ptr_AsyncCompilationResolver::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ee9b {
    pub __ptr_: *mut AsyncInstantiateCompileResultResolver,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_ee9b {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_ee9b) { shared_ptr_ee9b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_CodeCacheForTesting {
    pub __ptr_: *mut CodeCacheForTesting,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_CodeCacheForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_CodeCacheForTesting) { shared_ptr_CodeCacheForTesting::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_CppgcPlatformAdapter {
    pub __ptr_: *mut CppgcPlatformAdapter,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_CppgcPlatformAdapter {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_CppgcPlatformAdapter) { shared_ptr_CppgcPlatformAdapter::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_DefaultInSandboxAllocator {
    pub __ptr_: *mut DefaultInSandboxAllocator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_DefaultInSandboxAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_DefaultInSandboxAllocator) {
        shared_ptr_DefaultInSandboxAllocator::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_BackingStore_908c5 {
    pub __ptr_: *mut BackingStore,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_BackingStore_908c5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_BackingStore_908c5) { __Cr_shared_ptr_BackingStore_908c5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_BackingStoreBase {
    pub __ptr_: *mut BackingStoreBase,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_BackingStoreBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_BackingStoreBase) { shared_ptr_BackingStoreBase::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_CompilationStatistics {
    pub __ptr_: *mut CompilationStatistics,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_CompilationStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_CompilationStatistics) { shared_ptr_CompilationStatistics::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Counters {
    pub __ptr_: *mut Counters,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Counters {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Counters) { shared_ptr_Counters::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Coverage {
    pub __ptr_: *mut Coverage,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Coverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Coverage) { shared_ptr_Coverage::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_DisplayNamesInternal {
    pub __ptr_: *mut DisplayNamesInternal,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_DisplayNamesInternal {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_DisplayNamesInternal) { shared_ptr_DisplayNamesInternal::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_FutexManagedObjectWaitList {
    pub __ptr_: *mut FutexManagedObjectWaitList,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_FutexManagedObjectWaitList {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_FutexManagedObjectWaitList) {
        shared_ptr_FutexManagedObjectWaitList::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_IcuBreakIteratorWithText {
    pub __ptr_: *mut IcuBreakIteratorWithText,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_IcuBreakIteratorWithText {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_IcuBreakIteratorWithText) {
        shared_ptr_IcuBreakIteratorWithText::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_OperationsBarrier {
    pub __ptr_: *mut OperationsBarrier,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_OperationsBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_OperationsBarrier) { shared_ptr_OperationsBarrier::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_PluralRulesInternal {
    pub __ptr_: *mut PluralRulesInternal,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_PluralRulesInternal {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_PluralRulesInternal) { shared_ptr_PluralRulesInternal::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_WasmDispatchTableData {
    pub __ptr_: *mut WasmDispatchTableData,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_WasmDispatchTableData {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_WasmDispatchTableData) { shared_ptr_WasmDispatchTableData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_JSHeapBroker {
    pub __ptr_: *mut JSHeapBroker,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_JSHeapBroker {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_JSHeapBroker) { shared_ptr_JSHeapBroker::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_OsrHelper {
    pub __ptr_: *mut OsrHelper,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_OsrHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_OsrHelper) { shared_ptr_OsrHelper::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Recorder_807f7 {
    pub __ptr_: *mut Recorder,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Recorder_807f7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Recorder_807f7) { __Cr_shared_ptr_Recorder_807f7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_NativeModuleWireBytesStorage {
    pub __ptr_: *mut NativeModuleWireBytesStorage,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_NativeModuleWireBytesStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_NativeModuleWireBytesStorage) {
        shared_ptr_NativeModuleWireBytesStorage::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_CompilationResultResolver {
    pub __ptr_: *mut CompilationResultResolver,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_CompilationResultResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_CompilationResultResolver) {
        shared_ptr_CompilationResultResolver::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_FastApiData_array {
    pub __ptr_: *mut FastApiData,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_FastApiData_array {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_FastApiData_array) { shared_ptr_FastApiData_array::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_NativeModule {
    pub __ptr_: *mut NativeModule,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_NativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_NativeModule) { shared_ptr_NativeModule::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_SectionBuffer {
    pub __ptr_: *mut StreamingDecoder_SectionBuffer,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_SectionBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_SectionBuffer) { shared_ptr_SectionBuffer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_StreamingDecoder {
    pub __ptr_: *mut StreamingDecoder,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_StreamingDecoder {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_StreamingDecoder) { shared_ptr_StreamingDecoder::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_WasmModule {
    pub __ptr_: *mut WasmModule,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_WasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_WasmModule) { shared_ptr_WasmModule::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_WasmModuleCoverageData {
    pub __ptr_: *mut WasmModuleCoverageData,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_WasmModuleCoverageData {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_WasmModuleCoverageData) { shared_ptr_WasmModuleCoverageData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_WasmWrapperHandle {
    pub __ptr_: *mut WasmWrapperHandle,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_WasmWrapperHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_WasmWrapperHandle) { shared_ptr_WasmWrapperHandle::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_WireBytesStorage {
    pub __ptr_: *mut WireBytesStorage,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_WireBytesStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_WireBytesStorage) { shared_ptr_WireBytesStorage::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Recorder_1edf9 {
    pub __ptr_: *mut crate::include::v8_metrics::Recorder,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Recorder_1edf9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Recorder_1edf9) { __Cr_shared_ptr_Recorder_1edf9::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_DefaultForegroundTaskRunner {
    pub __ptr_: *mut DefaultForegroundTaskRunner,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_DefaultForegroundTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_DefaultForegroundTaskRunner) {
        shared_ptr_DefaultForegroundTaskRunner::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_DefaultJobState {
    pub __ptr_: *mut DefaultJobState,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_DefaultJobState {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_DefaultJobState) { shared_ptr_DefaultJobState::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_DefaultWorkerThreadsTaskRunner {
    pub __ptr_: *mut DefaultWorkerThreadsTaskRunner,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_DefaultWorkerThreadsTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_DefaultWorkerThreadsTaskRunner) {
        shared_ptr_DefaultWorkerThreadsTaskRunner::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_AsyncStackTrace {
    pub __ptr_: *mut AsyncStackTrace,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_AsyncStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_AsyncStackTrace) { shared_ptr_AsyncStackTrace::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_EvaluateCallback {
    pub __ptr_: *mut EvaluateCallback,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_EvaluateCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_EvaluateCallback) { shared_ptr_EvaluateCallback::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_InjectedScript {
    pub __ptr_: *mut InjectedScript,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_InjectedScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_InjectedScript) { shared_ptr_InjectedScript::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_InspectedContext {
    pub __ptr_: *mut InspectedContext,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_InspectedContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_InspectedContext) { shared_ptr_InspectedContext::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_StackFrame {
    pub __ptr_: *mut StackFrame,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_StackFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_StackFrame) { shared_ptr_StackFrame::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_V8DebuggerBarrier {
    pub __ptr_: *mut V8DebuggerBarrier,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_V8DebuggerBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_V8DebuggerBarrier) { shared_ptr_V8DebuggerBarrier::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_V8DebuggerScript {
    pub __ptr_: *mut V8DebuggerScript,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_V8DebuggerScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_V8DebuggerScript) { shared_ptr_V8DebuggerScript::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_AsyncCallbacks {
    pub __ptr_: *mut V8HeapProfilerAgentImpl_AsyncCallbacks,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_AsyncCallbacks {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_AsyncCallbacks) { shared_ptr_AsyncCallbacks::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_CancelToken {
    pub __ptr_: *mut V8InspectorImpl_EvaluateScope_CancelToken,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_CancelToken {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_CancelToken) { shared_ptr_CancelToken::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_V8InspectorSession {
    pub __ptr_: *mut V8InspectorSession,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_V8InspectorSessionImpl {
    pub __ptr_: *mut V8InspectorSessionImpl,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_V8InspectorSessionImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_V8InspectorSessionImpl) { shared_ptr_V8InspectorSessionImpl::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_V8StackTraceImpl {
    pub __ptr_: *mut V8StackTraceImpl,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_V8StackTraceImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_V8StackTraceImpl) { shared_ptr_V8StackTraceImpl::dtor(this) }
}

impl shared_ptr_bool {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<bool>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_const_i8_array {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null::<i8>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_const_PlainDate {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null::<PlainDate>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_const_ZonedDateTime {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null::<ZonedDateTime>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_const_WasmModule {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null::<WasmModule>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<IncrementalMarkingSchedule>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_RelativeDateTimeFormatter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<RelativeDateTimeFormatter>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_UMemory {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<UMemory>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_LocalizedNumberFormatter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<LocalizedNumberFormatter>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr___empty_state_i8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<__empty_state_i8>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_string {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<string>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_vector_u8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<vector_u8>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl __Cr_shared_ptr_vector_Chunk_02c54 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<__Cr_vector_Chunk_9d677>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_vector_Chunk_58304 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<__Cr_vector_Chunk_a85c2>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_vector_Chunk_573a1 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<__Cr_vector_Chunk_72ce0>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_vector_Chunk_7aec7 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<__Cr_vector_Chunk_c13ac>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_PlainTime {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<PlainTime>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl __Cr_shared_ptr_Allocator_aebb4 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<Allocator>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl __Cr_shared_ptr_Allocator_b4011 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<ArrayBuffer_Allocator>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_Global_Value {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<Global_Value>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_PageAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<PageAllocator>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<TaskRunner>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_Resolver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<WasmModuleCompilation_Impl_Resolver>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<WasmStreaming>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<UniqueArray_const_u8>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_AsyncCompilationResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<AsyncCompilationResolver>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_ee9b {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<AsyncInstantiateCompileResultResolver>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_CodeCacheForTesting {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<CodeCacheForTesting>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_CppgcPlatformAdapter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<CppgcPlatformAdapter>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_DefaultInSandboxAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<DefaultInSandboxAllocator>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<BackingStore>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<CompilationStatistics>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_Counters {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<Counters>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_FutexManagedObjectWaitList {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<FutexManagedObjectWaitList>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_IcuBreakIteratorWithText {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<IcuBreakIteratorWithText>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_OperationsBarrier {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<OperationsBarrier>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_WasmDispatchTableData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<WasmDispatchTableData>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_JSHeapBroker {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<JSHeapBroker>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_OsrHelper {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<OsrHelper>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<Recorder>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_NativeModuleWireBytesStorage {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<NativeModuleWireBytesStorage>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<NativeModule>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_SectionBuffer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<StreamingDecoder_SectionBuffer>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_StreamingDecoder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<StreamingDecoder>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<WasmModule>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_WasmModuleCoverageData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<WasmModuleCoverageData>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<WasmWrapperHandle>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_WireBytesStorage {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<WireBytesStorage>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl __Cr_shared_ptr_Recorder_1edf9 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<crate::include::v8_metrics::Recorder>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_DefaultForegroundTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<DefaultForegroundTaskRunner>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<DefaultJobState>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_DefaultWorkerThreadsTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<DefaultWorkerThreadsTaskRunner>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<AsyncStackTrace>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<EvaluateCallback>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<InjectedScript>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<InspectedContext>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<StackFrame>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<V8DebuggerBarrier>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<V8DebuggerScript>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_AsyncCallbacks {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<V8HeapProfilerAgentImpl_AsyncCallbacks>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_CancelToken {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<V8InspectorImpl_EvaluateScope_CancelToken>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<V8InspectorSessionImpl>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_V8StackTraceImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<V8StackTraceImpl>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_const_vector_u8 {
    #[inline]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null::<vector_u8>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<IncrementalMarkingSchedule>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_DateIntervalFormat {
    #[inline]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<DateIntervalFormat>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_UMemory {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<UMemory>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<TaskRunner>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<BackingStore>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_JSHeapBroker {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<JSHeapBroker>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_OsrHelper {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<OsrHelper>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<NativeModule>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<WasmModule>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<WasmWrapperHandle>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<DefaultJobState>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_DefaultWorkerThreadsTaskRunner {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<DefaultWorkerThreadsTaskRunner>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<AsyncStackTrace>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<InjectedScript>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<InspectedContext>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_const_vector_u8 {
    #[inline]
    pub unsafe fn new_vector_u8_0(__p: *mut vector_u8) -> Self {
        let mut hold = unique_ptr_vector_u8::new_default_delete_vector_u8_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_vector_u8_ptr_2732>())
                    as *mut __shared_ptr_pointer_vector_u8_ptr_2732,
                __shared_ptr_pointer_vector_u8_ptr_2732::new(
                    __p,
                    rt::zeroed!(shared_ptr_const_vector_u8___shared_ptr_default_delete_const_vector_u8_vector_u8),
                    rt::zeroed!(allocator_vector_u8),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_vector_u8::release(&raw mut hold);
        this
    }
}

impl shared_ptr_ListFormatter {
    #[inline]
    pub unsafe fn new_ListFormatter_0(__p: *mut ListFormatter) -> Self {
        let mut hold = unique_ptr_ListFormatter::new_default_delete_ListFormatter_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_a244>()) as *mut __shared_ptr_pointer_a244,
                __shared_ptr_pointer_a244::new(
                    __p,
                    rt::zeroed!(shared_ptr_ListFormatter___shared_ptr_default_delete_ListFormatter_ListFormatter),
                    rt::zeroed!(allocator_ListFormatter),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_ListFormatter::release(&raw mut hold);
        this
    }
}

impl shared_ptr_Locale {
    #[inline]
    pub unsafe fn new_Locale_0(__p: *mut Locale) -> Self {
        let mut hold = unique_ptr_Locale::new_default_delete_Locale_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Locale_ptr_4ded>())
                    as *mut __shared_ptr_pointer_Locale_ptr_4ded,
                __shared_ptr_pointer_Locale_ptr_4ded::new(
                    __p,
                    rt::zeroed!(shared_ptr_Locale___shared_ptr_default_delete_Locale_Locale),
                    rt::zeroed!(allocator_Locale),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_Locale::release(&raw mut hold);
        this
    }
}

impl shared_ptr___empty_state_i8 {
    #[inline]
    pub unsafe fn new___empty_state_i8_0(__p: *mut __empty_state_i8) -> Self {
        let mut hold = unique_ptr___empty_state_i8::new_801e(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_8991>()) as *mut __shared_ptr_pointer_8991,
                __shared_ptr_pointer_8991::new(
                    __p,
                    rt::zeroed!(shared_ptr___empty_state_i8___shared_ptr_default_delete___empty_state_i8_dfb5),
                    rt::zeroed!(allocator___empty_state_i8),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr___empty_state_i8::release(&raw mut hold);
        this
    }
}

impl shared_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn new_CompilationStatistics_0(__p: *mut CompilationStatistics) -> Self {
        let mut hold = unique_ptr_CompilationStatistics::new_a349(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_099a>()) as *mut __shared_ptr_pointer_099a,
                __shared_ptr_pointer_099a::new(
                    __p,
                    rt::zeroed!(shared_ptr_CompilationStatistics___shared_ptr_default_delete_2999),
                    rt::zeroed!(allocator_CompilationStatistics),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_CompilationStatistics::release(&raw mut hold);
        this
    }
}

impl shared_ptr_DisplayNamesInternal {
    #[inline]
    pub unsafe fn new_DisplayNamesInternal_0(__p: *mut DisplayNamesInternal) -> Self {
        let mut hold = unique_ptr_DisplayNamesInternal::new_8942(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_f6b5>()) as *mut __shared_ptr_pointer_f6b5,
                __shared_ptr_pointer_f6b5::new(
                    __p,
                    rt::zeroed!(shared_ptr_DisplayNamesInternal___shared_ptr_default_delete_1253),
                    rt::zeroed!(allocator_DisplayNamesInternal),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_DisplayNamesInternal::release(&raw mut hold);
        this
    }
}

impl shared_ptr_JSHeapBroker {
    #[inline]
    pub unsafe fn new_JSHeapBroker_0(__p: *mut JSHeapBroker) -> Self {
        let mut hold = unique_ptr_JSHeapBroker::new_default_delete_JSHeapBroker_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_JSHeapBroker_ptr_856b>())
                    as *mut __shared_ptr_pointer_JSHeapBroker_ptr_856b,
                __shared_ptr_pointer_JSHeapBroker_ptr_856b::new(
                    __p,
                    rt::zeroed!(shared_ptr_JSHeapBroker___shared_ptr_default_delete_JSHeapBroker_JSHeapBroker),
                    rt::zeroed!(allocator_JSHeapBroker),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_JSHeapBroker::release(&raw mut hold);
        this
    }
}

impl shared_ptr_CompilationResultResolver {
    #[inline]
    pub unsafe fn new_AsyncCompilationResolver_0(__p: *mut AsyncCompilationResolver) -> Self {
        let mut hold = unique_ptr_AsyncCompilationResolver::new_b547(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut CompilationResultResolver,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_3e14>()) as *mut __shared_ptr_pointer_3e14,
                __shared_ptr_pointer_3e14::new(
                    __p,
                    rt::zeroed!(shared_ptr_CompilationResultResolver___shared_ptr_default_delete_b255),
                    rt::zeroed!(allocator_AsyncCompilationResolver),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_AsyncCompilationResolver::release(&raw mut hold);
        this
    }
}

impl shared_ptr_FastApiData_array {
    #[inline]
    pub unsafe fn new_FastApiData_0(__p: *mut FastApiData) -> Self {
        let mut hold = unique_ptr_FastApiData::new_default_delete_FastApiData_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_FastApiData_ptr_b585>())
                    as *mut __shared_ptr_pointer_FastApiData_ptr_b585,
                __shared_ptr_pointer_FastApiData_ptr_b585::new(
                    __p,
                    rt::zeroed!(shared_ptr_FastApiData_array___shared_ptr_default_delete_FastApiData_array_FastApiData),
                    rt::zeroed!(allocator_FastApiData),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_FastApiData::release(&raw mut hold);
        this
    }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn new_NativeModule_0(__p: *mut NativeModule) -> Self {
        let mut hold = unique_ptr_NativeModule::new_default_delete_NativeModule_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_NativeModule_ptr_a4b4>())
                    as *mut __shared_ptr_pointer_NativeModule_ptr_a4b4,
                __shared_ptr_pointer_NativeModule_ptr_a4b4::new(
                    __p,
                    rt::zeroed!(shared_ptr_NativeModule___shared_ptr_default_delete_NativeModule_NativeModule),
                    rt::zeroed!(allocator_NativeModule),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_NativeModule::release(&raw mut hold);
        this
    }
}

impl shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn new_AsyncStackTrace_0(__p: *mut AsyncStackTrace) -> Self {
        let mut hold = unique_ptr_AsyncStackTrace::new_default_delete_AsyncStackTrace_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_c37f>()) as *mut __shared_ptr_pointer_c37f,
                __shared_ptr_pointer_c37f::new(
                    __p,
                    rt::zeroed!(shared_ptr_AsyncStackTrace___shared_ptr_default_delete_AsyncStackTrace_AsyncStackTrace),
                    rt::zeroed!(allocator_AsyncStackTrace),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_AsyncStackTrace::release(&raw mut hold);
        this
    }
}

impl shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn new_91f4(__p: *mut EvaluateCallbackWrapper_AwaitPromiseCallback) -> Self {
        let mut hold = unique_ptr_f295::new_a3db(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut EvaluateCallback,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_32eb>()) as *mut __shared_ptr_pointer_32eb,
                __shared_ptr_pointer_32eb::new(
                    __p,
                    rt::zeroed!(shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_cee9),
                    rt::zeroed!(allocator_7d1e),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_f295::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn new_1f9b(__p: *mut EvaluateCallbackWrapper_CallFunctionOnCallback) -> Self {
        let mut hold = unique_ptr_4a63::new_b76d(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut EvaluateCallback,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_3555>()) as *mut __shared_ptr_pointer_3555,
                __shared_ptr_pointer_3555::new(
                    __p,
                    rt::zeroed!(shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_62d1),
                    rt::zeroed!(allocator_b6ea),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_4a63::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn new_14f7(__p: *mut EvaluateCallbackWrapper_EvaluateCallback) -> Self {
        let mut hold = unique_ptr_5659::new_39ac(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut EvaluateCallback,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_42e5>()) as *mut __shared_ptr_pointer_42e5,
                __shared_ptr_pointer_42e5::new(
                    __p,
                    rt::zeroed!(shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_f1cc),
                    rt::zeroed!(allocator_cf35),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_5659::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn new_6420(__p: *mut EvaluateCallbackWrapper_RunScriptCallback) -> Self {
        let mut hold = unique_ptr_8dd9::new_ce2a(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut EvaluateCallback,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_001c>()) as *mut __shared_ptr_pointer_001c,
                __shared_ptr_pointer_001c::new(
                    __p,
                    rt::zeroed!(shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_e890),
                    rt::zeroed!(allocator_2f9c),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_8dd9::release(&raw mut hold);
        this
    }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn new_InspectedContext_0(__p: *mut InspectedContext) -> Self {
        let mut hold = unique_ptr_InspectedContext::new_8f82(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_ecfa>()) as *mut __shared_ptr_pointer_ecfa,
                __shared_ptr_pointer_ecfa::new(
                    __p,
                    rt::zeroed!(shared_ptr_InspectedContext___shared_ptr_default_delete_InspectedContext_4e2c),
                    rt::zeroed!(allocator_InspectedContext),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_InspectedContext::release(&raw mut hold);
        this
    }
}

impl shared_ptr_CancelToken {
    #[inline]
    pub unsafe fn new_CancelToken_0(__p: *mut V8InspectorImpl_EvaluateScope_CancelToken) -> Self {
        let mut hold = unique_ptr_CancelToken::new_default_delete_CancelToken_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_CancelToken_ptr_aa3d>())
                    as *mut __shared_ptr_pointer_CancelToken_ptr_aa3d,
                __shared_ptr_pointer_CancelToken_ptr_aa3d::new(
                    __p,
                    rt::zeroed!(shared_ptr_CancelToken___shared_ptr_default_delete_CancelToken_CancelToken),
                    rt::zeroed!(allocator_CancelToken),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_CancelToken::release(&raw mut hold);
        this
    }
}

impl shared_ptr_V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn new_V8InspectorSessionImpl_0(__p: *mut V8InspectorSessionImpl) -> Self {
        let mut hold = unique_ptr_V8InspectorSessionImpl::new_e2f1(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_8da1>()) as *mut __shared_ptr_pointer_8da1,
                __shared_ptr_pointer_8da1::new(
                    __p,
                    rt::zeroed!(shared_ptr_V8InspectorSessionImpl___shared_ptr_default_delete_5ac8),
                    rt::zeroed!(allocator_V8InspectorSessionImpl),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_V8InspectorSessionImpl::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_BackingStore_e6e27 {
    #[inline]
    pub unsafe fn new_BackingStoreBase(
        __r: shared_ptr_BackingStoreBase,
        __p: *mut crate::include::v8_array_buffer::BackingStore,
    ) -> Self {
        let this = Self { __ptr_: __p, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn new_BackingStoreBase(__r: shared_ptr_BackingStoreBase, __p: *mut BackingStore) -> Self {
        let this = Self { __ptr_: __p, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Counters {
    #[inline]
    pub unsafe fn new_Counters(__r: Self, __p: *mut Counters) -> Self {
        let this = Self { __ptr_: __p, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn new_Recorder(__r: Self, __p: *mut Recorder) -> Self {
        let this = Self { __ptr_: __p, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn new_DefaultJobState(__r: Self, __p: *mut DefaultJobState) -> Self {
        let this = Self { __ptr_: __p, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Collator {
    #[inline]
    pub unsafe fn new_UMemory(__r: *mut shared_ptr_UMemory, __p: *mut Collator) -> Self {
        let this = Self { __ptr_: __p, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<UMemory>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_SimpleDateFormat {
    #[inline]
    pub unsafe fn new_UMemory(__r: *mut shared_ptr_UMemory, __p: *mut SimpleDateFormat) -> Self {
        let this = Self { __ptr_: __p, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<UMemory>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_LocalizedNumberFormatter {
    #[inline]
    pub unsafe fn new_UMemory(__r: *mut shared_ptr_UMemory, __p: *mut LocalizedNumberFormatter) -> Self {
        let this = Self { __ptr_: __p, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<UMemory>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_bool {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_bool_ref_b1fe3(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_const_i8_array {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_const_i8_array_ref_2aa6b(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_const_string {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_const_string_ref_04354(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_const_vector_u8 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_const_vector_u8_ref_9d573(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_const_WasmModule {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_const_WasmModule_ref_6eacc(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Platform {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Platform_ref_3779b(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_IncrementalMarkingSchedule_ref_44552(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_BreakIterator {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_BreakIterator_ref_01b6f(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Collator {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Collator_ref_876e9(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_ListFormatter {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_ListFormatter_ref_8c95a(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Locale {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Locale_ref_53b09(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_RelativeDateTimeFormatter {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_RelativeDateTimeFormatter_ref_726e4(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_SimpleDateFormat {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_SimpleDateFormat_ref_4fbc9(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_UMemory {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_UMemory_ref_278ff(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_LocalizedNumberFormatter {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_LocalizedNumberFormatter_ref_5ad93(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr___empty_state_i8 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr___empty_state_i8_ref_f95a9(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_vector_u8 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_vector_u8_ref_31eef(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_vector_Chunk_02c54 {
    #[inline]
    pub unsafe fn new_shared_ptr_vector_Chunk_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_vector_Chunk_58304 {
    #[inline]
    pub unsafe fn new_shared_ptr_vector_Chunk_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_vector_Chunk_573a1 {
    #[inline]
    pub unsafe fn new_shared_ptr_vector_Chunk_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_vector_Chunk_7aec7 {
    #[inline]
    pub unsafe fn new_shared_ptr_vector_Chunk_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Duration {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Duration_ref_135ca(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Instant {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Instant_ref_18603(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_PlainDate {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_PlainDate_ref_9d90f(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_PlainDateTime_ref_0a10b(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_PlainMonthDay_ref_7d027(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_PlainTime {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_PlainTime_ref_88bfb(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_PlainYearMonth_ref_9e3a9(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_ZonedDateTime_ref_c8224(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Allocator_b4011 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Allocator_ref_27440(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_BackingStore_e6e27 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_BackingStore_ref_b2002(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Global_Value {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Global_Value_ref_a06da(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_TaskRunner_ref_d9fb6(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_WasmStreaming_ref_8c1c7(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_UniqueArray_const_u8_ref_ae562(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_CodeCacheForTesting {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_CodeCacheForTesting_ref_b8bf9(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_BackingStore_ref_97196(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_CompilationStatistics_ref_49ee7(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Counters {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Counters_ref_ff736(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Coverage {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Coverage_ref_0675e(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_DisplayNamesInternal {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_DisplayNamesInternal_ref_42f17(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_FutexManagedObjectWaitList {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_FutexManagedObjectWaitList_ref_cb6fe(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_IcuBreakIteratorWithText {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_IcuBreakIteratorWithText_ref_94282(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_OperationsBarrier {
    #[inline]
    pub unsafe fn new_shared_ptr_OperationsBarrier_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_PluralRulesInternal {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_PluralRulesInternal_ref_d7df2(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_JSHeapBroker {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_JSHeapBroker_ref_14e05(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_OsrHelper {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OsrHelper_ref_0a9f4(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Recorder_ref_eeebe(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_CompilationResultResolver {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_CompilationResultResolver_ref_c2047(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_FastApiData_array {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_FastApiData_array_ref_d7fa1(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_NativeModule_ref_dcb54(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_StreamingDecoder {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_StreamingDecoder_ref_aaf59(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_WasmModule_ref_3b1c6(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_WasmModuleCoverageData {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_WasmModuleCoverageData_ref_9970a(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_WasmWrapperHandle_ref_f6071(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_WireBytesStorage {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_WireBytesStorage_ref_153ea(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Recorder_1edf9 {
    #[inline]
    pub unsafe fn new_shared_ptr_Recorder_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_DefaultForegroundTaskRunner {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_DefaultForegroundTaskRunner_ref_f9d62(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_AsyncStackTrace_ref_93f5e(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn new_shared_ptr_EvaluateCallback_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_InjectedScript_ref_a46bb(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_InspectedContext_ref_a6850(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_StackFrame_ref_d892e(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_V8DebuggerBarrier_ref_5f4a4(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn new_shared_ptr_V8DebuggerScript_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_AsyncCallbacks {
    #[inline]
    pub unsafe fn new_shared_ptr_AsyncCallbacks_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_CancelToken {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_CancelToken_ref_73fe6(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_V8StackTraceImpl {
    #[inline]
    pub unsafe fn new_shared_ptr_V8StackTraceImpl_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_const_string {
    #[inline]
    pub unsafe fn new_string_0(__r: shared_ptr_string) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_const_WasmModule {
    #[inline]
    pub unsafe fn new_WasmModule_0(__r: shared_ptr_WasmModule) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn new_DefaultForegroundTaskRunner_0(__r: shared_ptr_DefaultForegroundTaskRunner) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut TaskRunner, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_BackingStoreBase {
    #[inline]
    pub unsafe fn __Cr_new_BackingStore_0_shared_ptr_BackingStore_ref_407_dc629(
        __r: __Cr_shared_ptr_BackingStore_e6e27,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut BackingStoreBase, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_BackingStore_0_shared_ptr_BackingStore_ref_407_8f401(
        __r: __Cr_shared_ptr_BackingStore_908c5,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut BackingStoreBase, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_CompilationResultResolver {
    #[inline]
    pub unsafe fn new_Resolver_0(__r: shared_ptr_Resolver) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut CompilationResultResolver, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn new_AsyncCompilationResolver_0_shared_ptr_AsyncCompilationResolver_ref(
        __r: shared_ptr_AsyncCompilationResolver,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut CompilationResultResolver, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_WireBytesStorage {
    #[inline]
    pub unsafe fn new_SectionBuffer_0(__r: shared_ptr_SectionBuffer) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut WireBytesStorage, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_bool {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_bool_ref_adaab(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<bool>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_const_i8_array {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_const_i8_array_ref_eac33(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null::<i8>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_const_string {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_const_string_ref_67e2b(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null::<string>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_const_vector_u8 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_const_vector_u8_ref_35982(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null::<vector_u8>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_const_PlainDate {
    #[inline]
    pub unsafe fn new_shared_ptr_const_PlainDate_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null::<PlainDate>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_const_ZonedDateTime {
    #[inline]
    pub unsafe fn new_shared_ptr_const_ZonedDateTime_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null::<ZonedDateTime>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_const_WasmModule {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_const_WasmModule_ref_c486a(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null::<WasmModule>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Platform {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Platform_ref_e57b6(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<crate::include::cppgc::platform::Platform>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_IncrementalMarkingSchedule_ref_e1443(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<IncrementalMarkingSchedule>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_BreakIterator {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_BreakIterator_ref_2bacf(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<BreakIterator>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Collator {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Collator_ref_e4325(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<Collator>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_DateIntervalFormat {
    #[inline]
    pub unsafe fn new_shared_ptr_DateIntervalFormat_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<DateIntervalFormat>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_ListFormatter {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_ListFormatter_ref_6a8fd(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<ListFormatter>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Locale {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Locale_ref_ed734(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<Locale>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_RelativeDateTimeFormatter {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_RelativeDateTimeFormatter_ref_69cc1(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<RelativeDateTimeFormatter>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_SimpleDateFormat {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_SimpleDateFormat_ref_cf16a(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<SimpleDateFormat>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_UMemory {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_UMemory_ref_22a06(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<UMemory>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_LocalizedNumberFormatter {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_LocalizedNumberFormatter_ref_ad9c5(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<LocalizedNumberFormatter>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_vector_u8 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_vector_u8_ref_651bd(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<vector_u8>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Duration {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Duration_ref_b6c8b(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<Duration>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Instant {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Instant_ref_ca078(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<Instant>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_PlainDate {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_PlainDate_ref_0fb4a(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<PlainDate>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_PlainDateTime_ref_64392(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<PlainDateTime>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_PlainMonthDay_ref_6af85(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<PlainMonthDay>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_PlainTime {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_PlainTime_ref_849c8(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<PlainTime>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_PlainYearMonth_ref_abe3f(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<PlainYearMonth>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_ZonedDateTime_ref_36812(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<ZonedDateTime>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Allocator_aebb4 {
    #[inline]
    pub unsafe fn new_shared_ptr_Allocator_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<Allocator>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Allocator_b4011 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Allocator_ref_b9865(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<ArrayBuffer_Allocator>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_BackingStore_e6e27 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_BackingStore_ref_6bc6e(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<crate::include::v8_array_buffer::BackingStore>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Global_Value {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Global_Value_ref_0b13e(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<Global_Value>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_TaskRunner_ref_f4865(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<TaskRunner>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_WasmStreaming_ref_981ef(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<WasmStreaming>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_UniqueArray_const_u8_ref_5f8b0(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<UniqueArray_const_u8>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_CodeCacheForTesting {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_CodeCacheForTesting_ref_56142(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<CodeCacheForTesting>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_BackingStore_ref_0b2c6(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<BackingStore>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_CompilationStatistics_ref_a1196(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<CompilationStatistics>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Counters {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Counters_ref_27093(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<Counters>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Coverage {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Coverage_ref_27b0d(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<Coverage>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_DisplayNamesInternal {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_DisplayNamesInternal_ref_e41b3(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<DisplayNamesInternal>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_FutexManagedObjectWaitList {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_FutexManagedObjectWaitList_ref_f8546(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<FutexManagedObjectWaitList>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_IcuBreakIteratorWithText {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_IcuBreakIteratorWithText_ref_3dc82(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<IcuBreakIteratorWithText>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_PluralRulesInternal {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_PluralRulesInternal_ref_110b0(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<PluralRulesInternal>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_WasmDispatchTableData {
    #[inline]
    pub unsafe fn new_shared_ptr_WasmDispatchTableData_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<WasmDispatchTableData>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_JSHeapBroker {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_JSHeapBroker_ref_2b957(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<JSHeapBroker>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_OsrHelper {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OsrHelper_ref_518d1(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<OsrHelper>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Recorder_ref_e49da(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<Recorder>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_CompilationResultResolver {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_CompilationResultResolver_ref_79f64(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<CompilationResultResolver>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_FastApiData_array {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_FastApiData_array_ref_e2c6b(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<FastApiData>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_NativeModule_ref_83802(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<NativeModule>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_SectionBuffer {
    #[inline]
    pub unsafe fn new_shared_ptr_SectionBuffer_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<StreamingDecoder_SectionBuffer>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_WasmModule_ref_4aa13(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<WasmModule>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_WasmModuleCoverageData {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_WasmModuleCoverageData_ref_40f97(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<WasmModuleCoverageData>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<WasmWrapperHandle>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_WireBytesStorage {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_WireBytesStorage_ref_0249e(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<WireBytesStorage>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_DefaultForegroundTaskRunner {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_DefaultForegroundTaskRunner_ref_2341d(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<DefaultForegroundTaskRunner>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn new_shared_ptr_DefaultJobState_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<DefaultJobState>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_DefaultWorkerThreadsTaskRunner {
    #[inline]
    pub unsafe fn new_shared_ptr_DefaultWorkerThreadsTaskRunner_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<DefaultWorkerThreadsTaskRunner>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_AsyncStackTrace_ref_f7b48(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<AsyncStackTrace>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_InjectedScript_ref_b687f(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<InjectedScript>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_InspectedContext_ref_96437(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<InspectedContext>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_StackFrame_ref_f5825(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<StackFrame>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_V8DebuggerBarrier_ref_41c47(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<V8DebuggerBarrier>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_CancelToken {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_CancelToken_ref_985b0(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<V8InspectorImpl_EvaluateScope_CancelToken>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_const_PlainDate {
    #[inline]
    pub unsafe fn new_PlainDate_0(__r: *mut shared_ptr_PlainDate) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<PlainDate>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_const_ZonedDateTime {
    #[inline]
    pub unsafe fn new_ZonedDateTime_0(__r: *mut shared_ptr_ZonedDateTime) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<ZonedDateTime>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_const_WasmModule {
    #[inline]
    pub unsafe fn new_WasmModule_0_418(__r: *mut shared_ptr_WasmModule) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<WasmModule>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Platform {
    #[inline]
    pub unsafe fn new_CppgcPlatformAdapter_0(__r: *mut shared_ptr_CppgcPlatformAdapter) -> Self {
        let this =
            Self { __ptr_: (*__r).__ptr_ as *mut crate::include::cppgc::platform::Platform, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<CppgcPlatformAdapter>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_UMemory {
    #[inline]
    pub unsafe fn new_Collator_0(__r: *mut shared_ptr_Collator) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut UMemory, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<Collator>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }

    #[inline]
    pub unsafe fn new_SimpleDateFormat_0(__r: *mut shared_ptr_SimpleDateFormat) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut UMemory, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<SimpleDateFormat>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }

    #[inline]
    pub unsafe fn new_LocalizedNumberFormatter_0(__r: *mut shared_ptr_LocalizedNumberFormatter) -> Self {
        let this = Self {
            __ptr_: if (*__r).__ptr_.is_null() {
                std::ptr::null_mut::<UMemory>()
            } else {
                ((*__r).__ptr_ as *mut u8).add(288) as *mut UMemory
            },
            __cntrl_: (*__r).__cntrl_,
        };
        (*__r).__ptr_ = std::ptr::null_mut::<LocalizedNumberFormatter>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Allocator_aebb4 {
    #[inline]
    pub unsafe fn new_DefaultInSandboxAllocator_0(__r: *mut shared_ptr_DefaultInSandboxAllocator) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut Allocator, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<DefaultInSandboxAllocator>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_BackingStoreBase {
    #[inline]
    pub unsafe fn new_BackingStore_0_418(__r: *mut __Cr_shared_ptr_BackingStore_e6e27) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut BackingStoreBase, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<crate::include::v8_array_buffer::BackingStore>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_CompilationResultResolver {
    #[inline]
    pub unsafe fn new_d7b2(__r: *mut shared_ptr_ee9b) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut CompilationResultResolver, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<AsyncInstantiateCompileResultResolver>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_WireBytesStorage {
    #[inline]
    pub unsafe fn new_NativeModuleWireBytesStorage_0(__r: *mut shared_ptr_NativeModuleWireBytesStorage) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut WireBytesStorage, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<NativeModuleWireBytesStorage>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_V8InspectorSession {
    #[inline]
    pub unsafe fn new_V8InspectorSessionImpl_0(__r: *mut shared_ptr_V8InspectorSessionImpl) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut V8InspectorSession, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<V8InspectorSessionImpl>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn new_Recorder_0(__r: weak_ptr_Recorder) -> Self {
        let this = Self {
            __ptr_: __r.__ptr_,
            __cntrl_: if !__r.__cntrl_.is_null() { __Cr_lock_ee4ed(__r.__cntrl_) } else { __r.__cntrl_ },
        };
        if this.__cntrl_.is_null() {
            __throw_bad_weak_ptr();
        }
        this
    }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn new_DefaultJobState_0(__r: weak_ptr_DefaultJobState) -> Self {
        let this = Self {
            __ptr_: __r.__ptr_,
            __cntrl_: if !__r.__cntrl_.is_null() { __Cr_lock_ee4ed(__r.__cntrl_) } else { __r.__cntrl_ },
        };
        if this.__cntrl_.is_null() {
            __throw_bad_weak_ptr();
        }
        this
    }
}

impl shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn new_AsyncStackTrace_0_weak_ptr_AsyncStackTrace_ref(__r: weak_ptr_AsyncStackTrace) -> Self {
        let this = Self {
            __ptr_: __r.__ptr_,
            __cntrl_: if !__r.__cntrl_.is_null() { __Cr_lock_ee4ed(__r.__cntrl_) } else { __r.__cntrl_ },
        };
        if this.__cntrl_.is_null() {
            __throw_bad_weak_ptr();
        }
        this
    }
}

impl shared_ptr_const_i8_array {
    #[inline]
    pub unsafe fn new_i8_array_0709(__r: *mut unique_ptr_i8_array) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_i8_ptr_822f>())
                    as *mut __shared_ptr_pointer_i8_ptr_822f,
                __shared_ptr_pointer_i8_ptr_822f::new(
                    (*__r).get(),
                    *unique_ptr_i8_array::get_deleter(__r),
                    rt::zeroed!(allocator_i8_array),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_i8_ptr_822f>()
        } as *mut __shared_weak_count;
        unique_ptr_i8_array::release(__r);
        this
    }
}

impl shared_ptr_const_PlainDate {
    #[inline]
    pub unsafe fn new_PlainDate_b078(__r: *mut unique_ptr_PlainDate) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_PlainDate_ptr_93a6>())
                    as *mut __shared_ptr_pointer_PlainDate_ptr_93a6,
                __shared_ptr_pointer_PlainDate_ptr_93a6::new(
                    (*__r).get(),
                    *unique_ptr_PlainDate::get_deleter(__r),
                    rt::zeroed!(allocator_PlainDate),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_PlainDate_ptr_93a6>()
        } as *mut __shared_weak_count;
        unique_ptr_PlainDate::release(__r);
        this
    }
}

impl shared_ptr_const_ZonedDateTime {
    #[inline]
    pub unsafe fn new_ZonedDateTime_39e0(__r: *mut unique_ptr_ZonedDateTime) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_2e3b>()) as *mut __shared_ptr_pointer_2e3b,
                __shared_ptr_pointer_2e3b::new(
                    (*__r).get(),
                    *unique_ptr_ZonedDateTime::get_deleter(__r),
                    rt::zeroed!(allocator_ZonedDateTime),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_2e3b>()
        } as *mut __shared_weak_count;
        unique_ptr_ZonedDateTime::release(__r);
        this
    }
}

impl shared_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn new_1dc4(__r: *mut unique_ptr_IncrementalMarkingSchedule) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_62d0>()) as *mut __shared_ptr_pointer_62d0,
                __shared_ptr_pointer_62d0::new(
                    (*__r).get(),
                    *unique_ptr_IncrementalMarkingSchedule::get_deleter(__r),
                    rt::zeroed!(allocator_IncrementalMarkingSchedule),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_62d0>()
        } as *mut __shared_weak_count;
        unique_ptr_IncrementalMarkingSchedule::release(__r);
        this
    }
}

impl shared_ptr_BreakIterator {
    #[inline]
    pub unsafe fn new_BreakIterator_cb2a(__r: *mut unique_ptr_BreakIterator) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_0a70>()) as *mut __shared_ptr_pointer_0a70,
                __shared_ptr_pointer_0a70::new(
                    (*__r).get(),
                    *unique_ptr_BreakIterator::get_deleter(__r),
                    rt::zeroed!(allocator_BreakIterator),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_0a70>()
        } as *mut __shared_weak_count;
        unique_ptr_BreakIterator::release(__r);
        this
    }
}

impl shared_ptr_Collator {
    #[inline]
    pub unsafe fn new_Collator_d3ae(__r: *mut unique_ptr_Collator) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Collator_ptr_0828>())
                    as *mut __shared_ptr_pointer_Collator_ptr_0828,
                __shared_ptr_pointer_Collator_ptr_0828::new(
                    (*__r).get(),
                    *unique_ptr_Collator::get_deleter(__r),
                    rt::zeroed!(allocator_Collator),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_Collator_ptr_0828>()
        } as *mut __shared_weak_count;
        unique_ptr_Collator::release(__r);
        this
    }
}

impl shared_ptr_DateIntervalFormat {
    #[inline]
    pub unsafe fn new_abef(__r: *mut unique_ptr_DateIntervalFormat) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_71ef>()) as *mut __shared_ptr_pointer_71ef,
                __shared_ptr_pointer_71ef::new(
                    (*__r).get(),
                    *unique_ptr_DateIntervalFormat::get_deleter(__r),
                    rt::zeroed!(allocator_DateIntervalFormat),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_71ef>()
        } as *mut __shared_weak_count;
        unique_ptr_DateIntervalFormat::release(__r);
        this
    }
}

impl shared_ptr_SimpleDateFormat {
    #[inline]
    pub unsafe fn new_SimpleDateFormat_9da7(__r: *mut unique_ptr_SimpleDateFormat) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_9833>()) as *mut __shared_ptr_pointer_9833,
                __shared_ptr_pointer_9833::new(
                    (*__r).get(),
                    *unique_ptr_SimpleDateFormat::get_deleter(__r),
                    rt::zeroed!(allocator_SimpleDateFormat),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_9833>()
        } as *mut __shared_weak_count;
        unique_ptr_SimpleDateFormat::release(__r);
        this
    }
}

impl shared_ptr_Duration {
    #[inline]
    pub unsafe fn new_Duration_87e5(__r: *mut unique_ptr_Duration) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Duration_ptr_5809>())
                    as *mut __shared_ptr_pointer_Duration_ptr_5809,
                __shared_ptr_pointer_Duration_ptr_5809::new(
                    (*__r).get(),
                    *unique_ptr_Duration::get_deleter(__r),
                    rt::zeroed!(allocator_Duration),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_Duration_ptr_5809>()
        } as *mut __shared_weak_count;
        unique_ptr_Duration::release(__r);
        this
    }
}

impl shared_ptr_Instant {
    #[inline]
    pub unsafe fn new_Instant_default_delete_Instant_0(__r: *mut unique_ptr_Instant) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Instant_ptr_822d>())
                    as *mut __shared_ptr_pointer_Instant_ptr_822d,
                __shared_ptr_pointer_Instant_ptr_822d::new(
                    (*__r).get(),
                    *unique_ptr_Instant::get_deleter(__r),
                    rt::zeroed!(allocator_Instant),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_Instant_ptr_822d>()
        } as *mut __shared_weak_count;
        unique_ptr_Instant::release(__r);
        this
    }
}

impl shared_ptr_PlainDate {
    #[inline]
    pub unsafe fn new_PlainDate_3eba(__r: *mut unique_ptr_PlainDate) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_PlainDate_ptr_93a6>())
                    as *mut __shared_ptr_pointer_PlainDate_ptr_93a6,
                __shared_ptr_pointer_PlainDate_ptr_93a6::new(
                    (*__r).get(),
                    *unique_ptr_PlainDate::get_deleter(__r),
                    rt::zeroed!(allocator_PlainDate),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_PlainDate_ptr_93a6>()
        } as *mut __shared_weak_count;
        unique_ptr_PlainDate::release(__r);
        this
    }
}

impl shared_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn new_PlainDateTime_54bc(__r: *mut unique_ptr_PlainDateTime) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_7b24>()) as *mut __shared_ptr_pointer_7b24,
                __shared_ptr_pointer_7b24::new(
                    (*__r).get(),
                    *unique_ptr_PlainDateTime::get_deleter(__r),
                    rt::zeroed!(allocator_PlainDateTime),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_7b24>()
        } as *mut __shared_weak_count;
        unique_ptr_PlainDateTime::release(__r);
        this
    }
}

impl shared_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn new_PlainMonthDay_1a24(__r: *mut unique_ptr_PlainMonthDay) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_d801>()) as *mut __shared_ptr_pointer_d801,
                __shared_ptr_pointer_d801::new(
                    (*__r).get(),
                    *unique_ptr_PlainMonthDay::get_deleter(__r),
                    rt::zeroed!(allocator_PlainMonthDay),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_d801>()
        } as *mut __shared_weak_count;
        unique_ptr_PlainMonthDay::release(__r);
        this
    }
}

impl shared_ptr_PlainTime {
    #[inline]
    pub unsafe fn new_PlainTime_31b3(__r: *mut unique_ptr_PlainTime) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_PlainTime_ptr_8013>())
                    as *mut __shared_ptr_pointer_PlainTime_ptr_8013,
                __shared_ptr_pointer_PlainTime_ptr_8013::new(
                    (*__r).get(),
                    *unique_ptr_PlainTime::get_deleter(__r),
                    rt::zeroed!(allocator_PlainTime),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_PlainTime_ptr_8013>()
        } as *mut __shared_weak_count;
        unique_ptr_PlainTime::release(__r);
        this
    }
}

impl shared_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn new_PlainYearMonth_eaf8(__r: *mut unique_ptr_PlainYearMonth) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_97fc>()) as *mut __shared_ptr_pointer_97fc,
                __shared_ptr_pointer_97fc::new(
                    (*__r).get(),
                    *unique_ptr_PlainYearMonth::get_deleter(__r),
                    rt::zeroed!(allocator_PlainYearMonth),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_97fc>()
        } as *mut __shared_weak_count;
        unique_ptr_PlainYearMonth::release(__r);
        this
    }
}

impl shared_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn new_ZonedDateTime_c8de(__r: *mut unique_ptr_ZonedDateTime) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_2e3b>()) as *mut __shared_ptr_pointer_2e3b,
                __shared_ptr_pointer_2e3b::new(
                    (*__r).get(),
                    *unique_ptr_ZonedDateTime::get_deleter(__r),
                    rt::zeroed!(allocator_ZonedDateTime),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_2e3b>()
        } as *mut __shared_weak_count;
        unique_ptr_ZonedDateTime::release(__r);
        this
    }
}

impl shared_ptr_PageAllocator {
    #[inline]
    pub unsafe fn new_8618(__r: *mut unique_ptr_VirtualAddressSpacePageAllocator) -> Self {
        let mut this =
            Self { __ptr_: (*__r).get() as *mut PageAllocator, __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_91e1>()) as *mut __shared_ptr_pointer_91e1,
                __shared_ptr_pointer_91e1::new(
                    (*__r).get(),
                    *unique_ptr_VirtualAddressSpacePageAllocator::get_deleter(__r),
                    rt::zeroed!(allocator_VirtualAddressSpacePageAllocator),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_91e1>()
        } as *mut __shared_weak_count;
        unique_ptr_VirtualAddressSpacePageAllocator::release(__r);
        this
    }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn new_BackingStore_f7ca(__r: *mut __Cr_unique_ptr_BackingStore_43bf7) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_BackingStore_ptr_3c1f>())
                    as *mut __shared_ptr_pointer_BackingStore_ptr_3c1f,
                __shared_ptr_pointer_BackingStore_ptr_3c1f::new(
                    (*__r).get(),
                    *__Cr_unique_ptr_BackingStore_43bf7::get_deleter(__r),
                    rt::zeroed!(allocator_BackingStore),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_BackingStore_ptr_3c1f>()
        } as *mut __shared_weak_count;
        __Cr_unique_ptr_BackingStore_43bf7::release(__r);
        this
    }
}

impl shared_ptr_Coverage {
    #[inline]
    pub unsafe fn new_Coverage_99e2(__r: *mut unique_ptr_Coverage) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Coverage_ptr_c6c3>())
                    as *mut __shared_ptr_pointer_Coverage_ptr_c6c3,
                __shared_ptr_pointer_Coverage_ptr_c6c3::new(
                    (*__r).get(),
                    *unique_ptr_Coverage::get_deleter(__r),
                    rt::zeroed!(allocator_Coverage),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_Coverage_ptr_c6c3>()
        } as *mut __shared_weak_count;
        unique_ptr_Coverage::release(__r);
        this
    }
}

impl shared_ptr_PluralRulesInternal {
    #[inline]
    pub unsafe fn new_63bb(__r: *mut unique_ptr_PluralRulesInternal) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_ac3c>()) as *mut __shared_ptr_pointer_ac3c,
                __shared_ptr_pointer_ac3c::new(
                    (*__r).get(),
                    *unique_ptr_PluralRulesInternal::get_deleter(__r),
                    rt::zeroed!(allocator_PluralRulesInternal),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_ac3c>()
        } as *mut __shared_weak_count;
        unique_ptr_PluralRulesInternal::release(__r);
        this
    }
}

impl shared_ptr_StreamingDecoder {
    #[inline]
    pub unsafe fn new_StreamingDecoder_9f63(__r: *mut unique_ptr_StreamingDecoder) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_5c71>()) as *mut __shared_ptr_pointer_5c71,
                __shared_ptr_pointer_5c71::new(
                    (*__r).get(),
                    *unique_ptr_StreamingDecoder::get_deleter(__r),
                    rt::zeroed!(allocator_StreamingDecoder),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_5c71>()
        } as *mut __shared_weak_count;
        unique_ptr_StreamingDecoder::release(__r);
        this
    }
}

impl shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn new_V8DebuggerScript_bc38(__r: *mut unique_ptr_V8DebuggerScript) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_7016>()) as *mut __shared_ptr_pointer_7016,
                __shared_ptr_pointer_7016::new(
                    (*__r).get(),
                    *unique_ptr_V8DebuggerScript::get_deleter(__r),
                    rt::zeroed!(allocator_V8DebuggerScript),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_7016>()
        } as *mut __shared_weak_count;
        unique_ptr_V8DebuggerScript::release(__r);
        this
    }
}

impl shared_ptr_V8StackTraceImpl {
    #[inline]
    pub unsafe fn new_V8StackTraceImpl_7a75(__r: *mut unique_ptr_V8StackTraceImpl) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_d3b9>()) as *mut __shared_ptr_pointer_d3b9,
                __shared_ptr_pointer_d3b9::new(
                    (*__r).get(),
                    *unique_ptr_V8StackTraceImpl::get_deleter(__r),
                    rt::zeroed!(allocator_V8StackTraceImpl),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_d3b9>()
        } as *mut __shared_weak_count;
        unique_ptr_V8StackTraceImpl::release(__r);
        this
    }
}

impl shared_ptr_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_const_i8_array {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_const_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_const_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_const_PlainDate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_const_ZonedDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_const_WasmModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Platform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_BreakIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Collator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_DateIntervalFormat {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_ListFormatter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Locale {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_RelativeDateTimeFormatter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_SimpleDateFormat {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_UMemory {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_LocalizedNumberFormatter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr___empty_state_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_vector_Chunk_02c54 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_vector_Chunk_58304 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_vector_Chunk_573a1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_vector_Chunk_7aec7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Duration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Instant {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_PlainDate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_PlainTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Allocator_aebb4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Allocator_b4011 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_BackingStore_e6e27 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Global_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_PageAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Resolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_AsyncCompilationResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_ee9b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_CodeCacheForTesting {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_CppgcPlatformAdapter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_DefaultInSandboxAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_BackingStoreBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Counters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Coverage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_DisplayNamesInternal {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_FutexManagedObjectWaitList {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_IcuBreakIteratorWithText {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_OperationsBarrier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_PluralRulesInternal {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_WasmDispatchTableData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_JSHeapBroker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_OsrHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_NativeModuleWireBytesStorage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_CompilationResultResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_FastApiData_array {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_SectionBuffer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_StreamingDecoder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_WasmModuleCoverageData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_WireBytesStorage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Recorder_1edf9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_DefaultForegroundTaskRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_DefaultWorkerThreadsTaskRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_AsyncCallbacks {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_CancelToken {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_V8StackTraceImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_vector_u8 {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_vector_u8_ref_2e7d0(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_vector_u8_ref_31eef(__r)).0, this);
        this
    }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_NativeModule_ref_3651c(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_NativeModule_ref_dcb54(__r)).0, this);
        this
    }
}

impl __Cr_shared_ptr_Recorder_1edf9 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_shared_ptr_Recorder_ref(__r)).0, this);
        this
    }
}

impl shared_ptr_DefaultForegroundTaskRunner {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_DefaultForegroundTaskRunner_ref_f9d62(__r)).0, this);
        this
    }
}

impl shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_InjectedScript_ref_3244e(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_InjectedScript_ref_a46bb(__r)).0, this);
        this
    }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_InspectedContext_ref_ca792(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_InspectedContext_ref_a6850(__r)).0, this);
        this
    }
}

impl shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_shared_ptr_V8DebuggerScript_ref(__r)).0, this);
        this
    }
}

impl shared_ptr_bool {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_bool_ref_adaab(__r)).0, this);
        this
    }
}

impl shared_ptr_const_i8_array {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_const_i8_array_ref_eac33(__r)).0, this);
        this
    }
}

impl shared_ptr_const_PlainDate {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_shared_ptr_const_PlainDate_ref(__r)).0, this);
        this
    }
}

impl shared_ptr_const_ZonedDateTime {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_shared_ptr_const_ZonedDateTime_ref(__r)).0, this);
        this
    }
}

impl shared_ptr_const_WasmModule {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_const_WasmModule_ref_c486a(__r)).0, this);
        this
    }
}

impl shared_ptr_UMemory {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_UMemory_ref_22a06(__r)).0, this);
        this
    }
}

impl shared_ptr_vector_u8 {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_vector_u8_ref_28011(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_vector_u8_ref_651bd(__r)).0, this);
        this
    }
}

impl shared_ptr_PlainTime {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_PlainTime_ref_849c8(__r)).0, this);
        this
    }
}

impl __Cr_shared_ptr_Allocator_aebb4 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_shared_ptr_Allocator_ref(__r)).0, this);
        this
    }
}

impl __Cr_shared_ptr_Allocator_b4011 {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_Allocator_ref_efcd9(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_Allocator_ref_b9865(__r)).0, this);
        this
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_TaskRunner_ref_f4865(__r)).0, this);
        this
    }
}

impl shared_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_WasmStreaming_ref_981ef(__r)).0, this);
        this
    }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(__r)).0, this);
        this
    }
}

impl shared_ptr_Counters {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_Counters_ref_27093(__r)).0, this);
        this
    }
}

impl shared_ptr_JSHeapBroker {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_JSHeapBroker_ref_2b957(__r)).0, this);
        this
    }
}

impl shared_ptr_OsrHelper {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_OsrHelper_ref_518d1(__r)).0, this);
        this
    }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_Recorder_ref_e49da(__r)).0, this);
        this
    }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_NativeModule_ref_b74f8(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_NativeModule_ref_83802(__r)).0, this);
        this
    }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_WasmModule_ref_7050f(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_WasmModule_ref_4aa13(__r)).0, this);
        this
    }
}

impl shared_ptr_WasmModuleCoverageData {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_WasmModuleCoverageData_ref_40f97(__r)).0, this);
        this
    }
}

impl shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(__r)).0, this);
        this
    }
}

impl shared_ptr_WireBytesStorage {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_WireBytesStorage_ref_0249e(__r)).0, this);
        this
    }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_shared_ptr_DefaultJobState_ref(__r)).0, this);
        this
    }
}

impl shared_ptr_DefaultWorkerThreadsTaskRunner {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_shared_ptr_DefaultWorkerThreadsTaskRunner_ref(__r)).0, this);
        this
    }
}

impl shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_AsyncStackTrace_ref_f7b48(__r)).0, this);
        this
    }
}

impl shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_InjectedScript_ref_510aa(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_InjectedScript_ref_b687f(__r)).0, this);
        this
    }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_InspectedContext_ref_20f64(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_InspectedContext_ref_96437(__r)).0, this);
        this
    }
}

impl shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_StackFrame_ref_f5825(__r)).0, this);
        this
    }
}

impl shared_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_V8DebuggerBarrier_ref_41c47(__r)).0, this);
        this
    }
}

impl __Cr_shared_ptr_Allocator_aebb4 {
    #[inline]
    pub unsafe fn op_assign_DefaultInSandboxAllocator_0(
        this: *mut Self,
        __r: *mut shared_ptr_DefaultInSandboxAllocator,
    ) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_DefaultInSandboxAllocator_0(__r)).0, this);
        this
    }
}

impl shared_ptr_const_i8_array {
    #[inline]
    pub unsafe fn op_assign_i8_array_1f88(this: *mut Self, __r: *mut unique_ptr_i8_array) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_i8_array_0709(__r)).0, this);
        this
    }
}

impl shared_ptr_const_PlainDate {
    #[inline]
    pub unsafe fn op_assign_PlainDate_39d3(this: *mut Self, __r: *mut unique_ptr_PlainDate) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_PlainDate_b078(__r)).0, this);
        this
    }
}

impl shared_ptr_const_ZonedDateTime {
    #[inline]
    pub unsafe fn op_assign_ZonedDateTime_f263(this: *mut Self, __r: *mut unique_ptr_ZonedDateTime) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_ZonedDateTime_39e0(__r)).0, this);
        this
    }
}

impl shared_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn op_assign_24fa(this: *mut Self, __r: *mut unique_ptr_IncrementalMarkingSchedule) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_1dc4(__r)).0, this);
        this
    }
}

impl shared_ptr_PageAllocator {
    #[inline]
    pub unsafe fn op_assign_45ea(this: *mut Self, __r: *mut unique_ptr_VirtualAddressSpacePageAllocator) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_8618(__r)).0, this);
        this
    }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn op_assign_BackingStore_4c23(
        this: *mut Self,
        __r: *mut __Cr_unique_ptr_BackingStore_43bf7,
    ) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_BackingStore_f7ca(__r)).0, this);
        this
    }
}

impl shared_ptr_StreamingDecoder {
    #[inline]
    pub unsafe fn op_assign_StreamingDecoder_a862(this: *mut Self, __r: *mut unique_ptr_StreamingDecoder) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_StreamingDecoder_9f63(__r)).0, this);
        this
    }
}

impl shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn op_assign_V8DebuggerScript_c62d(this: *mut Self, __r: *mut unique_ptr_V8DebuggerScript) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_V8DebuggerScript_bc38(__r)).0, this);
        this
    }
}

impl shared_ptr_V8StackTraceImpl {
    #[inline]
    pub unsafe fn op_assign_V8StackTraceImpl_91af(this: *mut Self, __r: *mut unique_ptr_V8StackTraceImpl) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_V8StackTraceImpl_7a75(__r)).0, this);
        this
    }
}

impl shared_ptr_bool {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_bool_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_const_i8_array {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_const_i8_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_const_PlainDate {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_const_PlainDate_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_const_ZonedDateTime {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_const_ZonedDateTime_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_const_WasmModule {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_const_WasmModule_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_IncrementalMarkingSchedule_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_UMemory {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_UMemory_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr___empty_state_i8 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap___empty_state_i8_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_vector_u8 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_vector_u8_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_PlainTime {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_PlainTime_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl __Cr_shared_ptr_Allocator_aebb4 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        __Cr_swap_Allocator_ptr_Allocator_ptr_ref_Allocator_ptr_ref_41_e091c(
            &raw mut (*this).__ptr_,
            &raw mut (*__r).__ptr_,
        );
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl __Cr_shared_ptr_Allocator_b4011 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        __Cr_swap_Allocator_ptr_Allocator_ptr_ref_Allocator_ptr_ref_41_7c798(
            &raw mut (*this).__ptr_,
            &raw mut (*__r).__ptr_,
        );
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_PageAllocator {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_PageAllocator_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_TaskRunner_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_WasmStreaming_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_UniqueArray_const_u8_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_BackingStore_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_CompilationStatistics_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_Counters {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_Counters_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_JSHeapBroker {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_JSHeapBroker_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_OsrHelper {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_OsrHelper_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        __Cr_swap_Recorder_ptr_Recorder_ptr_ref_Recorder_ptr_ref_41_17b1d(
            &raw mut (*this).__ptr_,
            &raw mut (*__r).__ptr_,
        );
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_NativeModule_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_StreamingDecoder {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_StreamingDecoder_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_WasmModule_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_WasmModuleCoverageData {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_WasmModuleCoverageData_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_WasmWrapperHandle_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_WireBytesStorage {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_WireBytesStorage_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl __Cr_shared_ptr_Recorder_1edf9 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        __Cr_swap_Recorder_ptr_Recorder_ptr_ref_Recorder_ptr_ref_41_9e2f3(
            &raw mut (*this).__ptr_,
            &raw mut (*__r).__ptr_,
        );
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_DefaultForegroundTaskRunner {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_DefaultForegroundTaskRunner_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_DefaultJobState_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_DefaultWorkerThreadsTaskRunner {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_3b88(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_AsyncStackTrace_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_EvaluateCallback_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_InjectedScript_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_InspectedContext_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_StackFrame_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_V8DebuggerBarrier_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_V8DebuggerScript_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_CancelToken {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_CancelToken_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_V8StackTraceImpl {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_V8StackTraceImpl_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_bool {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl __Cr_shared_ptr_Allocator_aebb4 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr_PageAllocator {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr_JSHeapBroker {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr___empty_state_i8 {
    #[inline]
    pub unsafe fn reset___empty_state_i8_0(this: *mut Self, __p: *mut __empty_state_i8) {
        Self::swap(&mut rt::scoped(Self::new___empty_state_i8_0(__p)).0, this);
    }
}

impl shared_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn reset_CompilationStatistics_0(this: *mut Self, __p: *mut CompilationStatistics) {
        Self::swap(&mut rt::scoped(Self::new_CompilationStatistics_0(__p)).0, this);
    }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn reset_NativeModule_0(this: *mut Self, __p: *mut NativeModule) {
        Self::swap(&mut rt::scoped(Self::new_NativeModule_0(__p)).0, this);
    }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn reset_InspectedContext_0(this: *mut Self, __p: *mut InspectedContext) {
        Self::swap(&mut rt::scoped(Self::new_InspectedContext_0(__p)).0, this);
    }
}

impl shared_ptr_CancelToken {
    #[inline]
    pub unsafe fn reset_CancelToken_0(this: *mut Self, __p: *mut V8InspectorImpl_EvaluateScope_CancelToken) {
        Self::swap(&mut rt::scoped(Self::new_CancelToken_0(__p)).0, this);
    }
}

impl shared_ptr_bool {
    #[inline]
    pub unsafe fn get(self) -> *mut bool { self.__ptr_ }
}

impl shared_ptr_const_i8_array {
    #[inline]
    pub unsafe fn get(self) -> *const i8 { self.__ptr_ }
}

impl shared_ptr_const_PlainDate {
    #[inline]
    pub unsafe fn get(self) -> *const PlainDate { self.__ptr_ }
}

impl shared_ptr_const_ZonedDateTime {
    #[inline]
    pub unsafe fn get(self) -> *const ZonedDateTime { self.__ptr_ }
}

impl shared_ptr_const_WasmModule {
    #[inline]
    pub unsafe fn get(self) -> *const WasmModule { self.__ptr_ }
}

impl shared_ptr_Platform {
    #[inline]
    pub unsafe fn get(self) -> *mut crate::include::cppgc::platform::Platform { self.__ptr_ }
}

impl shared_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn get(self) -> *mut IncrementalMarkingSchedule { self.__ptr_ }
}

impl shared_ptr_BreakIterator {
    #[inline]
    pub unsafe fn get(self) -> *mut BreakIterator { self.__ptr_ }
}

impl shared_ptr_Collator {
    #[inline]
    pub unsafe fn get(self) -> *mut Collator { self.__ptr_ }
}

impl shared_ptr_DateIntervalFormat {
    #[inline]
    pub unsafe fn get(self) -> *mut DateIntervalFormat { self.__ptr_ }
}

impl shared_ptr_ListFormatter {
    #[inline]
    pub unsafe fn get(self) -> *mut ListFormatter { self.__ptr_ }
}

impl shared_ptr_Locale {
    #[inline]
    pub unsafe fn get(self) -> *mut Locale { self.__ptr_ }
}

impl shared_ptr_RelativeDateTimeFormatter {
    #[inline]
    pub unsafe fn get(self) -> *mut RelativeDateTimeFormatter { self.__ptr_ }
}

impl shared_ptr_SimpleDateFormat {
    #[inline]
    pub unsafe fn get(self) -> *mut SimpleDateFormat { self.__ptr_ }
}

impl shared_ptr_UMemory {
    #[inline]
    pub unsafe fn get(self) -> *mut UMemory { self.__ptr_ }
}

impl shared_ptr_LocalizedNumberFormatter {
    #[inline]
    pub unsafe fn get(self) -> *mut LocalizedNumberFormatter { self.__ptr_ }
}

impl shared_ptr___empty_state_i8 {
    #[inline]
    pub unsafe fn get(self) -> *mut __empty_state_i8 { self.__ptr_ }
}

impl shared_ptr_Duration {
    #[inline]
    pub unsafe fn get(self) -> *mut Duration { self.__ptr_ }
}

impl shared_ptr_Instant {
    #[inline]
    pub unsafe fn get(self) -> *mut Instant { self.__ptr_ }
}

impl shared_ptr_PlainDate {
    #[inline]
    pub unsafe fn get(self) -> *mut PlainDate { self.__ptr_ }
}

impl shared_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn get(self) -> *mut PlainDateTime { self.__ptr_ }
}

impl shared_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn get(self) -> *mut PlainMonthDay { self.__ptr_ }
}

impl shared_ptr_PlainTime {
    #[inline]
    pub unsafe fn get(self) -> *mut PlainTime { self.__ptr_ }
}

impl shared_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn get(self) -> *mut PlainYearMonth { self.__ptr_ }
}

impl shared_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn get(self) -> *mut ZonedDateTime { self.__ptr_ }
}

impl __Cr_shared_ptr_Allocator_aebb4 {
    #[inline]
    pub unsafe fn get(self) -> *mut Allocator { self.__ptr_ }
}

impl __Cr_shared_ptr_Allocator_b4011 {
    #[inline]
    pub unsafe fn get(self) -> *mut ArrayBuffer_Allocator { self.__ptr_ }
}

impl shared_ptr_PageAllocator {
    #[inline]
    pub unsafe fn get(self) -> *mut PageAllocator { self.__ptr_ }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn get(self) -> *mut TaskRunner { self.__ptr_ }
}

impl shared_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn get(self) -> *mut WasmStreaming { self.__ptr_ }
}

impl shared_ptr_UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn get(self) -> *mut UniqueArray_const_u8 { self.__ptr_ }
}

impl shared_ptr_CodeCacheForTesting {
    #[inline]
    pub unsafe fn get(self) -> *mut CodeCacheForTesting { self.__ptr_ }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn get(self) -> *mut BackingStore { self.__ptr_ }
}

impl shared_ptr_BackingStoreBase {
    #[inline]
    pub unsafe fn get(self) -> *mut BackingStoreBase { self.__ptr_ }
}

impl shared_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn get(self) -> *mut CompilationStatistics { self.__ptr_ }
}

impl shared_ptr_Counters {
    #[inline]
    pub unsafe fn get(self) -> *mut Counters { self.__ptr_ }
}

impl shared_ptr_DisplayNamesInternal {
    #[inline]
    pub unsafe fn get(self) -> *mut DisplayNamesInternal { self.__ptr_ }
}

impl shared_ptr_FutexManagedObjectWaitList {
    #[inline]
    pub unsafe fn get(self) -> *mut FutexManagedObjectWaitList { self.__ptr_ }
}

impl shared_ptr_IcuBreakIteratorWithText {
    #[inline]
    pub unsafe fn get(self) -> *mut IcuBreakIteratorWithText { self.__ptr_ }
}

impl shared_ptr_PluralRulesInternal {
    #[inline]
    pub unsafe fn get(self) -> *mut PluralRulesInternal { self.__ptr_ }
}

impl shared_ptr_WasmDispatchTableData {
    #[inline]
    pub unsafe fn get(self) -> *mut WasmDispatchTableData { self.__ptr_ }
}

impl shared_ptr_JSHeapBroker {
    #[inline]
    pub unsafe fn get(self) -> *mut JSHeapBroker { self.__ptr_ }
}

impl shared_ptr_OsrHelper {
    #[inline]
    pub unsafe fn get(self) -> *mut OsrHelper { self.__ptr_ }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn get(self) -> *mut NativeModule { self.__ptr_ }
}

impl shared_ptr_SectionBuffer {
    #[inline]
    pub unsafe fn get(self) -> *mut StreamingDecoder_SectionBuffer { self.__ptr_ }
}

impl shared_ptr_StreamingDecoder {
    #[inline]
    pub unsafe fn get(self) -> *mut StreamingDecoder { self.__ptr_ }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn get(self) -> *mut WasmModule { self.__ptr_ }
}

impl shared_ptr_WasmModuleCoverageData {
    #[inline]
    pub unsafe fn get(self) -> *mut WasmModuleCoverageData { self.__ptr_ }
}

impl shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn get(self) -> *mut WasmWrapperHandle { self.__ptr_ }
}

impl shared_ptr_WireBytesStorage {
    #[inline]
    pub unsafe fn get(self) -> *mut WireBytesStorage { self.__ptr_ }
}

impl __Cr_shared_ptr_Recorder_1edf9 {
    #[inline]
    pub unsafe fn get(self) -> *mut crate::include::v8_metrics::Recorder { self.__ptr_ }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn get(self) -> *mut DefaultJobState { self.__ptr_ }
}

impl shared_ptr_DefaultWorkerThreadsTaskRunner {
    #[inline]
    pub unsafe fn get(self) -> *mut DefaultWorkerThreadsTaskRunner { self.__ptr_ }
}

impl shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn get(self) -> *mut AsyncStackTrace { self.__ptr_ }
}

impl shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn get(self) -> *mut EvaluateCallback { self.__ptr_ }
}

impl shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn get(self) -> *mut InjectedScript { self.__ptr_ }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn get(self) -> *mut InspectedContext { self.__ptr_ }
}

impl shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn get(self) -> *mut StackFrame { self.__ptr_ }
}

impl shared_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn get(self) -> *mut V8DebuggerBarrier { self.__ptr_ }
}

impl shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn get(self) -> *mut V8DebuggerScript { self.__ptr_ }
}

impl shared_ptr_AsyncCallbacks {
    #[inline]
    pub unsafe fn get(self) -> *mut V8HeapProfilerAgentImpl_AsyncCallbacks { self.__ptr_ }
}

impl shared_ptr_CancelToken {
    #[inline]
    pub unsafe fn get(self) -> *mut V8InspectorImpl_EvaluateScope_CancelToken { self.__ptr_ }
}

impl shared_ptr_V8StackTraceImpl {
    #[inline]
    pub unsafe fn get(self) -> *mut V8StackTraceImpl { self.__ptr_ }
}

impl shared_ptr_bool {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut bool { self.__ptr_ }
}

impl shared_ptr_const_string {
    #[inline]
    pub unsafe fn op_deref(self) -> *const string { self.__ptr_ }
}

impl shared_ptr_const_vector_u8 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const vector_u8 { self.__ptr_ }
}

impl shared_ptr_Collator {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Collator { self.__ptr_ }
}

impl shared_ptr_Locale {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Locale { self.__ptr_ }
}

impl shared_ptr_SimpleDateFormat {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut SimpleDateFormat { self.__ptr_ }
}

impl shared_ptr_LocalizedNumberFormatter {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut LocalizedNumberFormatter { self.__ptr_ }
}

impl shared_ptr_string {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut string { self.__ptr_ }
}

impl shared_ptr_vector_u8 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut vector_u8 { self.__ptr_ }
}

impl __Cr_shared_ptr_vector_Chunk_02c54 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_vector_Chunk_9d677 { self.__ptr_ }
}

impl __Cr_shared_ptr_vector_Chunk_58304 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_vector_Chunk_a85c2 { self.__ptr_ }
}

impl __Cr_shared_ptr_vector_Chunk_573a1 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_vector_Chunk_72ce0 { self.__ptr_ }
}

impl __Cr_shared_ptr_vector_Chunk_7aec7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut __Cr_vector_Chunk_c13ac { self.__ptr_ }
}

impl shared_ptr_Duration {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Duration { self.__ptr_ }
}

impl shared_ptr_Instant {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Instant { self.__ptr_ }
}

impl shared_ptr_PlainDate {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut PlainDate { self.__ptr_ }
}

impl shared_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut PlainDateTime { self.__ptr_ }
}

impl shared_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut PlainMonthDay { self.__ptr_ }
}

impl shared_ptr_PlainTime {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut PlainTime { self.__ptr_ }
}

impl shared_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut PlainYearMonth { self.__ptr_ }
}

impl shared_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ZonedDateTime { self.__ptr_ }
}

impl shared_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut CompilationStatistics { self.__ptr_ }
}

impl shared_ptr_OsrHelper {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut OsrHelper { self.__ptr_ }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut NativeModule { self.__ptr_ }
}

impl shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut StackFrame { self.__ptr_ }
}

impl shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut V8DebuggerScript { self.__ptr_ }
}

impl shared_ptr_const_WasmModule {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const WasmModule { self.__ptr_ }
}

impl shared_ptr_Platform {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut crate::include::cppgc::platform::Platform { self.__ptr_ }
}

impl shared_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut IncrementalMarkingSchedule { self.__ptr_ }
}

impl shared_ptr_string {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut string { self.__ptr_ }
}

impl shared_ptr_vector_u8 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut vector_u8 { self.__ptr_ }
}

impl __Cr_shared_ptr_vector_Chunk_02c54 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_vector_Chunk_9d677 { self.__ptr_ }
}

impl __Cr_shared_ptr_vector_Chunk_58304 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_vector_Chunk_a85c2 { self.__ptr_ }
}

impl __Cr_shared_ptr_vector_Chunk_573a1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_vector_Chunk_72ce0 { self.__ptr_ }
}

impl __Cr_shared_ptr_vector_Chunk_7aec7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_vector_Chunk_c13ac { self.__ptr_ }
}

impl __Cr_shared_ptr_BackingStore_e6e27 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut crate::include::v8_array_buffer::BackingStore { self.__ptr_ }
}

impl shared_ptr_Global_Value {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Global_Value { self.__ptr_ }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut TaskRunner { self.__ptr_ }
}

impl shared_ptr_Resolver {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmModuleCompilation_Impl_Resolver { self.__ptr_ }
}

impl shared_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmStreaming { self.__ptr_ }
}

impl shared_ptr_UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut UniqueArray_const_u8 { self.__ptr_ }
}

impl shared_ptr_CodeCacheForTesting {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut CodeCacheForTesting { self.__ptr_ }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut BackingStore { self.__ptr_ }
}

impl shared_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut CompilationStatistics { self.__ptr_ }
}

impl shared_ptr_Coverage {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Coverage { self.__ptr_ }
}

impl shared_ptr_IcuBreakIteratorWithText {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut IcuBreakIteratorWithText { self.__ptr_ }
}

impl shared_ptr_OperationsBarrier {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut OperationsBarrier { self.__ptr_ }
}

impl shared_ptr_OsrHelper {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut OsrHelper { self.__ptr_ }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Recorder { self.__ptr_ }
}

impl shared_ptr_CompilationResultResolver {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut CompilationResultResolver { self.__ptr_ }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut NativeModule { self.__ptr_ }
}

impl shared_ptr_StreamingDecoder {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut StreamingDecoder { self.__ptr_ }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmModule { self.__ptr_ }
}

impl shared_ptr_WasmModuleCoverageData {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmModuleCoverageData { self.__ptr_ }
}

impl shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmWrapperHandle { self.__ptr_ }
}

impl __Cr_shared_ptr_Recorder_1edf9 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut crate::include::v8_metrics::Recorder { self.__ptr_ }
}

impl shared_ptr_DefaultForegroundTaskRunner {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut DefaultForegroundTaskRunner { self.__ptr_ }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut DefaultJobState { self.__ptr_ }
}

impl shared_ptr_DefaultWorkerThreadsTaskRunner {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut DefaultWorkerThreadsTaskRunner { self.__ptr_ }
}

impl shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut AsyncStackTrace { self.__ptr_ }
}

impl shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut EvaluateCallback { self.__ptr_ }
}

impl shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut InjectedScript { self.__ptr_ }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut InspectedContext { self.__ptr_ }
}

impl shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut StackFrame { self.__ptr_ }
}

impl shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut V8DebuggerScript { self.__ptr_ }
}

impl shared_ptr_AsyncCallbacks {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut V8HeapProfilerAgentImpl_AsyncCallbacks { self.__ptr_ }
}

impl shared_ptr_CancelToken {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut V8InspectorImpl_EvaluateScope_CancelToken { self.__ptr_ }
}

impl shared_ptr_V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut V8InspectorSessionImpl { self.__ptr_ }
}

impl shared_ptr_V8StackTraceImpl {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut V8StackTraceImpl { self.__ptr_ }
}

impl shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn use_count(self) -> isize {
        if !self.__cntrl_.is_null() { __shared_weak_count::use_count(self.__cntrl_) } else { 0 }
    }
}

impl shared_ptr_bool {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_const_WasmModule {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_IncrementalMarkingSchedule {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_Collator {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_ListFormatter {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_RelativeDateTimeFormatter {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_SimpleDateFormat {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_LocalizedNumberFormatter {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl __Cr_shared_ptr_Allocator_b4011 {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_PageAllocator {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl __Cr_shared_ptr_BackingStore_908c5 {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_CompilationStatistics {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_Counters {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_DisplayNamesInternal {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_OsrHelper {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_StreamingDecoder {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl __Cr_shared_ptr_Recorder_1edf9 {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_DefaultWorkerThreadsTaskRunner {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_InspectedContext {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_V8DebuggerScript {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_AsyncCallbacks {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_CancelToken {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_V8StackTraceImpl {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_FastApiData_array {
    #[inline]
    pub unsafe fn op_index(self, __i: isize) -> *mut FastApiData { self.__ptr_.offset(__i) }
}

impl shared_ptr_bool {
    #[inline]
    pub unsafe fn __create_with_control_block_bool_b1ea(
        __p: *mut bool,
        __cntrl: *mut __shared_ptr_emplace_bool_allocator_bool,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_RelativeDateTimeFormatter {
    #[inline]
    pub unsafe fn __create_with_control_block_f35f(
        __p: *mut RelativeDateTimeFormatter,
        __cntrl: *mut __shared_ptr_emplace_dbc6,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_LocalizedNumberFormatter {
    #[inline]
    pub unsafe fn __create_with_control_block_d79c(
        __p: *mut LocalizedNumberFormatter,
        __cntrl: *mut __shared_ptr_emplace_d581,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_string {
    #[inline]
    pub unsafe fn __create_with_control_block_string_138b(
        __p: *mut string,
        __cntrl: *mut __shared_ptr_emplace_string_allocator_string,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_vector_u8 {
    #[inline]
    pub unsafe fn __create_with_control_block_vector_u8_7665(
        __p: *mut vector_u8,
        __cntrl: *mut __shared_ptr_emplace_vector_u8_allocator_vector_u8,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_vector_Chunk_02c54 {
    #[inline]
    pub unsafe fn __create_with_control_block_vector_Chunk_695a(
        __p: *mut __Cr_vector_Chunk_9d677,
        __cntrl: *mut __shared_ptr_emplace_vector_Chunk_ad4f,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_vector_Chunk_58304 {
    #[inline]
    pub unsafe fn __create_with_control_block_vector_Chunk_4fe2(
        __p: *mut __Cr_vector_Chunk_a85c2,
        __cntrl: *mut __shared_ptr_emplace_vector_Chunk_26cb,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_vector_Chunk_573a1 {
    #[inline]
    pub unsafe fn __create_with_control_block_vector_Chunk_8b45(
        __p: *mut __Cr_vector_Chunk_72ce0,
        __cntrl: *mut __shared_ptr_emplace_vector_Chunk_fc5d,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_vector_Chunk_7aec7 {
    #[inline]
    pub unsafe fn __create_with_control_block_vector_Chunk_e8ad(
        __p: *mut __Cr_vector_Chunk_c13ac,
        __cntrl: *mut __shared_ptr_emplace_vector_Chunk_bdc7,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_Global_Value {
    #[inline]
    pub unsafe fn __create_with_control_block_Global_Value_3927(
        __p: *mut Global_Value,
        __cntrl: *mut __shared_ptr_emplace_Global_Value_b758,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_Resolver {
    #[inline]
    pub unsafe fn __create_with_control_block_Resolver_da96(
        __p: *mut WasmModuleCompilation_Impl_Resolver,
        __cntrl: *mut __shared_ptr_emplace_Resolver_allocator_Resolver,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_WasmStreaming {
    #[inline]
    pub unsafe fn __create_with_control_block_WasmStreaming_3ead(
        __p: *mut WasmStreaming,
        __cntrl: *mut __shared_ptr_emplace_WasmStreaming_68c6,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn __create_with_control_block_849a(
        __p: *mut UniqueArray_const_u8,
        __cntrl: *mut __shared_ptr_emplace_19cc,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_AsyncCompilationResolver {
    #[inline]
    pub unsafe fn __create_with_control_block_8101(
        __p: *mut AsyncCompilationResolver,
        __cntrl: *mut __shared_ptr_emplace_8159,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_ee9b {
    #[inline]
    pub unsafe fn __create_with_control_block_8a49(
        __p: *mut AsyncInstantiateCompileResultResolver,
        __cntrl: *mut __shared_ptr_emplace_c0e1,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_CodeCacheForTesting {
    #[inline]
    pub unsafe fn __create_with_control_block_3df0(
        __p: *mut CodeCacheForTesting,
        __cntrl: *mut __shared_ptr_emplace_35ca,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_CppgcPlatformAdapter {
    #[inline]
    pub unsafe fn __create_with_control_block_8ef7(
        __p: *mut CppgcPlatformAdapter,
        __cntrl: *mut __shared_ptr_emplace_8f17,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_DefaultInSandboxAllocator {
    #[inline]
    pub unsafe fn __create_with_control_block_b138(
        __p: *mut DefaultInSandboxAllocator,
        __cntrl: *mut __shared_ptr_emplace_00d4,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_Counters {
    #[inline]
    pub unsafe fn __create_with_control_block_Counters_7bd4(
        __p: *mut Counters,
        __cntrl: *mut __shared_ptr_emplace_Counters_allocator_Counters,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        Self::__enable_weak_this_Counters_Counters_0(
            &raw mut r,
            r.__ptr_ as *const enable_shared_from_this_Counters,
            r.__ptr_,
        );
        ___r.forget();
        r
    }
}

impl shared_ptr_FutexManagedObjectWaitList {
    #[inline]
    pub unsafe fn __create_with_control_block_a151(
        __p: *mut FutexManagedObjectWaitList,
        __cntrl: *mut __shared_ptr_emplace_05e3,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_IcuBreakIteratorWithText {
    #[inline]
    pub unsafe fn __create_with_control_block_963d(
        __p: *mut IcuBreakIteratorWithText,
        __cntrl: *mut __shared_ptr_emplace_0df9,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_OperationsBarrier {
    #[inline]
    pub unsafe fn __create_with_control_block_f236(
        __p: *mut OperationsBarrier,
        __cntrl: *mut __shared_ptr_emplace_52b4,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_WasmDispatchTableData {
    #[inline]
    pub unsafe fn __create_with_control_block_837a(
        __p: *mut WasmDispatchTableData,
        __cntrl: *mut __shared_ptr_emplace_3dd8,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_OsrHelper {
    #[inline]
    pub unsafe fn __create_with_control_block_OsrHelper_a2d5(
        __p: *mut OsrHelper,
        __cntrl: *mut __shared_ptr_emplace_OsrHelper_allocator_OsrHelper,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn __create_with_control_block_Recorder_f4ab(
        __p: *mut Recorder,
        __cntrl: *mut __shared_ptr_emplace_Recorder_allocator_Recorder,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        Self::__enable_weak_this_Recorder_Recorder_0(
            &raw mut r,
            r.__ptr_ as *const enable_shared_from_this_Recorder,
            r.__ptr_,
        );
        ___r.forget();
        r
    }
}

impl shared_ptr_NativeModuleWireBytesStorage {
    #[inline]
    pub unsafe fn __create_with_control_block_3401(
        __p: *mut NativeModuleWireBytesStorage,
        __cntrl: *mut __shared_ptr_emplace_3784,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_SectionBuffer {
    #[inline]
    pub unsafe fn __create_with_control_block_SectionBuffer_f67e(
        __p: *mut StreamingDecoder_SectionBuffer,
        __cntrl: *mut __shared_ptr_emplace_SectionBuffer_f433,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn __create_with_control_block_WasmModule_d4b5(
        __p: *mut WasmModule,
        __cntrl: *mut __shared_ptr_emplace_WasmModule_allocator_WasmModule,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_WasmModuleCoverageData {
    #[inline]
    pub unsafe fn __create_with_control_block_feea(
        __p: *mut WasmModuleCoverageData,
        __cntrl: *mut __shared_ptr_emplace_65ea,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn __create_with_control_block_e3d9(
        __p: *mut WasmWrapperHandle,
        __cntrl: *mut __shared_ptr_emplace_9d0a,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_DefaultForegroundTaskRunner {
    #[inline]
    pub unsafe fn __create_with_control_block_1091(
        __p: *mut DefaultForegroundTaskRunner,
        __cntrl: *mut __shared_ptr_emplace_ecb4,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn __create_with_control_block_DefaultJobState_99a1(
        __p: *mut DefaultJobState,
        __cntrl: *mut __shared_ptr_emplace_DefaultJobState_f6ca,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        Self::__enable_weak_this_DefaultJobState_e168(
            &raw mut r,
            if r.__ptr_.is_null() {
                std::ptr::null_mut::<enable_shared_from_this_DefaultJobState>()
            } else {
                &raw mut (*r.__ptr_).base
            },
            r.__ptr_,
        );
        ___r.forget();
        r
    }
}

impl shared_ptr_DefaultWorkerThreadsTaskRunner {
    #[inline]
    pub unsafe fn __create_with_control_block_60d4(
        __p: *mut DefaultWorkerThreadsTaskRunner,
        __cntrl: *mut __shared_ptr_emplace_2614,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_InjectedScript {
    #[inline]
    pub unsafe fn __create_with_control_block_InjectedScript_2c51(
        __p: *mut InjectedScript,
        __cntrl: *mut __shared_ptr_emplace_InjectedScript_02af,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_StackFrame {
    #[inline]
    pub unsafe fn __create_with_control_block_StackFrame_ea3f(
        __p: *mut StackFrame,
        __cntrl: *mut __shared_ptr_emplace_StackFrame_allocator_StackFrame,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn __create_with_control_block_fc03(
        __p: *mut V8DebuggerBarrier,
        __cntrl: *mut __shared_ptr_emplace_6989,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_AsyncCallbacks {
    #[inline]
    pub unsafe fn __create_with_control_block_AsyncCallbacks_1ec8(
        __p: *mut V8HeapProfilerAgentImpl_AsyncCallbacks,
        __cntrl: *mut __shared_ptr_emplace_AsyncCallbacks_4194,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_Counters {
    #[inline]
    pub unsafe fn __enable_weak_this_Counters_Counters_0(
        this: *mut Self,
        __e: *const enable_shared_from_this_Counters,
        __ptr: *mut Counters,
    ) {
        if !__e.is_null() && (*(__e as *mut enable_shared_from_this_Counters)).__weak_this_.expired() {
            weak_ptr_Counters::op_assign_Counters_0(
                &raw mut (*(__e as *mut enable_shared_from_this_Counters)).__weak_this_,
                rt::scoped(Self::new_Counters(*this, __ptr)).0,
            );
        }
    }
}

impl __Cr_shared_ptr_Recorder_807f7 {
    #[inline]
    pub unsafe fn __enable_weak_this_Recorder_Recorder_0(
        this: *mut Self,
        __e: *const enable_shared_from_this_Recorder,
        __ptr: *mut Recorder,
    ) {
        if !__e.is_null() && (*(__e as *mut enable_shared_from_this_Recorder)).__weak_this_.expired() {
            weak_ptr_Recorder::op_assign_Recorder_0(
                &raw mut (*(__e as *mut enable_shared_from_this_Recorder)).__weak_this_,
                rt::scoped(Self::new_Recorder(*this, __ptr)).0,
            );
        }
    }
}

impl shared_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn __enable_weak_this_DefaultJobState_e168(
        this: *mut Self,
        __e: *const enable_shared_from_this_DefaultJobState,
        __ptr: *mut DefaultJobState,
    ) {
        if !__e.is_null() && (*(__e as *mut enable_shared_from_this_DefaultJobState)).__weak_this_.expired() {
            weak_ptr_DefaultJobState::op_assign_DefaultJobState_0(
                &raw mut (*(__e as *mut enable_shared_from_this_DefaultJobState)).__weak_this_,
                rt::scoped(Self::new_DefaultJobState(*this, __ptr)).0,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_const_vector_u8___shared_ptr_default_delete_const_vector_u8_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ListFormatter___shared_ptr_default_delete_ListFormatter_ListFormatter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Locale___shared_ptr_default_delete_Locale_Locale {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr___empty_state_i8___shared_ptr_default_delete___empty_state_i8_dfb5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_CompilationStatistics___shared_ptr_default_delete_2999 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_DisplayNamesInternal___shared_ptr_default_delete_1253 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_JSHeapBroker___shared_ptr_default_delete_JSHeapBroker_JSHeapBroker {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_CompilationResultResolver___shared_ptr_default_delete_b255 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_NativeModule___shared_ptr_default_delete_NativeModule_NativeModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_AsyncStackTrace___shared_ptr_default_delete_AsyncStackTrace_AsyncStackTrace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_cee9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_62d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_f1cc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_EvaluateCallback___shared_ptr_default_delete_EvaluateCallback_e890 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_InspectedContext___shared_ptr_default_delete_InspectedContext_4e2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_CancelToken___shared_ptr_default_delete_CancelToken_CancelToken {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_V8InspectorSessionImpl___shared_ptr_default_delete_5ac8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_FastApiData_array___shared_ptr_default_delete_FastApiData_array_FastApiData {
    pub _empty: u8,
}

pub unsafe fn __allocate_shared_impl_f686(__alloc: *const allocator_bool, __args: *mut bool) -> shared_ptr_bool {
    let mut guard = rt::room!(__allocation_guard_0739);
    __allocation_guard_0739::ctor_allocator_bool(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_0739::__get(&raw const guard);
    __shared_ptr_emplace_bool_allocator_bool::ctor_bool(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_0739::__release_ptr(&raw mut guard);
    shared_ptr_bool::__create_with_control_block_bool_b1ea(
        __shared_ptr_emplace_bool_allocator_bool::__get_elem(control_block),
        __to_address_e7d4(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_16f6(
    __alloc: *const allocator_RelativeDateTimeFormatter,
    __args: *mut Locale,
    __args_3: *mut *mut NumberFormat,
    __args_4: *mut UDateRelativeDateTimeFormatterStyle,
    __args_5: *mut UDisplayContext,
    __args_6: *mut UErrorCode,
) -> shared_ptr_RelativeDateTimeFormatter {
    let mut guard = rt::room!(__allocation_guard_8fad);
    __allocation_guard_8fad::ctor_7666(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_8fad::__get(&raw const guard);
    __shared_ptr_emplace_dbc6::ctor_Locale_ref_f3d6(p_1, *__alloc, __args, *__args_3, *__args_4, *__args_5, __args_6);
    p_1;
    let control_block = __allocation_guard_8fad::__release_ptr(&raw mut guard);
    shared_ptr_RelativeDateTimeFormatter::__create_with_control_block_f35f(
        __shared_ptr_emplace_dbc6::__get_elem(control_block),
        __to_address_f49c(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_7c1b(
    __alloc: *const allocator_LocalizedNumberFormatter,
    __args: *mut LocalizedNumberFormatter,
) -> shared_ptr_LocalizedNumberFormatter {
    let mut guard = rt::room!(__allocation_guard_f5f4);
    __allocation_guard_f5f4::ctor_0423(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_f5f4::__get(&raw const guard);
    __shared_ptr_emplace_d581::ctor_LocalizedNumberFormatter_ref(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_f5f4::__release_ptr(&raw mut guard);
    shared_ptr_LocalizedNumberFormatter::__create_with_control_block_d79c(
        __shared_ptr_emplace_d581::__get_elem(control_block),
        __to_address_155c(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_2361(__alloc: *const allocator_string) -> shared_ptr_string {
    let mut guard = rt::room!(__allocation_guard_c650);
    __allocation_guard_c650::ctor_allocator_string(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_c650::__get(&raw const guard);
    __shared_ptr_emplace_string_allocator_string::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_c650::__release_ptr(&raw mut guard);
    shared_ptr_string::__create_with_control_block_string_138b(
        __shared_ptr_emplace_string_allocator_string::__get_elem(control_block),
        __to_address_8f85(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_3aed(
    __alloc: *const allocator_vector_u8,
    __args: *mut __wrap_iter_const_u8_ptr,
    __args_3: *mut __wrap_iter_const_u8_ptr,
) -> shared_ptr_vector_u8 {
    let mut guard = rt::room!(__allocation_guard_264f);
    __allocation_guard_264f::ctor_allocator_vector_u8(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_264f::__get(&raw const guard);
    __shared_ptr_emplace_vector_u8_allocator_vector_u8::ctor_5222(p_1, *__alloc, *__args, *__args_3);
    p_1;
    let control_block = __allocation_guard_264f::__release_ptr(&raw mut guard);
    shared_ptr_vector_u8::__create_with_control_block_vector_u8_7665(
        __shared_ptr_emplace_vector_u8_allocator_vector_u8::__get_elem(control_block),
        __to_address_a464(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_3d72(
    __alloc: *const allocator_vector_u8,
    __args: *mut vector_u8,
) -> shared_ptr_vector_u8 {
    let mut guard = rt::room!(__allocation_guard_264f);
    __allocation_guard_264f::ctor_allocator_vector_u8(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_264f::__get(&raw const guard);
    __shared_ptr_emplace_vector_u8_allocator_vector_u8::ctor_vector_u8(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_264f::__release_ptr(&raw mut guard);
    shared_ptr_vector_u8::__create_with_control_block_vector_u8_7665(
        __shared_ptr_emplace_vector_u8_allocator_vector_u8::__get_elem(control_block),
        __to_address_a464(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_44a2(__alloc: *const allocator_vector_u8) -> shared_ptr_vector_u8 {
    let mut guard = rt::room!(__allocation_guard_264f);
    __allocation_guard_264f::ctor_allocator_vector_u8(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_264f::__get(&raw const guard);
    __shared_ptr_emplace_vector_u8_allocator_vector_u8::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_264f::__release_ptr(&raw mut guard);
    shared_ptr_vector_u8::__create_with_control_block_vector_u8_7665(
        __shared_ptr_emplace_vector_u8_allocator_vector_u8::__get_elem(control_block),
        __to_address_a464(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_ad78(
    __alloc: *const __Cr_allocator_vector_Chunk_e4b84,
) -> __Cr_shared_ptr_vector_Chunk_02c54 {
    let mut guard = rt::room!(__allocation_guard_e1d4);
    __allocation_guard_e1d4::ctor_allocator_vector_Chunk(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_e1d4::__get(&raw const guard);
    __shared_ptr_emplace_vector_Chunk_ad4f::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_e1d4::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_vector_Chunk_02c54::__create_with_control_block_vector_Chunk_695a(
        __shared_ptr_emplace_vector_Chunk_ad4f::__get_elem(control_block),
        __to_address_675a(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_da53(
    __alloc: *const __Cr_allocator_vector_Chunk_bdeb4,
) -> __Cr_shared_ptr_vector_Chunk_58304 {
    let mut guard = rt::room!(__allocation_guard_c050);
    __allocation_guard_c050::ctor_allocator_vector_Chunk(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_c050::__get(&raw const guard);
    __shared_ptr_emplace_vector_Chunk_26cb::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_c050::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_vector_Chunk_58304::__create_with_control_block_vector_Chunk_4fe2(
        __shared_ptr_emplace_vector_Chunk_26cb::__get_elem(control_block),
        __to_address_b069(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_7a68(
    __alloc: *const __Cr_allocator_vector_Chunk_e5662,
) -> __Cr_shared_ptr_vector_Chunk_573a1 {
    let mut guard = rt::room!(__allocation_guard_8590);
    __allocation_guard_8590::ctor_allocator_vector_Chunk(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_8590::__get(&raw const guard);
    __shared_ptr_emplace_vector_Chunk_fc5d::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_8590::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_vector_Chunk_573a1::__create_with_control_block_vector_Chunk_8b45(
        __shared_ptr_emplace_vector_Chunk_fc5d::__get_elem(control_block),
        __to_address_a529(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_fc29(
    __alloc: *const __Cr_allocator_vector_Chunk_e244d,
) -> __Cr_shared_ptr_vector_Chunk_7aec7 {
    let mut guard = rt::room!(__allocation_guard_acf8);
    __allocation_guard_acf8::ctor_allocator_vector_Chunk(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_acf8::__get(&raw const guard);
    __shared_ptr_emplace_vector_Chunk_bdc7::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_acf8::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_vector_Chunk_7aec7::__create_with_control_block_vector_Chunk_e8ad(
        __shared_ptr_emplace_vector_Chunk_bdc7::__get_elem(control_block),
        __to_address_8995(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_89ea(
    __alloc: *const allocator_Global_Value,
    __args: *mut *mut Isolate,
    __args_3: *mut Local_Value,
) -> shared_ptr_Global_Value {
    let mut guard = rt::room!(__allocation_guard_6195);
    __allocation_guard_6195::ctor_allocator_Global_Value(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_6195::__get(&raw const guard);
    __shared_ptr_emplace_Global_Value_b758::ctor_Isolate_ptr_ref_Local_Value_ref(p_1, *__alloc, *__args, *__args_3);
    p_1;
    let control_block = __allocation_guard_6195::__release_ptr(&raw mut guard);
    shared_ptr_Global_Value::__create_with_control_block_Global_Value_3927(
        __shared_ptr_emplace_Global_Value_b758::__get_elem(control_block),
        __to_address_e87c(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_12d6(__alloc: *const allocator_Resolver) -> shared_ptr_Resolver {
    let mut guard = rt::room!(__allocation_guard_3003);
    __allocation_guard_3003::ctor_allocator_Resolver(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_3003::__get(&raw const guard);
    __shared_ptr_emplace_Resolver_allocator_Resolver::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_3003::__release_ptr(&raw mut guard);
    shared_ptr_Resolver::__create_with_control_block_Resolver_da96(
        __shared_ptr_emplace_Resolver_allocator_Resolver::__get_elem(control_block),
        __to_address_9884(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_fe9e(
    __alloc: *const allocator_WasmStreaming,
    __args: *mut unique_ptr_WasmStreamingImpl,
) -> shared_ptr_WasmStreaming {
    let mut guard = rt::room!(__allocation_guard_49b3);
    __allocation_guard_49b3::ctor_allocator_WasmStreaming(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_49b3::__get(&raw const guard);
    __shared_ptr_emplace_WasmStreaming_68c6::ctor_unique_ptr_WasmStreamingImpl(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_49b3::__release_ptr(&raw mut guard);
    shared_ptr_WasmStreaming::__create_with_control_block_WasmStreaming_3ead(
        __shared_ptr_emplace_WasmStreaming_68c6::__get_elem(control_block),
        __to_address_a970(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_4d1f(
    __alloc: *const allocator_UniqueArray_const_u8,
    __args: *mut UniqueArray_const_u8,
) -> shared_ptr_UniqueArray_const_u8 {
    let mut guard = rt::room!(__allocation_guard_17de);
    __allocation_guard_17de::ctor_allocator_UniqueArray_const_u8(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_17de::__get(&raw const guard);
    __shared_ptr_emplace_19cc::ctor_UniqueArray_const_u8(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_17de::__release_ptr(&raw mut guard);
    shared_ptr_UniqueArray_const_u8::__create_with_control_block_849a(
        __shared_ptr_emplace_19cc::__get_elem(control_block),
        __to_address_c1de(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_9ec6(
    __alloc: *const allocator_AsyncCompilationResolver,
    __args: *mut *mut Isolate,
    __args_3: *mut Local_Context,
    __args_4: *mut Local_Resolver,
) -> shared_ptr_AsyncCompilationResolver {
    let mut guard = rt::room!(__allocation_guard_7cfb);
    __allocation_guard_7cfb::ctor_4ac8(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_7cfb::__get(&raw const guard);
    __shared_ptr_emplace_8159::ctor_Isolate_ptr_ref_9aee(p_1, *__alloc, *__args, *__args_3, *__args_4);
    p_1;
    let control_block = __allocation_guard_7cfb::__release_ptr(&raw mut guard);
    shared_ptr_AsyncCompilationResolver::__create_with_control_block_8101(
        __shared_ptr_emplace_8159::__get_elem(control_block),
        __to_address_995a(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_dd18(
    __alloc: *const allocator_c661,
    __args: *mut *mut Isolate,
    __args_3: *mut Local_Context,
    __args_4: *mut Local_Resolver,
    __args_5: *mut Local_Value,
) -> shared_ptr_ee9b {
    let mut guard = rt::room!(__allocation_guard_78e4);
    __allocation_guard_78e4::ctor_a3ec(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_78e4::__get(&raw const guard);
    __shared_ptr_emplace_c0e1::ctor_Isolate_ptr_ref_376c(p_1, *__alloc, *__args, *__args_3, *__args_4, *__args_5);
    p_1;
    let control_block = __allocation_guard_78e4::__release_ptr(&raw mut guard);
    shared_ptr_ee9b::__create_with_control_block_8a49(
        __shared_ptr_emplace_c0e1::__get_elem(control_block),
        __to_address_40e6(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_ff13(
    __alloc: *const allocator_CodeCacheForTesting,
) -> shared_ptr_CodeCacheForTesting {
    let mut guard = rt::room!(__allocation_guard_1d9f);
    __allocation_guard_1d9f::ctor_allocator_CodeCacheForTesting(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_1d9f::__get(&raw const guard);
    __shared_ptr_emplace_35ca::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_1d9f::__release_ptr(&raw mut guard);
    shared_ptr_CodeCacheForTesting::__create_with_control_block_3df0(
        __shared_ptr_emplace_35ca::__get_elem(control_block),
        __to_address_1538(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_fdb6(
    __alloc: *const allocator_CppgcPlatformAdapter,
    __args: *mut *mut Platform,
) -> shared_ptr_CppgcPlatformAdapter {
    let mut guard = rt::room!(__allocation_guard_816e);
    __allocation_guard_816e::ctor_allocator_CppgcPlatformAdapter(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_816e::__get(&raw const guard);
    __shared_ptr_emplace_8f17::ctor_Platform_ptr_ref(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_816e::__release_ptr(&raw mut guard);
    shared_ptr_CppgcPlatformAdapter::__create_with_control_block_8ef7(
        __shared_ptr_emplace_8f17::__get_elem(control_block),
        __to_address_edde(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_56de(
    __alloc: *const allocator_DefaultInSandboxAllocator,
    __args: *mut *mut Sandbox,
) -> shared_ptr_DefaultInSandboxAllocator {
    let mut guard = rt::room!(__allocation_guard_4097);
    __allocation_guard_4097::ctor_0b31(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_4097::__get(&raw const guard);
    __shared_ptr_emplace_00d4::ctor_Sandbox_ptr(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_4097::__release_ptr(&raw mut guard);
    shared_ptr_DefaultInSandboxAllocator::__create_with_control_block_b138(
        __shared_ptr_emplace_00d4::__get_elem(control_block),
        __to_address_3ea7(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_0229(
    __alloc: *const allocator_Counters,
    __args: *mut *mut crate::src::execution::isolate::Isolate,
) -> shared_ptr_Counters {
    let mut guard = rt::room!(__allocation_guard_252f);
    __allocation_guard_252f::ctor_allocator_Counters(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_252f::__get(&raw const guard);
    __shared_ptr_emplace_Counters_allocator_Counters::ctor_Isolate_ptr(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_252f::__release_ptr(&raw mut guard);
    shared_ptr_Counters::__create_with_control_block_Counters_7bd4(
        __shared_ptr_emplace_Counters_allocator_Counters::__get_elem(control_block),
        __to_address_2a89(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_bf43(
    __alloc: *const allocator_FutexManagedObjectWaitList,
) -> shared_ptr_FutexManagedObjectWaitList {
    let mut guard = rt::room!(__allocation_guard_0839);
    __allocation_guard_0839::ctor_4d8a(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_0839::__get(&raw const guard);
    __shared_ptr_emplace_05e3::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_0839::__release_ptr(&raw mut guard);
    shared_ptr_FutexManagedObjectWaitList::__create_with_control_block_a151(
        __shared_ptr_emplace_05e3::__get_elem(control_block),
        __to_address_ebf5(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_6d89(
    __alloc: *const allocator_IcuBreakIteratorWithText,
    __args: *mut unique_ptr_BreakIterator,
) -> shared_ptr_IcuBreakIteratorWithText {
    let mut guard = rt::room!(__allocation_guard_6dd2);
    __allocation_guard_6dd2::ctor_f136(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_6dd2::__get(&raw const guard);
    __shared_ptr_emplace_0df9::ctor_unique_ptr_BreakIterator(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_6dd2::__release_ptr(&raw mut guard);
    shared_ptr_IcuBreakIteratorWithText::__create_with_control_block_963d(
        __shared_ptr_emplace_0df9::__get_elem(control_block),
        __to_address_ce24(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_33d2(
    __alloc: *const allocator_IcuBreakIteratorWithText,
    __args: *mut *mut crate::src::execution::isolate::Isolate,
    __args_3: *mut unique_ptr_BreakIterator,
    __args_4: *mut DirectHandle_String_,
) -> shared_ptr_IcuBreakIteratorWithText {
    let mut guard = rt::room!(__allocation_guard_6dd2);
    __allocation_guard_6dd2::ctor_f136(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_6dd2::__get(&raw const guard);
    __shared_ptr_emplace_0df9::ctor_Isolate_ptr_ref_1e1b(p_1, *__alloc, *__args, __args_3, __args_4);
    p_1;
    let control_block = __allocation_guard_6dd2::__release_ptr(&raw mut guard);
    shared_ptr_IcuBreakIteratorWithText::__create_with_control_block_963d(
        __shared_ptr_emplace_0df9::__get_elem(control_block),
        __to_address_ce24(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_9289(__alloc: *const allocator_OperationsBarrier) -> shared_ptr_OperationsBarrier {
    let mut guard = rt::room!(__allocation_guard_ee67);
    __allocation_guard_ee67::ctor_allocator_OperationsBarrier(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_ee67::__get(&raw const guard);
    __shared_ptr_emplace_52b4::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_ee67::__release_ptr(&raw mut guard);
    shared_ptr_OperationsBarrier::__create_with_control_block_f236(
        __shared_ptr_emplace_52b4::__get_elem(control_block),
        __to_address_85fa(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_ef42(
    __alloc: *const allocator_WasmDispatchTableData,
) -> shared_ptr_WasmDispatchTableData {
    let mut guard = rt::room!(__allocation_guard_15d9);
    __allocation_guard_15d9::ctor_allocator_WasmDispatchTableData(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_15d9::__get(&raw const guard);
    __shared_ptr_emplace_3dd8::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_15d9::__release_ptr(&raw mut guard);
    shared_ptr_WasmDispatchTableData::__create_with_control_block_837a(
        __shared_ptr_emplace_3dd8::__get_elem(control_block),
        __to_address_dcdb(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_7974(
    __alloc: *const allocator_OsrHelper,
    __args: *mut *mut OptimizedCompilationInfo,
) -> shared_ptr_OsrHelper {
    let mut guard = rt::room!(__allocation_guard_3a6e);
    __allocation_guard_3a6e::ctor_allocator_OsrHelper(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_3a6e::__get(&raw const guard);
    __shared_ptr_emplace_OsrHelper_allocator_OsrHelper::ctor_OptimizedCompilationInfo_ptr(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_3a6e::__release_ptr(&raw mut guard);
    shared_ptr_OsrHelper::__create_with_control_block_OsrHelper_a2d5(
        __shared_ptr_emplace_OsrHelper_allocator_OsrHelper::__get_elem(control_block),
        __to_address_e5ce(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_375b(__alloc: *const allocator_Recorder) -> __Cr_shared_ptr_Recorder_807f7 {
    let mut guard = rt::room!(__allocation_guard_d683);
    __allocation_guard_d683::ctor_allocator_Recorder(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_d683::__get(&raw const guard);
    __shared_ptr_emplace_Recorder_allocator_Recorder::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_d683::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Recorder_807f7::__create_with_control_block_Recorder_f4ab(
        __shared_ptr_emplace_Recorder_allocator_Recorder::__get_elem(control_block),
        __to_address_8097(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_83ee(
    __alloc: *const allocator_NativeModuleWireBytesStorage,
    __args: *mut shared_ptr_UniqueArray_const_u8,
) -> shared_ptr_NativeModuleWireBytesStorage {
    let mut guard = rt::room!(__allocation_guard_7916);
    __allocation_guard_7916::ctor_9dba(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_7916::__get(&raw const guard);
    __shared_ptr_emplace_3784::ctor_shared_ptr_UniqueArray_const_u8(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_7916::__release_ptr(&raw mut guard);
    shared_ptr_NativeModuleWireBytesStorage::__create_with_control_block_3401(
        __shared_ptr_emplace_3784::__get_elem(control_block),
        __to_address_ee12(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_85b9(
    __alloc: *const allocator_SectionBuffer,
    __args: *mut u32,
    __args_3: *mut u8,
    __args_4: *mut usize,
    __args_5: *mut Vector_const_u8,
) -> shared_ptr_SectionBuffer {
    let mut guard = rt::room!(__allocation_guard_3dfa);
    __allocation_guard_3dfa::ctor_allocator_SectionBuffer(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_3dfa::__get(&raw const guard);
    __shared_ptr_emplace_SectionBuffer_f433::ctor_u32_ref_u8_ref_c6db(
        p_1, *__alloc, *__args, *__args_3, *__args_4, *__args_5,
    );
    p_1;
    let control_block = __allocation_guard_3dfa::__release_ptr(&raw mut guard);
    shared_ptr_SectionBuffer::__create_with_control_block_SectionBuffer_f67e(
        __shared_ptr_emplace_SectionBuffer_f433::__get_elem(control_block),
        __to_address_9ed0(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_34fd(__alloc: *const allocator_WasmModule) -> shared_ptr_WasmModule {
    let mut guard = rt::room!(__allocation_guard_b26c);
    __allocation_guard_b26c::ctor_allocator_WasmModule(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_b26c::__get(&raw const guard);
    __shared_ptr_emplace_WasmModule_allocator_WasmModule::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_b26c::__release_ptr(&raw mut guard);
    shared_ptr_WasmModule::__create_with_control_block_WasmModule_d4b5(
        __shared_ptr_emplace_WasmModule_allocator_WasmModule::__get_elem(control_block),
        __to_address_33e4(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_19f2(
    __alloc: *const allocator_WasmModuleCoverageData,
    __args: *const u32,
) -> shared_ptr_WasmModuleCoverageData {
    let mut guard = rt::room!(__allocation_guard_3db0);
    __allocation_guard_3db0::ctor_allocator_WasmModuleCoverageData(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_3db0::__get(&raw const guard);
    __shared_ptr_emplace_65ea::ctor_u32_ref(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_3db0::__release_ptr(&raw mut guard);
    shared_ptr_WasmModuleCoverageData::__create_with_control_block_feea(
        __shared_ptr_emplace_65ea::__get_elem(control_block),
        __to_address_c15c(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_22f1(
    __alloc: *const allocator_WasmWrapperHandle,
    __args: *const usize,
    __args_3: *mut usize,
) -> shared_ptr_WasmWrapperHandle {
    let mut guard = rt::room!(__allocation_guard_bd16);
    __allocation_guard_bd16::ctor_allocator_WasmWrapperHandle(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_bd16::__get(&raw const guard);
    __shared_ptr_emplace_9d0a::__Cr_ctor_usize_ref_usize_allocator_WasmWrapperHandle_usize_ref_usize_ref_2cdb8(
        p_1, *__alloc, *__args, *__args_3,
    );
    p_1;
    let control_block = __allocation_guard_bd16::__release_ptr(&raw mut guard);
    shared_ptr_WasmWrapperHandle::__create_with_control_block_e3d9(
        __shared_ptr_emplace_9d0a::__get_elem(control_block),
        __to_address_fa58(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_1dca(
    __alloc: *const allocator_WasmWrapperHandle,
    __args: *mut usize,
    __args_3: *mut usize,
) -> shared_ptr_WasmWrapperHandle {
    let mut guard = rt::room!(__allocation_guard_bd16);
    __allocation_guard_bd16::ctor_allocator_WasmWrapperHandle(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_bd16::__get(&raw const guard);
    __shared_ptr_emplace_9d0a::__Cr_ctor_usize_ref_usize_allocator_WasmWrapperHandle_usize_ref_usize_ref_eb131(
        p_1, *__alloc, *__args, *__args_3,
    );
    p_1;
    let control_block = __allocation_guard_bd16::__release_ptr(&raw mut guard);
    shared_ptr_WasmWrapperHandle::__create_with_control_block_e3d9(
        __shared_ptr_emplace_9d0a::__get_elem(control_block),
        __to_address_fa58(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_ed1d(
    __alloc: *const allocator_DefaultForegroundTaskRunner,
    __args: *mut IdleTaskSupport,
    __args_3: *mut Option<unsafe fn() -> f64>,
) -> shared_ptr_DefaultForegroundTaskRunner {
    let mut guard = rt::room!(__allocation_guard_c080);
    __allocation_guard_c080::ctor_cfe3(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_c080::__get(&raw const guard);
    __shared_ptr_emplace_ecb4::ctor_IdleTaskSupport_ref_fn(p_1, *__alloc, *__args, *__args_3);
    p_1;
    let control_block = __allocation_guard_c080::__release_ptr(&raw mut guard);
    shared_ptr_DefaultForegroundTaskRunner::__create_with_control_block_1091(
        __shared_ptr_emplace_ecb4::__get_elem(control_block),
        __to_address_1111(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_97ce(
    __alloc: *const allocator_DefaultJobState,
    __args: *mut *mut Platform,
    __args_3: *mut __Cr_unique_ptr_JobTask_1a2db,
    __args_4: *mut TaskPriority,
    __args_5: *mut usize,
) -> shared_ptr_DefaultJobState {
    let mut guard = rt::room!(__allocation_guard_fa51);
    __allocation_guard_fa51::ctor_allocator_DefaultJobState(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_fa51::__get(&raw const guard);
    __shared_ptr_emplace_DefaultJobState_f6ca::ctor_Platform_ptr_ref_67ec(
        p_1, *__alloc, *__args, __args_3, __args_4, __args_5,
    );
    p_1;
    let control_block = __allocation_guard_fa51::__release_ptr(&raw mut guard);
    shared_ptr_DefaultJobState::__create_with_control_block_DefaultJobState_99a1(
        __shared_ptr_emplace_DefaultJobState_f6ca::__get_elem(control_block),
        __to_address_700f(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_95cd(
    __alloc: *const allocator_DefaultWorkerThreadsTaskRunner,
    __args: *const i32,
    __args_3: *mut Option<unsafe fn() -> f64>,
    __args_4: *mut Thread_Priority,
) -> shared_ptr_DefaultWorkerThreadsTaskRunner {
    let mut guard = rt::room!(__allocation_guard_a1fe);
    __allocation_guard_a1fe::ctor_1b53(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_a1fe::__get(&raw const guard);
    __shared_ptr_emplace_2614::ctor_i32_ref_fn_Priority(p_1, *__alloc, *__args, *__args_3, *__args_4);
    p_1;
    let control_block = __allocation_guard_a1fe::__release_ptr(&raw mut guard);
    shared_ptr_DefaultWorkerThreadsTaskRunner::__create_with_control_block_60d4(
        __shared_ptr_emplace_2614::__get_elem(control_block),
        __to_address_b722(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_23ae(
    __alloc: *const allocator_InjectedScript,
    __args: *mut *mut InspectedContext,
    __args_3: *mut i32,
) -> shared_ptr_InjectedScript {
    let mut guard = rt::room!(__allocation_guard_27dc);
    __allocation_guard_27dc::ctor_allocator_InjectedScript(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_27dc::__get(&raw const guard);
    __shared_ptr_emplace_InjectedScript_02af::ctor_InspectedContext_ptr_i32_ref(p_1, *__alloc, *__args, *__args_3);
    p_1;
    let control_block = __allocation_guard_27dc::__release_ptr(&raw mut guard);
    shared_ptr_InjectedScript::__create_with_control_block_InjectedScript_2c51(
        __shared_ptr_emplace_InjectedScript_02af::__get_elem(control_block),
        __to_address_98d6(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_ba71(
    __alloc: *const allocator_StackFrame,
    __args: *mut String16,
    __args_3: *mut i32,
    __args_4: *mut String16,
    __args_5: *mut i32,
    __args_6: *mut i32,
    __args_7: *mut bool,
    __args_8: *mut bool,
) -> shared_ptr_StackFrame {
    let mut guard = rt::room!(__allocation_guard_d2be);
    __allocation_guard_d2be::ctor_allocator_StackFrame(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_d2be::__get(&raw const guard);
    __shared_ptr_emplace_StackFrame_allocator_StackFrame::ctor_String16_i32_ref_016d(
        p_1, *__alloc, __args, *__args_3, __args_4, *__args_5, *__args_6, *__args_7, *__args_8,
    );
    p_1;
    let control_block = __allocation_guard_d2be::__release_ptr(&raw mut guard);
    shared_ptr_StackFrame::__create_with_control_block_StackFrame_ea3f(
        __shared_ptr_emplace_StackFrame_allocator_StackFrame::__get_elem(control_block),
        __to_address_c6ed(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_edfa(
    __alloc: *const allocator_V8DebuggerBarrier,
    __args: *mut *mut V8InspectorClient,
    __args_3: *mut i32,
) -> shared_ptr_V8DebuggerBarrier {
    let mut guard = rt::room!(__allocation_guard_9210);
    __allocation_guard_9210::ctor_allocator_V8DebuggerBarrier(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_9210::__get(&raw const guard);
    __shared_ptr_emplace_6989::ctor_0afa(p_1, *__alloc, *__args, *__args_3);
    p_1;
    let control_block = __allocation_guard_9210::__release_ptr(&raw mut guard);
    shared_ptr_V8DebuggerBarrier::__create_with_control_block_fc03(
        __shared_ptr_emplace_6989::__get_elem(control_block),
        __to_address_03b6(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_810b(__alloc: *const allocator_AsyncCallbacks) -> shared_ptr_AsyncCallbacks {
    let mut guard = rt::room!(__allocation_guard_6806);
    __allocation_guard_6806::ctor_allocator_AsyncCallbacks(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_6806::__get(&raw const guard);
    __shared_ptr_emplace_AsyncCallbacks_4194::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_6806::__release_ptr(&raw mut guard);
    shared_ptr_AsyncCallbacks::__create_with_control_block_AsyncCallbacks_1ec8(
        __shared_ptr_emplace_AsyncCallbacks_4194::__get_elem(control_block),
        __to_address_7c26(control_block),
    )
}

pub unsafe fn allocate_shared_bool_allocator_bool_bool_0(__a: allocator_bool, __args: *mut bool) -> shared_ptr_bool {
    __allocate_shared_impl_f686(&{ __a }, __args)
}

pub unsafe fn allocate_shared_0169(
    __a: allocator_RelativeDateTimeFormatter,
    __args: *mut Locale,
    __args_3: *mut *mut NumberFormat,
    __args_4: *mut UDateRelativeDateTimeFormatterStyle,
    __args_5: *mut UDisplayContext,
    __args_6: *mut UErrorCode,
) -> shared_ptr_RelativeDateTimeFormatter {
    __allocate_shared_impl_16f6(&{ __a }, __args, __args_3, __args_4, __args_5, __args_6)
}

pub unsafe fn allocate_shared_f8d6(
    __a: allocator_LocalizedNumberFormatter,
    __args: *mut LocalizedNumberFormatter,
) -> shared_ptr_LocalizedNumberFormatter {
    __allocate_shared_impl_7c1b(&{ __a }, __args)
}

pub unsafe fn allocate_shared_string_allocator_string_0(__a: allocator_string) -> shared_ptr_string {
    __allocate_shared_impl_2361(&{ __a })
}

pub unsafe fn allocate_shared_vector_u8_allocator_vector_u8_0(__a: allocator_vector_u8) -> shared_ptr_vector_u8 {
    __allocate_shared_impl_44a2(&{ __a })
}

pub unsafe fn allocate_shared_vector_u8_c94c(
    __a: allocator_vector_u8,
    __args: *mut __wrap_iter_const_u8_ptr,
    __args_3: *mut __wrap_iter_const_u8_ptr,
) -> shared_ptr_vector_u8 {
    __allocate_shared_impl_3aed(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_vector_u8_8b2e(__a: allocator_vector_u8, __args: *mut vector_u8) -> shared_ptr_vector_u8 {
    __allocate_shared_impl_3d72(&{ __a }, __args)
}

pub unsafe fn allocate_shared_vector_Chunk_fd8c(
    __a: __Cr_allocator_vector_Chunk_e4b84,
) -> __Cr_shared_ptr_vector_Chunk_02c54 {
    __allocate_shared_impl_ad78(&{ __a })
}

pub unsafe fn allocate_shared_vector_Chunk_44f5(
    __a: __Cr_allocator_vector_Chunk_bdeb4,
) -> __Cr_shared_ptr_vector_Chunk_58304 {
    __allocate_shared_impl_da53(&{ __a })
}

pub unsafe fn allocate_shared_vector_Chunk_4e10(
    __a: __Cr_allocator_vector_Chunk_e5662,
) -> __Cr_shared_ptr_vector_Chunk_573a1 {
    __allocate_shared_impl_7a68(&{ __a })
}

pub unsafe fn allocate_shared_vector_Chunk_3f6a(
    __a: __Cr_allocator_vector_Chunk_e244d,
) -> __Cr_shared_ptr_vector_Chunk_7aec7 {
    __allocate_shared_impl_fc29(&{ __a })
}

pub unsafe fn allocate_shared_Global_Value_1d55(
    __a: allocator_Global_Value,
    __args: *mut *mut Isolate,
    __args_3: *mut Local_Value,
) -> shared_ptr_Global_Value {
    __allocate_shared_impl_89ea(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_Resolver_allocator_Resolver_0(__a: allocator_Resolver) -> shared_ptr_Resolver {
    __allocate_shared_impl_12d6(&{ __a })
}

pub unsafe fn allocate_shared_WasmStreaming_ad4d(
    __a: allocator_WasmStreaming,
    __args: *mut unique_ptr_WasmStreamingImpl,
) -> shared_ptr_WasmStreaming {
    __allocate_shared_impl_fe9e(&{ __a }, __args)
}

pub unsafe fn allocate_shared_d50a(
    __a: allocator_UniqueArray_const_u8,
    __args: *mut UniqueArray_const_u8,
) -> shared_ptr_UniqueArray_const_u8 {
    __allocate_shared_impl_4d1f(&{ __a }, __args)
}

pub unsafe fn allocate_shared_a1d8(
    __a: allocator_AsyncCompilationResolver,
    __args: *mut *mut Isolate,
    __args_3: *mut Local_Context,
    __args_4: *mut Local_Resolver,
) -> shared_ptr_AsyncCompilationResolver {
    __allocate_shared_impl_9ec6(&{ __a }, __args, __args_3, __args_4)
}

pub unsafe fn allocate_shared_db89(
    __a: allocator_c661,
    __args: *mut *mut Isolate,
    __args_3: *mut Local_Context,
    __args_4: *mut Local_Resolver,
    __args_5: *mut Local_Value,
) -> shared_ptr_ee9b {
    __allocate_shared_impl_dd18(&{ __a }, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_98bb(__a: allocator_CodeCacheForTesting) -> shared_ptr_CodeCacheForTesting {
    __allocate_shared_impl_ff13(&{ __a })
}

pub unsafe fn allocate_shared_d8a5(
    __a: allocator_CppgcPlatformAdapter,
    __args: *mut *mut Platform,
) -> shared_ptr_CppgcPlatformAdapter {
    __allocate_shared_impl_fdb6(&{ __a }, __args)
}

pub unsafe fn allocate_shared_8e3e(
    __a: allocator_DefaultInSandboxAllocator,
    __args: *mut *mut Sandbox,
) -> shared_ptr_DefaultInSandboxAllocator {
    __allocate_shared_impl_56de(&{ __a }, __args)
}

pub unsafe fn allocate_shared_Counters_692f(
    __a: allocator_Counters,
    __args: *mut *mut crate::src::execution::isolate::Isolate,
) -> shared_ptr_Counters {
    __allocate_shared_impl_0229(&{ __a }, __args)
}

pub unsafe fn allocate_shared_d20a(__a: allocator_FutexManagedObjectWaitList) -> shared_ptr_FutexManagedObjectWaitList {
    __allocate_shared_impl_bf43(&{ __a })
}

pub unsafe fn allocate_shared_c686(
    __a: allocator_IcuBreakIteratorWithText,
    __args: *mut unique_ptr_BreakIterator,
) -> shared_ptr_IcuBreakIteratorWithText {
    __allocate_shared_impl_6d89(&{ __a }, __args)
}

pub unsafe fn allocate_shared_29ad(
    __a: allocator_IcuBreakIteratorWithText,
    __args: *mut *mut crate::src::execution::isolate::Isolate,
    __args_3: *mut unique_ptr_BreakIterator,
    __args_4: *mut DirectHandle_String_,
) -> shared_ptr_IcuBreakIteratorWithText {
    __allocate_shared_impl_33d2(&{ __a }, __args, __args_3, __args_4)
}

pub unsafe fn allocate_shared_eda5(__a: allocator_OperationsBarrier) -> shared_ptr_OperationsBarrier {
    __allocate_shared_impl_9289(&{ __a })
}

pub unsafe fn allocate_shared_1211(__a: allocator_WasmDispatchTableData) -> shared_ptr_WasmDispatchTableData {
    __allocate_shared_impl_ef42(&{ __a })
}

pub unsafe fn allocate_shared_OsrHelper_f8f4(
    __a: allocator_OsrHelper,
    __args: *mut *mut OptimizedCompilationInfo,
) -> shared_ptr_OsrHelper {
    __allocate_shared_impl_7974(&{ __a }, __args)
}

pub unsafe fn allocate_shared_Recorder_allocator_Recorder_0(__a: allocator_Recorder) -> __Cr_shared_ptr_Recorder_807f7 {
    __allocate_shared_impl_375b(&{ __a })
}

pub unsafe fn allocate_shared_4502(
    __a: allocator_NativeModuleWireBytesStorage,
    __args: *mut shared_ptr_UniqueArray_const_u8,
) -> shared_ptr_NativeModuleWireBytesStorage {
    __allocate_shared_impl_83ee(&{ __a }, __args)
}

pub unsafe fn allocate_shared_SectionBuffer_218c(
    __a: allocator_SectionBuffer,
    __args: *mut u32,
    __args_3: *mut u8,
    __args_4: *mut usize,
    __args_5: *mut Vector_const_u8,
) -> shared_ptr_SectionBuffer {
    __allocate_shared_impl_85b9(&{ __a }, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_WasmModule_f3ab(__a: allocator_WasmModule) -> shared_ptr_WasmModule {
    __allocate_shared_impl_34fd(&{ __a })
}

pub unsafe fn allocate_shared_35d7(
    __a: allocator_WasmModuleCoverageData,
    __args: *const u32,
) -> shared_ptr_WasmModuleCoverageData {
    __allocate_shared_impl_19f2(&{ __a }, __args)
}

pub unsafe fn allocate_shared_b134(
    __a: allocator_WasmWrapperHandle,
    __args: *const usize,
    __args_3: *mut usize,
) -> shared_ptr_WasmWrapperHandle {
    __allocate_shared_impl_22f1(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_fc06(
    __a: allocator_WasmWrapperHandle,
    __args: *mut usize,
    __args_3: *mut usize,
) -> shared_ptr_WasmWrapperHandle {
    __allocate_shared_impl_1dca(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_3374(
    __a: allocator_DefaultForegroundTaskRunner,
    __args: *mut IdleTaskSupport,
    __args_3: *mut Option<unsafe fn() -> f64>,
) -> shared_ptr_DefaultForegroundTaskRunner {
    __allocate_shared_impl_ed1d(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_DefaultJobState_233b(
    __a: allocator_DefaultJobState,
    __args: *mut *mut Platform,
    __args_3: *mut __Cr_unique_ptr_JobTask_1a2db,
    __args_4: *mut TaskPriority,
    __args_5: *mut usize,
) -> shared_ptr_DefaultJobState {
    __allocate_shared_impl_97ce(&{ __a }, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_1b77(
    __a: allocator_DefaultWorkerThreadsTaskRunner,
    __args: *const i32,
    __args_3: *mut Option<unsafe fn() -> f64>,
    __args_4: *mut Thread_Priority,
) -> shared_ptr_DefaultWorkerThreadsTaskRunner {
    __allocate_shared_impl_95cd(&{ __a }, __args, __args_3, __args_4)
}

pub unsafe fn allocate_shared_InjectedScript_95ba(
    __a: allocator_InjectedScript,
    __args: *mut *mut InspectedContext,
    __args_3: *mut i32,
) -> shared_ptr_InjectedScript {
    __allocate_shared_impl_23ae(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_StackFrame_faaa(
    __a: allocator_StackFrame,
    __args: *mut String16,
    __args_3: *mut i32,
    __args_4: *mut String16,
    __args_5: *mut i32,
    __args_6: *mut i32,
    __args_7: *mut bool,
    __args_8: *mut bool,
) -> shared_ptr_StackFrame {
    __allocate_shared_impl_ba71(&{ __a }, __args, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

pub unsafe fn allocate_shared_7fa4(
    __a: allocator_V8DebuggerBarrier,
    __args: *mut *mut V8InspectorClient,
    __args_3: *mut i32,
) -> shared_ptr_V8DebuggerBarrier {
    __allocate_shared_impl_edfa(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_AsyncCallbacks_3967(__a: allocator_AsyncCallbacks) -> shared_ptr_AsyncCallbacks {
    __allocate_shared_impl_810b(&{ __a })
}

pub unsafe fn make_shared_bool_bool_0(__args: *mut bool) -> shared_ptr_bool {
    allocate_shared_bool_allocator_bool_bool_0(rt::zeroed!(allocator_bool), __args)
}

pub unsafe fn make_shared_5f73(
    __args: *mut Locale,
    __args_2: *mut *mut NumberFormat,
    __args_3: *mut UDateRelativeDateTimeFormatterStyle,
    __args_4: *mut UDisplayContext,
    __args_5: *mut UErrorCode,
) -> shared_ptr_RelativeDateTimeFormatter {
    allocate_shared_0169(
        rt::zeroed!(allocator_RelativeDateTimeFormatter),
        __args,
        __args_2,
        __args_3,
        __args_4,
        __args_5,
    )
}

pub unsafe fn make_shared_4656(__args: *mut LocalizedNumberFormatter) -> shared_ptr_LocalizedNumberFormatter {
    allocate_shared_f8d6(rt::zeroed!(allocator_LocalizedNumberFormatter), __args)
}

pub unsafe fn make_shared_string_0() -> shared_ptr_string {
    allocate_shared_string_allocator_string_0(rt::zeroed!(allocator_string))
}

pub unsafe fn make_shared_vector_u8_0() -> shared_ptr_vector_u8 {
    allocate_shared_vector_u8_allocator_vector_u8_0(rt::zeroed!(allocator_vector_u8))
}

pub unsafe fn make_shared_vector_u8_447d(
    __args: *mut __wrap_iter_const_u8_ptr,
    __args_2: *mut __wrap_iter_const_u8_ptr,
) -> shared_ptr_vector_u8 {
    allocate_shared_vector_u8_c94c(rt::zeroed!(allocator_vector_u8), __args, __args_2)
}

pub unsafe fn make_shared_vector_u8_vector_u8_0(__args: *mut vector_u8) -> shared_ptr_vector_u8 {
    allocate_shared_vector_u8_8b2e(rt::zeroed!(allocator_vector_u8), __args)
}

pub unsafe fn __Cr_make_shared_vector_Chunk_0_684_ee18f() -> __Cr_shared_ptr_vector_Chunk_02c54 {
    allocate_shared_vector_Chunk_fd8c(rt::zeroed!(__Cr_allocator_vector_Chunk_e4b84))
}

pub unsafe fn __Cr_make_shared_vector_Chunk_0_684_a175d() -> __Cr_shared_ptr_vector_Chunk_58304 {
    allocate_shared_vector_Chunk_44f5(rt::zeroed!(__Cr_allocator_vector_Chunk_bdeb4))
}

pub unsafe fn __Cr_make_shared_vector_Chunk_0_684_3a78b() -> __Cr_shared_ptr_vector_Chunk_573a1 {
    allocate_shared_vector_Chunk_4e10(rt::zeroed!(__Cr_allocator_vector_Chunk_e5662))
}

pub unsafe fn __Cr_make_shared_vector_Chunk_0_684_f355f() -> __Cr_shared_ptr_vector_Chunk_7aec7 {
    allocate_shared_vector_Chunk_3f6a(rt::zeroed!(__Cr_allocator_vector_Chunk_e244d))
}

pub unsafe fn make_shared_Global_Value_5f29(
    __args: *mut *mut Isolate,
    __args_2: *mut Local_Value,
) -> shared_ptr_Global_Value {
    allocate_shared_Global_Value_1d55(rt::zeroed!(allocator_Global_Value), __args, __args_2)
}

pub unsafe fn make_shared_Resolver_0() -> shared_ptr_Resolver {
    allocate_shared_Resolver_allocator_Resolver_0(rt::zeroed!(allocator_Resolver))
}

pub unsafe fn make_shared_WasmStreaming_fe6d(__args: *mut unique_ptr_WasmStreamingImpl) -> shared_ptr_WasmStreaming {
    allocate_shared_WasmStreaming_ad4d(rt::zeroed!(allocator_WasmStreaming), __args)
}

pub unsafe fn make_shared_9e0b(__args: *mut UniqueArray_const_u8) -> shared_ptr_UniqueArray_const_u8 {
    allocate_shared_d50a(rt::zeroed!(allocator_UniqueArray_const_u8), __args)
}

pub unsafe fn make_shared_c6fe(
    __args: *mut *mut Isolate,
    __args_2: *mut Local_Context,
    __args_3: *mut Local_Resolver,
) -> shared_ptr_AsyncCompilationResolver {
    allocate_shared_a1d8(rt::zeroed!(allocator_AsyncCompilationResolver), __args, __args_2, __args_3)
}

pub unsafe fn make_shared_7b50(
    __args: *mut *mut Isolate,
    __args_2: *mut Local_Context,
    __args_3: *mut Local_Resolver,
    __args_4: *mut Local_Value,
) -> shared_ptr_ee9b {
    allocate_shared_db89(rt::zeroed!(allocator_c661), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_CodeCacheForTesting_0() -> shared_ptr_CodeCacheForTesting {
    allocate_shared_98bb(rt::zeroed!(allocator_CodeCacheForTesting))
}

pub unsafe fn make_shared_804c(__args: *mut *mut Platform) -> shared_ptr_CppgcPlatformAdapter {
    allocate_shared_d8a5(rt::zeroed!(allocator_CppgcPlatformAdapter), __args)
}

pub unsafe fn make_shared_2b21(__args: *mut *mut Sandbox) -> shared_ptr_DefaultInSandboxAllocator {
    allocate_shared_8e3e(rt::zeroed!(allocator_DefaultInSandboxAllocator), __args)
}

pub unsafe fn make_shared_Counters_Isolate_ptr_0(
    __args: *mut *mut crate::src::execution::isolate::Isolate,
) -> shared_ptr_Counters {
    allocate_shared_Counters_692f(rt::zeroed!(allocator_Counters), __args)
}

pub unsafe fn make_shared_FutexManagedObjectWaitList_0() -> shared_ptr_FutexManagedObjectWaitList {
    allocate_shared_d20a(rt::zeroed!(allocator_FutexManagedObjectWaitList))
}

pub unsafe fn make_shared_74c5(__args: *mut unique_ptr_BreakIterator) -> shared_ptr_IcuBreakIteratorWithText {
    allocate_shared_c686(rt::zeroed!(allocator_IcuBreakIteratorWithText), __args)
}

pub unsafe fn make_shared_adca(
    __args: *mut *mut crate::src::execution::isolate::Isolate,
    __args_2: *mut unique_ptr_BreakIterator,
    __args_3: *mut DirectHandle_String_,
) -> shared_ptr_IcuBreakIteratorWithText {
    allocate_shared_29ad(rt::zeroed!(allocator_IcuBreakIteratorWithText), __args, __args_2, __args_3)
}

pub unsafe fn make_shared_OperationsBarrier_0() -> shared_ptr_OperationsBarrier {
    allocate_shared_eda5(rt::zeroed!(allocator_OperationsBarrier))
}

pub unsafe fn make_shared_WasmDispatchTableData_0() -> shared_ptr_WasmDispatchTableData {
    allocate_shared_1211(rt::zeroed!(allocator_WasmDispatchTableData))
}

pub unsafe fn make_shared_OsrHelper_d9a6(__args: *mut *mut OptimizedCompilationInfo) -> shared_ptr_OsrHelper {
    allocate_shared_OsrHelper_f8f4(rt::zeroed!(allocator_OsrHelper), __args)
}

pub unsafe fn make_shared_Recorder_0() -> __Cr_shared_ptr_Recorder_807f7 {
    allocate_shared_Recorder_allocator_Recorder_0(rt::zeroed!(allocator_Recorder))
}

pub unsafe fn make_shared_61bc(
    __args: *mut shared_ptr_UniqueArray_const_u8,
) -> shared_ptr_NativeModuleWireBytesStorage {
    allocate_shared_4502(rt::zeroed!(allocator_NativeModuleWireBytesStorage), __args)
}

pub unsafe fn make_shared_SectionBuffer_2de4(
    __args: *mut u32,
    __args_2: *mut u8,
    __args_3: *mut usize,
    __args_4: *mut Vector_const_u8,
) -> shared_ptr_SectionBuffer {
    allocate_shared_SectionBuffer_218c(rt::zeroed!(allocator_SectionBuffer), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_WasmModule_0() -> shared_ptr_WasmModule {
    allocate_shared_WasmModule_f3ab(rt::zeroed!(allocator_WasmModule))
}

pub unsafe fn make_shared_WasmModuleCoverageData_u32_ref_0(__args: *const u32) -> shared_ptr_WasmModuleCoverageData {
    allocate_shared_35d7(rt::zeroed!(allocator_WasmModuleCoverageData), __args)
}

pub unsafe fn make_shared_6fcd(__args: *const usize, __args_2: *mut usize) -> shared_ptr_WasmWrapperHandle {
    allocate_shared_b134(rt::zeroed!(allocator_WasmWrapperHandle), __args, __args_2)
}

pub unsafe fn make_shared_e43b(__args: *mut usize, __args_2: *mut usize) -> shared_ptr_WasmWrapperHandle {
    allocate_shared_fc06(rt::zeroed!(allocator_WasmWrapperHandle), __args, __args_2)
}

pub unsafe fn make_shared_5b27(
    __args: *mut IdleTaskSupport,
    __args_2: *mut Option<unsafe fn() -> f64>,
) -> shared_ptr_DefaultForegroundTaskRunner {
    allocate_shared_3374(rt::zeroed!(allocator_DefaultForegroundTaskRunner), __args, __args_2)
}

pub unsafe fn make_shared_DefaultJobState_0a29(
    __args: *mut *mut Platform,
    __args_2: *mut __Cr_unique_ptr_JobTask_1a2db,
    __args_3: *mut TaskPriority,
    __args_4: *mut usize,
) -> shared_ptr_DefaultJobState {
    allocate_shared_DefaultJobState_233b(rt::zeroed!(allocator_DefaultJobState), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_a8b2(
    __args: *const i32,
    __args_2: *mut Option<unsafe fn() -> f64>,
    __args_3: *mut Thread_Priority,
) -> shared_ptr_DefaultWorkerThreadsTaskRunner {
    allocate_shared_1b77(rt::zeroed!(allocator_DefaultWorkerThreadsTaskRunner), __args, __args_2, __args_3)
}

pub unsafe fn make_shared_InjectedScript_d95f(
    __args: *mut *mut InspectedContext,
    __args_2: *mut i32,
) -> shared_ptr_InjectedScript {
    allocate_shared_InjectedScript_95ba(rt::zeroed!(allocator_InjectedScript), __args, __args_2)
}

pub unsafe fn make_shared_StackFrame_3693(
    __args: *mut String16,
    __args_2: *mut i32,
    __args_3: *mut String16,
    __args_4: *mut i32,
    __args_5: *mut i32,
    __args_6: *mut bool,
    __args_7: *mut bool,
) -> shared_ptr_StackFrame {
    allocate_shared_StackFrame_faaa(
        rt::zeroed!(allocator_StackFrame),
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
    __args: *mut *mut V8InspectorClient,
    __args_2: *mut i32,
) -> shared_ptr_V8DebuggerBarrier {
    allocate_shared_7fa4(rt::zeroed!(allocator_V8DebuggerBarrier), __args, __args_2)
}

pub unsafe fn make_shared_AsyncCallbacks_0() -> shared_ptr_AsyncCallbacks {
    allocate_shared_AsyncCallbacks_3967(rt::zeroed!(allocator_AsyncCallbacks))
}

#[inline]
pub unsafe fn op_eq_BackingStore_BackingStore(
    __x: __Cr_shared_ptr_BackingStore_908c5,
    __y: __Cr_shared_ptr_BackingStore_908c5,
) -> bool {
    __x.get() == __y.get()
}

#[inline]
pub unsafe fn op_eq_NativeModule_NativeModule(__x: shared_ptr_NativeModule, __y: shared_ptr_NativeModule) -> bool {
    __x.get() == __y.get()
}

#[inline]
pub unsafe fn op_eq_91f0(__x: shared_ptr_WasmWrapperHandle, __y: shared_ptr_WasmWrapperHandle) -> bool {
    __x.get() == __y.get()
}

#[inline]
pub unsafe fn op_eq_EvaluateCallback_84db(__x: shared_ptr_EvaluateCallback, __y: shared_ptr_EvaluateCallback) -> bool {
    __x.get() == __y.get()
}

pub unsafe fn op_cmp_NativeModule_NativeModule(
    __x: shared_ptr_NativeModule,
    __y: shared_ptr_NativeModule,
) -> strong_ordering {
    rt::zeroed!(compare_three_way).call_NativeModule_ptr_ae7b(__x.get(), __y.get())
}

#[inline]
pub unsafe fn op_eq_Collator(__x: shared_ptr_Collator, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_ListFormatter(__x: shared_ptr_ListFormatter, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_RelativeDateTimeFormatter(__x: shared_ptr_RelativeDateTimeFormatter, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}

#[inline]
pub unsafe fn op_eq_SimpleDateFormat(__x: shared_ptr_SimpleDateFormat, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_LocalizedNumberFormatter(__x: shared_ptr_LocalizedNumberFormatter, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}

#[inline]
pub unsafe fn op_eq_BackingStore(__x: __Cr_shared_ptr_BackingStore_908c5, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}

#[inline]
pub unsafe fn op_eq_CompilationStatistics(__x: shared_ptr_CompilationStatistics, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}

#[inline]
pub unsafe fn op_eq_DisplayNamesInternal(__x: shared_ptr_DisplayNamesInternal, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}

#[inline]
pub unsafe fn op_eq_OsrHelper(__x: shared_ptr_OsrHelper, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_NativeModule(__x: shared_ptr_NativeModule, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_StreamingDecoder(__x: shared_ptr_StreamingDecoder, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_WasmModule(__x: shared_ptr_WasmModule, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_Recorder(__x: __Cr_shared_ptr_Recorder_1edf9, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_DefaultJobState(__x: shared_ptr_DefaultJobState, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn __Cr_static_pointer_cast_BackingStore_BackingStoreBase_shared_ptr_BackingStoreBase_ref_1082_edfb1(
    __r: shared_ptr_BackingStoreBase,
) -> __Cr_shared_ptr_BackingStore_e6e27 {
    __Cr_shared_ptr_BackingStore_e6e27::new_BackingStoreBase(
        __r,
        __r.get() as *mut crate::include::v8_array_buffer::BackingStore,
    )
}

#[inline]
pub unsafe fn __Cr_static_pointer_cast_BackingStore_BackingStoreBase_shared_ptr_BackingStoreBase_ref_1082_c3b1f(
    __r: shared_ptr_BackingStoreBase,
) -> __Cr_shared_ptr_BackingStore_908c5 {
    __Cr_shared_ptr_BackingStore_908c5::new_BackingStoreBase(__r, __r.get() as *mut BackingStore)
}

pub unsafe fn static_pointer_cast_Collator_UMemory(__r: *mut shared_ptr_UMemory) -> shared_ptr_Collator {
    shared_ptr_Collator::new_UMemory(__r, (*__r).get() as *mut Collator)
}

pub unsafe fn static_pointer_cast_SimpleDateFormat_UMemory(
    __r: *mut shared_ptr_UMemory,
) -> shared_ptr_SimpleDateFormat {
    shared_ptr_SimpleDateFormat::new_UMemory(__r, (*__r).get() as *mut SimpleDateFormat)
}

pub unsafe fn static_pointer_cast_LocalizedNumberFormatter_UMemory(
    __r: *mut shared_ptr_UMemory,
) -> shared_ptr_LocalizedNumberFormatter {
    let p_1 = (*__r).get();
    shared_ptr_LocalizedNumberFormatter::new_UMemory(
        __r,
        if p_1.is_null() {
            std::ptr::null_mut::<LocalizedNumberFormatter>()
        } else {
            (p_1 as *mut u8).sub(288) as *mut LocalizedNumberFormatter
        },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_PageAllocator {
    pub __ptr_: *mut PageAllocator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_PageAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_PageAllocator) { weak_ptr_PageAllocator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_BackingStore {
    pub __ptr_: *mut BackingStore,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_BackingStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_BackingStore) { weak_ptr_BackingStore::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_Counters {
    pub __ptr_: *mut Counters,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_Counters {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_Counters) { weak_ptr_Counters::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_Recorder {
    pub __ptr_: *mut Recorder,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_Recorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_Recorder) { weak_ptr_Recorder::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_NativeModule {
    pub __ptr_: *mut NativeModule,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_NativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_NativeModule) { weak_ptr_NativeModule::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_WasmWrapperHandle {
    pub __ptr_: *mut WasmWrapperHandle,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_WasmWrapperHandle {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_WasmWrapperHandle) { weak_ptr_WasmWrapperHandle::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_DefaultJobState {
    pub __ptr_: *mut DefaultJobState,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_DefaultJobState {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_DefaultJobState) { weak_ptr_DefaultJobState::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_AsyncStackTrace {
    pub __ptr_: *mut AsyncStackTrace,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_AsyncStackTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_AsyncStackTrace) { weak_ptr_AsyncStackTrace::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_EvaluateCallback {
    pub __ptr_: *mut EvaluateCallback,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_EvaluateCallback {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_EvaluateCallback) { weak_ptr_EvaluateCallback::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_StackFrame {
    pub __ptr_: *mut StackFrame,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_V8DebuggerBarrier {
    pub __ptr_: *mut V8DebuggerBarrier,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_AsyncCallbacks {
    pub __ptr_: *mut V8HeapProfilerAgentImpl_AsyncCallbacks,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_V8InspectorSessionImpl {
    pub __ptr_: *mut V8InspectorSessionImpl,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_V8InspectorSessionImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_V8InspectorSessionImpl) { weak_ptr_V8InspectorSessionImpl::dtor(this) }
}

impl weak_ptr_PageAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<PageAllocator>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl weak_ptr_Counters {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<Counters>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl weak_ptr_Recorder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<Recorder>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl weak_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<WasmWrapperHandle>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl weak_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<DefaultJobState>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<AsyncStackTrace>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl weak_ptr_V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<V8InspectorSessionImpl>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl weak_ptr_PageAllocator {
    #[inline]
    pub unsafe fn new_PageAllocator_0(__r: shared_ptr_PageAllocator) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_BackingStore {
    #[inline]
    pub unsafe fn new_BackingStore_0(__r: __Cr_shared_ptr_BackingStore_908c5) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_Counters {
    #[inline]
    pub unsafe fn new_Counters_0(__r: shared_ptr_Counters) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_Recorder {
    #[inline]
    pub unsafe fn new_Recorder_0(__r: __Cr_shared_ptr_Recorder_807f7) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn new_NativeModule_0(__r: shared_ptr_NativeModule) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn new_WasmWrapperHandle_0(__r: shared_ptr_WasmWrapperHandle) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn new_DefaultJobState_0(__r: shared_ptr_DefaultJobState) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn new_AsyncStackTrace_0(__r: shared_ptr_AsyncStackTrace) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn new_EvaluateCallback_0(__r: shared_ptr_EvaluateCallback) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_StackFrame {
    #[inline]
    pub unsafe fn new_StackFrame_0(__r: shared_ptr_StackFrame) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn new_V8DebuggerBarrier_0(__r: shared_ptr_V8DebuggerBarrier) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_AsyncCallbacks {
    #[inline]
    pub unsafe fn new_AsyncCallbacks_0(__r: shared_ptr_AsyncCallbacks) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn new_V8InspectorSessionImpl_0(__r: shared_ptr_V8InspectorSessionImpl) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_BackingStore {
    #[inline]
    pub unsafe fn __Cr_new_weak_ptr_BackingStore_ref_c7cc3(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn __Cr_new_weak_ptr_NativeModule_ref_8ba5e(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn new_weak_ptr_AsyncStackTrace_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn __Cr_new_weak_ptr_EvaluateCallback_ref_6fba8(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_PageAllocator {
    #[inline]
    pub unsafe fn new_weak_ptr_PageAllocator_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<PageAllocator>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl weak_ptr_BackingStore {
    #[inline]
    pub unsafe fn __Cr_new_weak_ptr_BackingStore_ref_000ef(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<BackingStore>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn __Cr_new_weak_ptr_NativeModule_ref_92a9f(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<NativeModule>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl weak_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn new_weak_ptr_DefaultJobState_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<DefaultJobState>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl weak_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn __Cr_new_weak_ptr_EvaluateCallback_ref_41bc4(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<EvaluateCallback>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl weak_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn new(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<V8DebuggerBarrier>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl weak_ptr_V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn new_weak_ptr_V8InspectorSessionImpl_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<V8InspectorSessionImpl>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl weak_ptr_PageAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_BackingStore {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_Counters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_Recorder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_StackFrame {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_AsyncCallbacks {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_PageAllocator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_weak_ptr_PageAllocator_ref(__r)).0, this);
        this
    }
}

impl weak_ptr_V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_weak_ptr_V8InspectorSessionImpl_ref(__r)).0, this);
        this
    }
}

impl weak_ptr_Counters {
    #[inline]
    pub unsafe fn op_assign_Counters_0(this: *mut Self, __r: shared_ptr_Counters) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_Counters_0(__r)).0, this);
        this
    }
}

impl weak_ptr_Recorder {
    #[inline]
    pub unsafe fn op_assign_Recorder_0(this: *mut Self, __r: __Cr_shared_ptr_Recorder_807f7) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_Recorder_0(__r)).0, this);
        this
    }
}

impl weak_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn op_assign_WasmWrapperHandle_0(this: *mut Self, __r: shared_ptr_WasmWrapperHandle) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_WasmWrapperHandle_0(__r)).0, this);
        this
    }
}

impl weak_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn op_assign_DefaultJobState_0(this: *mut Self, __r: shared_ptr_DefaultJobState) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_DefaultJobState_0(__r)).0, this);
        this
    }
}

impl weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn op_assign_AsyncStackTrace_0(this: *mut Self, __r: shared_ptr_AsyncStackTrace) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_AsyncStackTrace_0(__r)).0, this);
        this
    }
}

impl weak_ptr_PageAllocator {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_PageAllocator_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl weak_ptr_Counters {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_Counters_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl weak_ptr_Recorder {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        __Cr_swap_Recorder_ptr_Recorder_ptr_ref_Recorder_ptr_ref_41_17b1d(
            &raw mut (*this).__ptr_,
            &raw mut (*__r).__ptr_,
        );
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl weak_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_WasmWrapperHandle_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl weak_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_DefaultJobState_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_AsyncStackTrace_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl weak_ptr_V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_V8InspectorSessionImpl_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl weak_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn use_count(self) -> isize {
        if !self.__cntrl_.is_null() { __shared_weak_count::use_count(self.__cntrl_) } else { 0 }
    }
}

impl weak_ptr_PageAllocator {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

impl weak_ptr_BackingStore {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

impl weak_ptr_Counters {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

impl weak_ptr_Recorder {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

impl weak_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

impl weak_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

impl weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

impl weak_ptr_StackFrame {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

impl weak_ptr_PageAllocator {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr_PageAllocator {
        let mut r = shared_ptr_PageAllocator::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}

impl weak_ptr_BackingStore {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> __Cr_shared_ptr_BackingStore_908c5 {
        let mut r = __Cr_shared_ptr_BackingStore_908c5::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}

impl weak_ptr_NativeModule {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr_NativeModule {
        let mut r = shared_ptr_NativeModule::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}

impl weak_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr_WasmWrapperHandle {
        let mut r = shared_ptr_WasmWrapperHandle::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}

impl weak_ptr_DefaultJobState {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr_DefaultJobState {
        let mut r = shared_ptr_DefaultJobState::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}

impl weak_ptr_AsyncStackTrace {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr_AsyncStackTrace {
        let mut r = shared_ptr_AsyncStackTrace::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}

impl weak_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr_EvaluateCallback {
        let mut r = shared_ptr_EvaluateCallback::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}

impl weak_ptr_StackFrame {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr_StackFrame {
        let mut r = shared_ptr_StackFrame::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}

impl weak_ptr_V8DebuggerBarrier {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr_V8DebuggerBarrier {
        let mut r = shared_ptr_V8DebuggerBarrier::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}

impl weak_ptr_AsyncCallbacks {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr_AsyncCallbacks {
        let mut r = shared_ptr_AsyncCallbacks::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}

impl weak_ptr_V8InspectorSessionImpl {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr_V8InspectorSessionImpl {
        let mut r = shared_ptr_V8InspectorSessionImpl::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct enable_shared_from_this_Counters {
    pub __weak_this_: weak_ptr_Counters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct enable_shared_from_this_Recorder {
    pub __weak_this_: weak_ptr_Recorder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct enable_shared_from_this_DefaultJobState {
    pub __weak_this_: weak_ptr_DefaultJobState,
}

impl enable_shared_from_this_Counters {
    #[inline]
    pub unsafe fn new() -> Self { Self { __weak_this_: weak_ptr_Counters::new() } }
}

impl enable_shared_from_this_Recorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { __weak_this_: weak_ptr_Recorder::new() } }
}

impl enable_shared_from_this_DefaultJobState {
    #[inline]
    pub unsafe fn new() -> Self { Self { __weak_this_: weak_ptr_DefaultJobState::new() } }
}

impl enable_shared_from_this_Counters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { weak_ptr_Counters::dtor(&raw mut (*this).__weak_this_); }
}

impl enable_shared_from_this_Recorder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { weak_ptr_Recorder::dtor(&raw mut (*this).__weak_this_); }
}

impl enable_shared_from_this_DefaultJobState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { weak_ptr_DefaultJobState::dtor(&raw mut (*this).__weak_this_); }
}

impl enable_shared_from_this_Recorder {
    #[inline]
    pub unsafe fn shared_from_this(this: *mut Self) -> __Cr_shared_ptr_Recorder_807f7 {
        __Cr_shared_ptr_Recorder_807f7::new_Recorder_0((*this).__weak_this_)
    }
}

impl enable_shared_from_this_DefaultJobState {
    #[inline]
    pub unsafe fn shared_from_this(this: *mut Self) -> shared_ptr_DefaultJobState {
        shared_ptr_DefaultJobState::new_DefaultJobState_0((*this).__weak_this_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_shared_ptr_WasmWrapperHandle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_shared_ptr_EvaluateCallback {
    pub _empty: u8,
}

impl hash_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn call(self, __ptr: shared_ptr_WasmWrapperHandle) -> usize {
        rt::zeroed!(hash_WasmWrapperHandle_ptr).call(__ptr.get())
    }
}

impl hash_shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn call(self, __ptr: shared_ptr_EvaluateCallback) -> usize {
        rt::zeroed!(hash_EvaluateCallback_ptr).call(__ptr.get())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __sp_mut {
    pub __lx_: *mut rt::c_void,
}

pub unsafe fn atomic_load_UniqueArray_const_u8(
    __p: *const shared_ptr_UniqueArray_const_u8,
) -> shared_ptr_UniqueArray_const_u8 {
    let m: *mut __sp_mut = __get_sp_mut(__p as *const rt::c_void);
    __Cr_lock_589e5(m);
    let mut q = shared_ptr_UniqueArray_const_u8::__Cr_new_shared_ptr_UniqueArray_const_u8_ref_ae562(*__p);
    let ___q = rt::guard(&raw mut q);
    __Cr_unlock_0c795(m);
    ___q.forget();
    q
}

pub unsafe fn atomic_store_UniqueArray_const_u8(
    __p: *mut shared_ptr_UniqueArray_const_u8,
    mut __r: shared_ptr_UniqueArray_const_u8,
) {
    let ___r = rt::guard(&raw mut __r);
    let m: *mut __sp_mut = __get_sp_mut(__p as *const rt::c_void);
    __Cr_lock_589e5(m);
    shared_ptr_UniqueArray_const_u8::swap(__p, &raw mut __r);
    __Cr_unlock_0c795(m);
}
