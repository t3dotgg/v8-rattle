// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-inspector.h
// What libv8.so has in another form than include/v8_inspector.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBufferVtable {
    pub destroy: unsafe extern "C" fn(*mut StringBuffer),
    pub delete: unsafe extern "C" fn(*mut StringBuffer),
    pub string: unsafe extern "C" fn(*const StringBuffer) -> StringView,
}

unsafe extern "C" fn string_buffer_vtable_destroy(p0: *mut StringBuffer) { StringBuffer::destroy(p0) }

unsafe extern "C" fn string_buffer_vtable_delete(p0: *mut StringBuffer) {
    StringBuffer::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn string_buffer_vtable_string(p0: *const StringBuffer) -> StringView { rt::pure_virtual() }

pub static STRING_BUFFER_VTABLE: rt::Const<(rt::VTable<StringBufferVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringBufferVtable {
        destroy: string_buffer_vtable_destroy,
        delete: string_buffer_vtable_delete,
        string: string_buffer_vtable_string,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTraceVtable {
    pub first_non_empty_source_url: unsafe extern "C" fn(*const V8StackTrace) -> StringView,
    pub is_empty: unsafe extern "C" fn(*const V8StackTrace) -> bool,
    pub top_source_url: unsafe extern "C" fn(*const V8StackTrace) -> StringView,
    pub top_line_number: unsafe extern "C" fn(*const V8StackTrace) -> i32,
    pub top_column_number: unsafe extern "C" fn(*const V8StackTrace) -> i32,
    pub top_script_id: unsafe extern "C" fn(*const V8StackTrace) -> i32,
    pub top_function_name: unsafe extern "C" fn(*const V8StackTrace) -> StringView,
    pub is_top_script_opaque: unsafe extern "C" fn(*const V8StackTrace) -> bool,
    pub destroy: unsafe extern "C" fn(*mut V8StackTrace),
    pub delete: unsafe extern "C" fn(*mut V8StackTrace),
    pub build_inspector_object: unsafe extern "C" fn(*const V8StackTrace, i32) -> usize,
    pub to_string: unsafe extern "C" fn(*const V8StackTrace) -> usize,
    pub clone: unsafe extern "C" fn(*mut V8StackTrace) -> usize,
    pub frames: unsafe extern "C" fn(*mut vector<V8StackFrame, allocator<V8StackFrame>>, *const V8StackTrace),
}

unsafe extern "C" fn v8_stack_trace_vtable_first_non_empty_source_url(p0: *const V8StackTrace) -> StringView {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_stack_trace_vtable_is_empty(p0: *const V8StackTrace) -> bool { rt::pure_virtual() }

unsafe extern "C" fn v8_stack_trace_vtable_top_source_url(p0: *const V8StackTrace) -> StringView { rt::pure_virtual() }

unsafe extern "C" fn v8_stack_trace_vtable_top_line_number(p0: *const V8StackTrace) -> i32 { rt::pure_virtual() }

unsafe extern "C" fn v8_stack_trace_vtable_top_column_number(p0: *const V8StackTrace) -> i32 { rt::pure_virtual() }

unsafe extern "C" fn v8_stack_trace_vtable_top_script_id(p0: *const V8StackTrace) -> i32 { rt::pure_virtual() }

unsafe extern "C" fn v8_stack_trace_vtable_top_function_name(p0: *const V8StackTrace) -> StringView {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_stack_trace_vtable_is_top_script_opaque(p0: *const V8StackTrace) -> bool { rt::pure_virtual() }

unsafe extern "C" fn v8_stack_trace_vtable_destroy(p0: *mut V8StackTrace) { V8StackTrace::destroy(p0) }

unsafe extern "C" fn v8_stack_trace_vtable_delete(p0: *mut V8StackTrace) {
    V8StackTrace::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn v8_stack_trace_vtable_build_inspector_object(p0: *const V8StackTrace, p1: i32) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_stack_trace_vtable_to_string(p0: *const V8StackTrace) -> usize { rt::pure_virtual() }

unsafe extern "C" fn v8_stack_trace_vtable_clone(p0: *mut V8StackTrace) -> usize { rt::pure_virtual() }

unsafe extern "C" fn v8_stack_trace_vtable_frames(
    p0: *mut vector<V8StackFrame, allocator<V8StackFrame>>,
    p1: *const V8StackTrace,
) {
    rt::pure_virtual()
}

pub static V8_STACK_TRACE_VTABLE: rt::Const<(rt::VTable<V8StackTraceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8StackTraceVtable {
        first_non_empty_source_url: v8_stack_trace_vtable_first_non_empty_source_url,
        is_empty: v8_stack_trace_vtable_is_empty,
        top_source_url: v8_stack_trace_vtable_top_source_url,
        top_line_number: v8_stack_trace_vtable_top_line_number,
        top_column_number: v8_stack_trace_vtable_top_column_number,
        top_script_id: v8_stack_trace_vtable_top_script_id,
        top_function_name: v8_stack_trace_vtable_top_function_name,
        is_top_script_opaque: v8_stack_trace_vtable_is_top_script_opaque,
        destroy: v8_stack_trace_vtable_destroy,
        delete: v8_stack_trace_vtable_delete,
        build_inspector_object: v8_stack_trace_vtable_build_inspector_object,
        to_string: v8_stack_trace_vtable_to_string,
        clone: v8_stack_trace_vtable_clone,
        frames: v8_stack_trace_vtable_frames,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionInspectableVtable {
    pub get: unsafe extern "C" fn(*mut V8InspectorSessionInspectable, usize) -> usize,
    pub destroy: unsafe extern "C" fn(*mut V8InspectorSessionInspectable),
    pub delete: unsafe extern "C" fn(*mut V8InspectorSessionInspectable),
}

unsafe extern "C" fn v8_inspector_session_inspectable_vtable_get(
    p0: *mut V8InspectorSessionInspectable,
    p1: usize,
) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_inspectable_vtable_destroy(p0: *mut V8InspectorSessionInspectable) {
    V8InspectorSessionInspectable::destroy(p0)
}

unsafe extern "C" fn v8_inspector_session_inspectable_vtable_delete(p0: *mut V8InspectorSessionInspectable) {
    V8InspectorSessionInspectable::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static V8_INSPECTOR_SESSION_INSPECTABLE_VTABLE: rt::Const<(rt::VTable<V8InspectorSessionInspectableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorSessionInspectableVtable {
            get: v8_inspector_session_inspectable_vtable_get,
            destroy: v8_inspector_session_inspectable_vtable_destroy,
            delete: v8_inspector_session_inspectable_vtable_delete,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionVtable {
    pub destroy: unsafe extern "C" fn(*mut V8InspectorSession),
    pub delete: unsafe extern "C" fn(*mut V8InspectorSession),
    pub add_inspected_object: unsafe extern "C" fn(*mut V8InspectorSession, usize),
    pub dispatch_protocol_message: unsafe extern "C" fn(*mut V8InspectorSession, StringView, StringView),
    pub state: unsafe extern "C" fn(*mut vector<u8, allocator<u8>>, *mut V8InspectorSession),
    pub supported_domains: unsafe extern "C" fn(*mut VectorDomain, *mut V8InspectorSession),
    pub schedule_pause_on_next_statement: unsafe extern "C" fn(*mut V8InspectorSession, StringView, StringView),
    pub cancel_pause_on_next_statement: unsafe extern "C" fn(*mut V8InspectorSession),
    pub break_program: unsafe extern "C" fn(*mut V8InspectorSession, StringView, StringView),
    pub set_skip_all_pauses: unsafe extern "C" fn(*mut V8InspectorSession, bool),
    pub set_skip_all_pauses_for_internal_use: unsafe extern "C" fn(*mut V8InspectorSession, bool),
    pub resume: unsafe extern "C" fn(*mut V8InspectorSession, bool),
    pub step_over: unsafe extern "C" fn(*mut V8InspectorSession),
    pub search_in_text_by_lines:
        unsafe extern "C" fn(*mut VectorSearchMatch, *mut V8InspectorSession, StringView, StringView, bool, bool),
    pub wrap_object: unsafe extern "C" fn(*mut V8InspectorSession, usize, usize, StringView, bool) -> usize,
    pub unwrap_object: unsafe extern "C" fn(
        *mut V8InspectorSession,
        *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
        StringView,
        *mut Local<Value>,
        *mut Local<Context>,
        *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) -> bool,
    pub release_object_group: unsafe extern "C" fn(*mut V8InspectorSession, StringView),
    pub trigger_precise_coverage_delta_update: unsafe extern "C" fn(*mut V8InspectorSession, StringView),
    pub evaluate: unsafe extern "C" fn(*mut V8InspectorSession, usize, StringView, bool) -> EvaluateResult,
    pub stop: unsafe extern "C" fn(*mut V8InspectorSession),
}

unsafe extern "C" fn v8_inspector_session_vtable_destroy(p0: *mut V8InspectorSession) {
    V8InspectorSession::destroy(p0)
}

unsafe extern "C" fn v8_inspector_session_vtable_delete(p0: *mut V8InspectorSession) {
    V8InspectorSession::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn v8_inspector_session_vtable_add_inspected_object(p0: *mut V8InspectorSession, p1: usize) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_dispatch_protocol_message(
    p0: *mut V8InspectorSession,
    p1: StringView,
    p2: StringView,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_state(
    p0: *mut vector<u8, allocator<u8>>,
    p1: *mut V8InspectorSession,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_supported_domains(p0: *mut VectorDomain, p1: *mut V8InspectorSession) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_schedule_pause_on_next_statement(
    p0: *mut V8InspectorSession,
    p1: StringView,
    p2: StringView,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_cancel_pause_on_next_statement(p0: *mut V8InspectorSession) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_break_program(
    p0: *mut V8InspectorSession,
    p1: StringView,
    p2: StringView,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_set_skip_all_pauses(p0: *mut V8InspectorSession, p1: bool) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_set_skip_all_pauses_for_internal_use(
    p0: *mut V8InspectorSession,
    p1: bool,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_resume(p0: *mut V8InspectorSession, p1: bool) { rt::pure_virtual() }

unsafe extern "C" fn v8_inspector_session_vtable_step_over(p0: *mut V8InspectorSession) { rt::pure_virtual() }

unsafe extern "C" fn v8_inspector_session_vtable_search_in_text_by_lines(
    p0: *mut VectorSearchMatch,
    p1: *mut V8InspectorSession,
    p2: StringView,
    p3: StringView,
    p4: bool,
    p5: bool,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_wrap_object(
    p0: *mut V8InspectorSession,
    p1: usize,
    p2: usize,
    p3: StringView,
    p4: bool,
) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_unwrap_object(
    p0: *mut V8InspectorSession,
    p1: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    p2: StringView,
    p3: *mut Local<Value>,
    p4: *mut Local<Context>,
    p5: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_release_object_group(p0: *mut V8InspectorSession, p1: StringView) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_trigger_precise_coverage_delta_update(
    p0: *mut V8InspectorSession,
    p1: StringView,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_evaluate(
    p0: *mut V8InspectorSession,
    p1: usize,
    p2: StringView,
    p3: bool,
) -> EvaluateResult {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_session_vtable_stop(p0: *mut V8InspectorSession) { rt::pure_virtual() }

pub static V8_INSPECTOR_SESSION_VTABLE: rt::Const<(rt::VTable<V8InspectorSessionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorSessionVtable {
            destroy: v8_inspector_session_vtable_destroy,
            delete: v8_inspector_session_vtable_delete,
            add_inspected_object: v8_inspector_session_vtable_add_inspected_object,
            dispatch_protocol_message: v8_inspector_session_vtable_dispatch_protocol_message,
            state: v8_inspector_session_vtable_state,
            supported_domains: v8_inspector_session_vtable_supported_domains,
            schedule_pause_on_next_statement: v8_inspector_session_vtable_schedule_pause_on_next_statement,
            cancel_pause_on_next_statement: v8_inspector_session_vtable_cancel_pause_on_next_statement,
            break_program: v8_inspector_session_vtable_break_program,
            set_skip_all_pauses: v8_inspector_session_vtable_set_skip_all_pauses,
            set_skip_all_pauses_for_internal_use: v8_inspector_session_vtable_set_skip_all_pauses_for_internal_use,
            resume: v8_inspector_session_vtable_resume,
            step_over: v8_inspector_session_vtable_step_over,
            search_in_text_by_lines: v8_inspector_session_vtable_search_in_text_by_lines,
            wrap_object: v8_inspector_session_vtable_wrap_object,
            unwrap_object: v8_inspector_session_vtable_unwrap_object,
            release_object_group: v8_inspector_session_vtable_release_object_group,
            trigger_precise_coverage_delta_update: v8_inspector_session_vtable_trigger_precise_coverage_delta_update,
            evaluate: v8_inspector_session_vtable_evaluate,
            stop: v8_inspector_session_vtable_stop,
        },
    },));

impl DeepSerializedValue {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::destroy_string_buffer(&raw mut (*this).type_);
    }
}

impl DeepSerializationResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::destroy_string_buffer(&raw mut (*this).error_message);
        unique_ptr::<DeepSerializedValue, default_delete<DeepSerializedValue>>::destroy_2::<()>(
            &raw mut (*this).serialized_value,
        );
    }
}

impl V8InspectorClient {
    #[inline]
    pub unsafe fn run_message_loop_on_instrumentation_pause(this: *mut Self, context_group_id: i32) {
        ((**(this as *const *const V8InspectorClientVtable)).run_message_loop_on_pause)(this, context_group_id);
    }

    #[inline]
    pub unsafe fn console_api_message_i32(
        this: *mut Self,
        context_group_id: i32,
        context_id: i32,
        level_: MessageErrorLevel,
        message: *const StringView,
        url: *const StringView,
        line_number: u32,
        column_number: u32,
        stack_trace: *mut V8StackTrace,
    ) {
        ((**(this as *const *const V8InspectorClientVtable)).console_api_message)(
            this,
            context_group_id,
            level_,
            message,
            url,
            line_number,
            column_number,
            stack_trace,
        );
    }

    #[inline]
    pub unsafe fn start_repeating_timer(
        this: *mut Self,
        p1: f64,
        p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorClientVtable {
    pub destroy: unsafe extern "C" fn(*mut V8InspectorClient),
    pub delete: unsafe extern "C" fn(*mut V8InspectorClient),
    pub run_message_loop_on_pause: unsafe extern "C" fn(*mut V8InspectorClient, i32),
    pub run_message_loop_on_instrumentation_pause: unsafe extern "C" fn(*mut V8InspectorClient, i32),
    pub quit_message_loop_on_pause: unsafe extern "C" fn(*mut V8InspectorClient),
    pub run_if_waiting_for_debugger: unsafe extern "C" fn(*mut V8InspectorClient, i32),
    pub mute_metrics: unsafe extern "C" fn(*mut V8InspectorClient, i32),
    pub unmute_metrics: unsafe extern "C" fn(*mut V8InspectorClient, i32),
    pub begin_user_gesture: unsafe extern "C" fn(*mut V8InspectorClient),
    pub end_user_gesture: unsafe extern "C" fn(*mut V8InspectorClient),
    pub deep_serialize: unsafe extern "C" fn(*mut V8InspectorClient, usize, i32, usize) -> usize,
    pub value_subtype: unsafe extern "C" fn(*mut V8InspectorClient, usize) -> usize,
    pub description_for_value_subtype: unsafe extern "C" fn(*mut V8InspectorClient, usize, usize) -> usize,
    pub is_inspectable_heap_object: unsafe extern "C" fn(*mut V8InspectorClient, usize) -> bool,
    pub ensure_default_context_in_group: unsafe extern "C" fn(*mut V8InspectorClient, i32) -> usize,
    pub begin_ensure_all_contexts_in_group: unsafe extern "C" fn(*mut V8InspectorClient, i32),
    pub end_ensure_all_contexts_in_group: unsafe extern "C" fn(*mut V8InspectorClient, i32),
    pub install_additional_command_line_api: unsafe extern "C" fn(*mut V8InspectorClient, usize, usize),
    pub console_api_message: unsafe extern "C" fn(
        *mut V8InspectorClient,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub console_api_message_2: unsafe extern "C" fn(
        *mut V8InspectorClient,
        i32,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memory_info: unsafe extern "C" fn(*mut V8InspectorClient, *mut Isolate, usize) -> usize,
    pub console_time: unsafe extern "C" fn(*mut V8InspectorClient, *mut Isolate, usize),
    pub console_time_end: unsafe extern "C" fn(*mut V8InspectorClient, *mut Isolate, usize),
    pub console_time_stamp: unsafe extern "C" fn(*mut V8InspectorClient, *mut Isolate, usize),
    pub console_time_stamp_with_args:
        unsafe extern "C" fn(*mut V8InspectorClient, *mut Isolate, usize, *const LocalVector<Value>),
    pub console_clear: unsafe extern "C" fn(*mut V8InspectorClient, i32),
    pub current_time_ms: unsafe extern "C" fn(*mut V8InspectorClient) -> f64,
    pub start_repeating_timer: unsafe extern "C" fn(
        *mut V8InspectorClient,
        f64,
        Option<unsafe extern "C" fn(*mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub cancel_timer: unsafe extern "C" fn(*mut V8InspectorClient, *mut rt::c_void),
    pub can_execute_scripts: unsafe extern "C" fn(*mut V8InspectorClient, i32) -> bool,
    pub max_async_call_stack_depth_changed: unsafe extern "C" fn(*mut V8InspectorClient, i32),
    pub resource_name_to_url: unsafe extern "C" fn(*mut V8InspectorClient, *const StringView) -> usize,
    pub generate_unique_id: unsafe extern "C" fn(*mut V8InspectorClient) -> isize,
    pub dispatch_error: unsafe extern "C" fn(*mut V8InspectorClient, usize, usize, usize),
}

unsafe extern "C" fn v8_inspector_client_vtable_destroy(p0: *mut V8InspectorClient) { V8InspectorClient::destroy(p0) }

unsafe extern "C" fn v8_inspector_client_vtable_delete(p0: *mut V8InspectorClient) {
    V8InspectorClient::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn v8_inspector_client_vtable_run_message_loop_on_pause(p0: *mut V8InspectorClient, p1: i32) {
    V8InspectorClient::run_message_loop_on_pause(p0, p1)
}

unsafe extern "C" fn v8_inspector_client_vtable_run_message_loop_on_instrumentation_pause(
    p0: *mut V8InspectorClient,
    p1: i32,
) {
    V8InspectorClient::run_message_loop_on_instrumentation_pause(p0, p1)
}

unsafe extern "C" fn v8_inspector_client_vtable_quit_message_loop_on_pause(p0: *mut V8InspectorClient) {
    V8InspectorClient::quit_message_loop_on_pause(p0)
}

unsafe extern "C" fn v8_inspector_client_vtable_run_if_waiting_for_debugger(p0: *mut V8InspectorClient, p1: i32) {
    V8InspectorClient::run_if_waiting_for_debugger(p0, p1)
}

unsafe extern "C" fn v8_inspector_client_vtable_mute_metrics(p0: *mut V8InspectorClient, p1: i32) {
    V8InspectorClient::mute_metrics(p0, p1)
}

unsafe extern "C" fn v8_inspector_client_vtable_unmute_metrics(p0: *mut V8InspectorClient, p1: i32) {
    V8InspectorClient::unmute_metrics(p0, p1)
}

unsafe extern "C" fn v8_inspector_client_vtable_begin_user_gesture(p0: *mut V8InspectorClient) {
    V8InspectorClient::begin_user_gesture(p0)
}

unsafe extern "C" fn v8_inspector_client_vtable_end_user_gesture(p0: *mut V8InspectorClient) {
    V8InspectorClient::end_user_gesture(p0)
}

unsafe extern "C" fn v8_inspector_client_vtable_deep_serialize(
    p0: *mut V8InspectorClient,
    p1: usize,
    p2: i32,
    p3: usize,
) -> usize {
    rt::same_bytes(V8InspectorClient::deep_serialize(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3)))
}

unsafe extern "C" fn v8_inspector_client_vtable_value_subtype(p0: *mut V8InspectorClient, p1: usize) -> usize {
    rt::same_bytes(V8InspectorClient::value_subtype(p0, rt::same_bytes(p1)))
}

unsafe extern "C" fn v8_inspector_client_vtable_description_for_value_subtype(
    p0: *mut V8InspectorClient,
    p1: usize,
    p2: usize,
) -> usize {
    rt::same_bytes(V8InspectorClient::description_for_value_subtype(p0, rt::same_bytes(p1), rt::same_bytes(p2)))
}

unsafe extern "C" fn v8_inspector_client_vtable_is_inspectable_heap_object(
    p0: *mut V8InspectorClient,
    p1: usize,
) -> bool {
    V8InspectorClient::is_inspectable_heap_object(p0, rt::same_bytes(p1))
}

unsafe extern "C" fn v8_inspector_client_vtable_ensure_default_context_in_group(
    p0: *mut V8InspectorClient,
    p1: i32,
) -> usize {
    rt::same_bytes(V8InspectorClient::ensure_default_context_in_group(p0, p1))
}

unsafe extern "C" fn v8_inspector_client_vtable_begin_ensure_all_contexts_in_group(
    p0: *mut V8InspectorClient,
    p1: i32,
) {
    V8InspectorClient::begin_ensure_all_contexts_in_group(p0, p1)
}

unsafe extern "C" fn v8_inspector_client_vtable_end_ensure_all_contexts_in_group(p0: *mut V8InspectorClient, p1: i32) {
    V8InspectorClient::end_ensure_all_contexts_in_group(p0, p1)
}

unsafe extern "C" fn v8_inspector_client_vtable_install_additional_command_line_api(
    p0: *mut V8InspectorClient,
    p1: usize,
    p2: usize,
) {
    V8InspectorClient::install_additional_command_line_api(p0, rt::same_bytes(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn v8_inspector_client_vtable_console_api_message(
    p0: *mut V8InspectorClient,
    p1: i32,
    p2: MessageErrorLevel,
    p3: *const StringView,
    p4: *const StringView,
    p5: u32,
    p6: u32,
    p7: *mut V8StackTrace,
) {
    V8InspectorClient::console_api_message(p0, p1, p2, p3, p4, p5, p6, p7)
}

unsafe extern "C" fn v8_inspector_client_vtable_console_api_message_2(
    p0: *mut V8InspectorClient,
    p1: i32,
    p2: i32,
    p3: MessageErrorLevel,
    p4: *const StringView,
    p5: *const StringView,
    p6: u32,
    p7: u32,
    p8: *mut V8StackTrace,
) {
    V8InspectorClient::console_api_message_i32(p0, p1, p2, p3, p4, p5, p6, p7, p8)
}

unsafe extern "C" fn v8_inspector_client_vtable_memory_info(
    p0: *mut V8InspectorClient,
    p1: *mut Isolate,
    p2: usize,
) -> usize {
    rt::same_bytes(V8InspectorClient::memory_info(p0, p1, rt::same_bytes(p2)))
}

unsafe extern "C" fn v8_inspector_client_vtable_console_time(p0: *mut V8InspectorClient, p1: *mut Isolate, p2: usize) {
    V8InspectorClient::console_time(p0, p1, rt::same_bytes(p2))
}

unsafe extern "C" fn v8_inspector_client_vtable_console_time_end(
    p0: *mut V8InspectorClient,
    p1: *mut Isolate,
    p2: usize,
) {
    V8InspectorClient::console_time_end(p0, p1, rt::same_bytes(p2))
}

unsafe extern "C" fn v8_inspector_client_vtable_console_time_stamp(
    p0: *mut V8InspectorClient,
    p1: *mut Isolate,
    p2: usize,
) {
    V8InspectorClient::console_time_stamp(p0, p1, rt::same_bytes(p2))
}

unsafe extern "C" fn v8_inspector_client_vtable_console_time_stamp_with_args(
    p0: *mut V8InspectorClient,
    p1: *mut Isolate,
    p2: usize,
    p3: *const LocalVector<Value>,
) {
    V8InspectorClient::console_time_stamp_with_args(p0, p1, rt::same_bytes(p2), p3)
}

unsafe extern "C" fn v8_inspector_client_vtable_console_clear(p0: *mut V8InspectorClient, p1: i32) {
    V8InspectorClient::console_clear(p0, p1)
}

unsafe extern "C" fn v8_inspector_client_vtable_current_time_ms(p0: *mut V8InspectorClient) -> f64 {
    V8InspectorClient::current_time_ms(p0)
}

unsafe extern "C" fn v8_inspector_client_vtable_start_repeating_timer(
    p0: *mut V8InspectorClient,
    p1: f64,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    p3: *mut rt::c_void,
) {
    V8InspectorClient::start_repeating_timer(p0, p1, p2, p3)
}

unsafe extern "C" fn v8_inspector_client_vtable_cancel_timer(p0: *mut V8InspectorClient, p1: *mut rt::c_void) {
    V8InspectorClient::cancel_timer(p0, p1)
}

unsafe extern "C" fn v8_inspector_client_vtable_can_execute_scripts(p0: *mut V8InspectorClient, p1: i32) -> bool {
    V8InspectorClient::can_execute_scripts(p0, p1)
}

unsafe extern "C" fn v8_inspector_client_vtable_max_async_call_stack_depth_changed(
    p0: *mut V8InspectorClient,
    p1: i32,
) {
    V8InspectorClient::max_async_call_stack_depth_changed(p0, p1)
}

unsafe extern "C" fn v8_inspector_client_vtable_resource_name_to_url(
    p0: *mut V8InspectorClient,
    p1: *const StringView,
) -> usize {
    rt::same_bytes(V8InspectorClient::resource_name_to_url(p0, p1))
}

unsafe extern "C" fn v8_inspector_client_vtable_generate_unique_id(p0: *mut V8InspectorClient) -> isize {
    V8InspectorClient::generate_unique_id(p0)
}

unsafe extern "C" fn v8_inspector_client_vtable_dispatch_error(
    p0: *mut V8InspectorClient,
    p1: usize,
    p2: usize,
    p3: usize,
) {
    V8InspectorClient::dispatch_error(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

pub static V8_INSPECTOR_CLIENT_VTABLE: rt::Const<(rt::VTable<V8InspectorClientVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorClientVtable {
            destroy: v8_inspector_client_vtable_destroy,
            delete: v8_inspector_client_vtable_delete,
            run_message_loop_on_pause: v8_inspector_client_vtable_run_message_loop_on_pause,
            run_message_loop_on_instrumentation_pause:
                v8_inspector_client_vtable_run_message_loop_on_instrumentation_pause,
            quit_message_loop_on_pause: v8_inspector_client_vtable_quit_message_loop_on_pause,
            run_if_waiting_for_debugger: v8_inspector_client_vtable_run_if_waiting_for_debugger,
            mute_metrics: v8_inspector_client_vtable_mute_metrics,
            unmute_metrics: v8_inspector_client_vtable_unmute_metrics,
            begin_user_gesture: v8_inspector_client_vtable_begin_user_gesture,
            end_user_gesture: v8_inspector_client_vtable_end_user_gesture,
            deep_serialize: v8_inspector_client_vtable_deep_serialize,
            value_subtype: v8_inspector_client_vtable_value_subtype,
            description_for_value_subtype: v8_inspector_client_vtable_description_for_value_subtype,
            is_inspectable_heap_object: v8_inspector_client_vtable_is_inspectable_heap_object,
            ensure_default_context_in_group: v8_inspector_client_vtable_ensure_default_context_in_group,
            begin_ensure_all_contexts_in_group: v8_inspector_client_vtable_begin_ensure_all_contexts_in_group,
            end_ensure_all_contexts_in_group: v8_inspector_client_vtable_end_ensure_all_contexts_in_group,
            install_additional_command_line_api: v8_inspector_client_vtable_install_additional_command_line_api,
            console_api_message: v8_inspector_client_vtable_console_api_message,
            console_api_message_2: v8_inspector_client_vtable_console_api_message_2,
            memory_info: v8_inspector_client_vtable_memory_info,
            console_time: v8_inspector_client_vtable_console_time,
            console_time_end: v8_inspector_client_vtable_console_time_end,
            console_time_stamp: v8_inspector_client_vtable_console_time_stamp,
            console_time_stamp_with_args: v8_inspector_client_vtable_console_time_stamp_with_args,
            console_clear: v8_inspector_client_vtable_console_clear,
            current_time_ms: v8_inspector_client_vtable_current_time_ms,
            start_repeating_timer: v8_inspector_client_vtable_start_repeating_timer,
            cancel_timer: v8_inspector_client_vtable_cancel_timer,
            can_execute_scripts: v8_inspector_client_vtable_can_execute_scripts,
            max_async_call_stack_depth_changed: v8_inspector_client_vtable_max_async_call_stack_depth_changed,
            resource_name_to_url: v8_inspector_client_vtable_resource_name_to_url,
            generate_unique_id: v8_inspector_client_vtable_generate_unique_id,
            dispatch_error: v8_inspector_client_vtable_dispatch_error,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorChannelVtable {
    pub destroy: unsafe extern "C" fn(*mut V8InspectorChannel),
    pub delete: unsafe extern "C" fn(*mut V8InspectorChannel),
    pub send_response: unsafe extern "C" fn(*mut V8InspectorChannel, i32, usize),
    pub send_notification: unsafe extern "C" fn(*mut V8InspectorChannel, usize),
    pub flush_protocol_notifications: unsafe extern "C" fn(*mut V8InspectorChannel),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedChannelVtable {
    pub destroy: unsafe extern "C" fn(*mut ManagedChannel),
    pub delete: unsafe extern "C" fn(*mut ManagedChannel),
    pub send_response: unsafe extern "C" fn(*mut ManagedChannel, i32, usize),
    pub send_notification: unsafe extern "C" fn(*mut ManagedChannel, usize),
    pub flush_protocol_notifications: unsafe extern "C" fn(*mut ManagedChannel),
    pub trace: unsafe extern "C" fn(*const ManagedChannel, *mut Visitor),
}

unsafe extern "C" fn v8_inspector_channel_vtable_destroy(p0: *mut V8InspectorChannel) {
    V8InspectorChannel::destroy(p0)
}

unsafe extern "C" fn v8_inspector_channel_vtable_delete(p0: *mut V8InspectorChannel) {
    V8InspectorChannel::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn v8_inspector_channel_vtable_send_response(p0: *mut V8InspectorChannel, p1: i32, p2: usize) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_channel_vtable_send_notification(p0: *mut V8InspectorChannel, p1: usize) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_channel_vtable_flush_protocol_notifications(p0: *mut V8InspectorChannel) {
    rt::pure_virtual()
}

pub static V8_INSPECTOR_CHANNEL_VTABLE: rt::Const<(rt::VTable<V8InspectorChannelVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorChannelVtable {
            destroy: v8_inspector_channel_vtable_destroy,
            delete: v8_inspector_channel_vtable_delete,
            send_response: v8_inspector_channel_vtable_send_response,
            send_notification: v8_inspector_channel_vtable_send_notification,
            flush_protocol_notifications: v8_inspector_channel_vtable_flush_protocol_notifications,
        },
    },));

unsafe extern "C" fn managed_channel_vtable_destroy(p0: *mut ManagedChannel) { ManagedChannel::destroy(p0) }

unsafe extern "C" fn managed_channel_vtable_delete(p0: *mut ManagedChannel) {
    ManagedChannel::destroy(p0);
    GarbageCollected::<ManagedChannel>::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn managed_channel_vtable_send_response(p0: *mut ManagedChannel, p1: i32, p2: usize) {
    rt::pure_virtual()
}

unsafe extern "C" fn managed_channel_vtable_send_notification(p0: *mut ManagedChannel, p1: usize) { rt::pure_virtual() }

unsafe extern "C" fn managed_channel_vtable_flush_protocol_notifications(p0: *mut ManagedChannel) { rt::pure_virtual() }

unsafe extern "C" fn managed_channel_vtable_trace(p0: *const ManagedChannel, p1: *mut Visitor) {
    ManagedChannel::trace(p0, p1)
}

pub static MANAGED_CHANNEL_VTABLE: rt::Const<(rt::VTable<ManagedChannelVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedChannelVtable {
        destroy: managed_channel_vtable_destroy,
        delete: managed_channel_vtable_delete,
        send_response: managed_channel_vtable_send_response,
        send_notification: managed_channel_vtable_send_notification,
        flush_protocol_notifications: managed_channel_vtable_flush_protocol_notifications,
        trace: managed_channel_vtable_trace,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorVtable {
    pub destroy: unsafe extern "C" fn(*mut V8Inspector),
    pub delete: unsafe extern "C" fn(*mut V8Inspector),
    pub context_created: unsafe extern "C" fn(*mut V8Inspector, *const V8ContextInfo),
    pub context_destroyed: unsafe extern "C" fn(*mut V8Inspector, usize),
    pub reset_context_group: unsafe extern "C" fn(*mut V8Inspector, i32),
    pub context_by_id: unsafe extern "C" fn(*mut V8Inspector, i32) -> usize,
    pub unique_debugger_id: unsafe extern "C" fn(*mut V8Inspector, i32) -> V8DebuggerId,
    pub isolate_id: unsafe extern "C" fn(*mut V8Inspector) -> usize,
    pub idle_started: unsafe extern "C" fn(*mut V8Inspector),
    pub idle_finished: unsafe extern "C" fn(*mut V8Inspector),
    pub async_task_scheduled: unsafe extern "C" fn(*mut V8Inspector, StringView, *mut rt::c_void, bool),
    pub async_task_canceled: unsafe extern "C" fn(*mut V8Inspector, *mut rt::c_void),
    pub async_task_started: unsafe extern "C" fn(*mut V8Inspector, *mut rt::c_void),
    pub async_task_finished: unsafe extern "C" fn(*mut V8Inspector, *mut rt::c_void),
    pub all_async_tasks_canceled: unsafe extern "C" fn(*mut V8Inspector),
    pub store_current_stack_trace: unsafe extern "C" fn(*mut V8Inspector, StringView) -> V8StackTraceId,
    pub external_async_task_started: unsafe extern "C" fn(*mut V8Inspector, *const V8StackTraceId),
    pub external_async_task_finished: unsafe extern "C" fn(*mut V8Inspector, *const V8StackTraceId),
    pub exception_thrown: unsafe extern "C" fn(
        *mut V8Inspector,
        usize,
        StringView,
        usize,
        StringView,
        StringView,
        u32,
        u32,
        usize,
        i32,
    ) -> u32,
    pub exception_revoked: unsafe extern "C" fn(*mut V8Inspector, usize, u32, StringView),
    pub associate_exception_data: unsafe extern "C" fn(*mut V8Inspector, usize, usize, usize, usize) -> bool,
    pub connect: unsafe extern "C" fn(*mut V8Inspector, i32, *mut V8InspectorChannel, StringView, u32, u32) -> usize,
    pub connect_shared: unsafe extern "C" fn(
        *mut V8Inspector,
        i32,
        *mut V8InspectorChannel,
        StringView,
        u32,
        u32,
    ) -> shared_ptr<V8InspectorSession>,
    pub connect_shared_2: unsafe extern "C" fn(
        *mut V8Inspector,
        i32,
        *mut ManagedChannel,
        StringView,
        u32,
        u32,
        *mut V8EmbedderState,
    ) -> shared_ptr<V8InspectorSession>,
    pub create_stack_trace: unsafe extern "C" fn(*mut V8Inspector, usize) -> usize,
    pub capture_stack_trace: unsafe extern "C" fn(*mut V8Inspector, bool) -> usize,
}

unsafe extern "C" fn v8_inspector_vtable_destroy(p0: *mut V8Inspector) { V8Inspector::destroy(p0) }

unsafe extern "C" fn v8_inspector_vtable_delete(p0: *mut V8Inspector) {
    V8Inspector::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn v8_inspector_vtable_context_created(p0: *mut V8Inspector, p1: *const V8ContextInfo) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_context_destroyed(p0: *mut V8Inspector, p1: usize) { rt::pure_virtual() }

unsafe extern "C" fn v8_inspector_vtable_reset_context_group(p0: *mut V8Inspector, p1: i32) { rt::pure_virtual() }

unsafe extern "C" fn v8_inspector_vtable_context_by_id(p0: *mut V8Inspector, p1: i32) -> usize { rt::pure_virtual() }

unsafe extern "C" fn v8_inspector_vtable_unique_debugger_id(p0: *mut V8Inspector, p1: i32) -> V8DebuggerId {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_isolate_id(p0: *mut V8Inspector) -> usize { rt::pure_virtual() }

unsafe extern "C" fn v8_inspector_vtable_idle_started(p0: *mut V8Inspector) { rt::pure_virtual() }

unsafe extern "C" fn v8_inspector_vtable_idle_finished(p0: *mut V8Inspector) { rt::pure_virtual() }

unsafe extern "C" fn v8_inspector_vtable_async_task_scheduled(
    p0: *mut V8Inspector,
    p1: StringView,
    p2: *mut rt::c_void,
    p3: bool,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_async_task_canceled(p0: *mut V8Inspector, p1: *mut rt::c_void) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_async_task_started(p0: *mut V8Inspector, p1: *mut rt::c_void) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_async_task_finished(p0: *mut V8Inspector, p1: *mut rt::c_void) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_all_async_tasks_canceled(p0: *mut V8Inspector) { rt::pure_virtual() }

unsafe extern "C" fn v8_inspector_vtable_store_current_stack_trace(
    p0: *mut V8Inspector,
    p1: StringView,
) -> V8StackTraceId {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_external_async_task_started(p0: *mut V8Inspector, p1: *const V8StackTraceId) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_external_async_task_finished(p0: *mut V8Inspector, p1: *const V8StackTraceId) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_exception_thrown(
    p0: *mut V8Inspector,
    p1: usize,
    p2: StringView,
    p3: usize,
    p4: StringView,
    p5: StringView,
    p6: u32,
    p7: u32,
    p8: usize,
    p9: i32,
) -> u32 {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_exception_revoked(p0: *mut V8Inspector, p1: usize, p2: u32, p3: StringView) {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_associate_exception_data(
    p0: *mut V8Inspector,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: usize,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_connect(
    p0: *mut V8Inspector,
    p1: i32,
    p2: *mut V8InspectorChannel,
    p3: StringView,
    p4: u32,
    p5: u32,
) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_connect_shared(
    p0: *mut V8Inspector,
    p1: i32,
    p2: *mut V8InspectorChannel,
    p3: StringView,
    p4: u32,
    p5: u32,
) -> shared_ptr<V8InspectorSession> {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_connect_shared_2(
    p0: *mut V8Inspector,
    p1: i32,
    p2: *mut ManagedChannel,
    p3: StringView,
    p4: u32,
    p5: u32,
    p6: *mut V8EmbedderState,
) -> shared_ptr<V8InspectorSession> {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_create_stack_trace(p0: *mut V8Inspector, p1: usize) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn v8_inspector_vtable_capture_stack_trace(p0: *mut V8Inspector, p1: bool) -> usize {
    rt::pure_virtual()
}

pub static V8_INSPECTOR_VTABLE: rt::Const<(rt::VTable<V8InspectorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8InspectorVtable {
        destroy: v8_inspector_vtable_destroy,
        delete: v8_inspector_vtable_delete,
        context_created: v8_inspector_vtable_context_created,
        context_destroyed: v8_inspector_vtable_context_destroyed,
        reset_context_group: v8_inspector_vtable_reset_context_group,
        context_by_id: v8_inspector_vtable_context_by_id,
        unique_debugger_id: v8_inspector_vtable_unique_debugger_id,
        isolate_id: v8_inspector_vtable_isolate_id,
        idle_started: v8_inspector_vtable_idle_started,
        idle_finished: v8_inspector_vtable_idle_finished,
        async_task_scheduled: v8_inspector_vtable_async_task_scheduled,
        async_task_canceled: v8_inspector_vtable_async_task_canceled,
        async_task_started: v8_inspector_vtable_async_task_started,
        async_task_finished: v8_inspector_vtable_async_task_finished,
        all_async_tasks_canceled: v8_inspector_vtable_all_async_tasks_canceled,
        store_current_stack_trace: v8_inspector_vtable_store_current_stack_trace,
        external_async_task_started: v8_inspector_vtable_external_async_task_started,
        external_async_task_finished: v8_inspector_vtable_external_async_task_finished,
        exception_thrown: v8_inspector_vtable_exception_thrown,
        exception_revoked: v8_inspector_vtable_exception_revoked,
        associate_exception_data: v8_inspector_vtable_associate_exception_data,
        connect: v8_inspector_vtable_connect,
        connect_shared: v8_inspector_vtable_connect_shared,
        connect_shared_2: v8_inspector_vtable_connect_shared_2,
        create_stack_trace: v8_inspector_vtable_create_stack_trace,
        capture_stack_trace: v8_inspector_vtable_capture_stack_trace,
    },
},));
