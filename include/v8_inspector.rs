// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-inspector.h

use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::{Isolate, MessageErrorLevel};
use crate::include::v8_local_handle::{Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_message::Message;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String;
use crate::include::v8_value::Value;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorDomain, VectorSearchMatch, vector};
#[cfg(not(feature = "libv8.so"))]
use crate::gen_::include::inspector::Runtime::{RemoteObject, StackTrace};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{Delete, NewWithNativeModule};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringView {
    pub m_is8_bit: bool,
    pub m_length: usize,
    pub m_characters8: *const u8,
}

impl StringView {
    #[inline(always)]
    pub unsafe fn m_characters16(&self) -> *mut *const u16 { &raw const self.m_characters8 as *mut *const u16 }
}

impl StringView {
    #[inline]
    pub unsafe fn new() -> Self { Self { m_is8_bit: true, m_length: 0, m_characters8: std::ptr::null::<u8>() } }

    #[inline]
    pub unsafe fn with_characters(characters: *const u8, length: usize) -> Self {
        Self { m_is8_bit: true, m_length: length, m_characters8: characters }
    }

    #[inline]
    pub unsafe fn with_characters_u16(characters: *const u16, length: usize) -> Self {
        let mut this = Self { m_is8_bit: false, m_length: length, m_characters8: std::ptr::null::<u8>() };
        *this.m_characters16() = characters;
        this
    }

    #[inline]
    pub unsafe fn is8_bit(this: *const Self) -> bool { (*this).m_is8_bit }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).m_length }

    /// TODO(dgozman): add DCHECK(m_is8Bit) to accessors once platform can be used
    /// here.
    #[inline]
    pub unsafe fn characters8(this: *const Self) -> *const u8 { (*this).m_characters8 }

    #[inline]
    pub unsafe fn characters16(this: *const Self) -> *const u16 { *(*this).m_characters16() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer {
    pub vptr: *const rt::Table,
}

impl StringBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(STRING_BUFFER_VTABLE) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StringBufferVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn string(this: *const Self) -> StringView {
        ((**(this as *const *const StringBufferVtable)).string)(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBufferVtable {
    pub destroy: unsafe fn(*mut StringBuffer),
    pub delete: unsafe fn(*mut StringBuffer),
    pub string: unsafe fn(*const StringBuffer) -> StringView,
}

#[cfg(not(feature = "libv8.so"))]
pub static STRING_BUFFER_VTABLE: rt::Const<(rt::VTable<StringBufferVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringBufferVtable {
        destroy: StringBuffer::destroy,
        delete: |p0| unsafe {
            StringBuffer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        string: |p0| rt::pure_virtual(),
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(StringBuffer as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ContextInfo {
    pub context: Local<Context>,
    /// Each v8::Context is a part of a group. The group id must be non-zero.
    pub context_group_id: i32,
    pub human_readable_name: StringView,
    pub origin: StringView,
    pub aux_data: StringView,
    pub has_memory_on_console: bool,
}

impl V8ContextInfo {
    #[inline]
    pub unsafe fn new(context: Local<Context>, context_group_id: i32, human_readable_name: StringView) -> Self {
        Self {
            context,
            context_group_id,
            human_readable_name,
            origin: StringView::new(),
            aux_data: StringView::new(),
            has_memory_on_console: false,
        }
    }
}

/// This debugger id tries to be unique by generating two random
/// numbers, which should most likely avoid collisions.
/// Debugger id has a 1:1 mapping to context group. It is used to
/// attribute stack traces to a particular debugging, when doing any
/// cross-debugger operations (e.g. async step in).
/// See also Runtime.UniqueDebuggerId in the protocol.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DebuggerId {
    pub m_first: isize,
    pub m_second: isize,
}

impl V8DebuggerId {
    #[inline]
    pub unsafe fn new() -> Self { Self { m_first: 0, m_second: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackFrame {
    pub source_url: StringView,
    pub function_name: StringView,
    pub line_number: i32,
    pub column_number: i32,
    pub script_id: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTrace {
    pub vptr: *const rt::Table,
}

impl V8StackTrace {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(V8_STACK_TRACE_VTABLE) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const V8StackTraceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTraceVtable {
    pub first_non_empty_source_url: unsafe fn(*const V8StackTrace) -> StringView,
    pub is_empty: unsafe fn(*const V8StackTrace) -> bool,
    pub top_source_url: unsafe fn(*const V8StackTrace) -> StringView,
    pub top_line_number: unsafe fn(*const V8StackTrace) -> i32,
    pub top_column_number: unsafe fn(*const V8StackTrace) -> i32,
    pub top_script_id: unsafe fn(*const V8StackTrace) -> i32,
    pub top_function_name: unsafe fn(*const V8StackTrace) -> StringView,
    pub is_top_script_opaque: unsafe fn(*const V8StackTrace) -> bool,
    pub destroy: unsafe fn(*mut V8StackTrace),
    pub delete: unsafe fn(*mut V8StackTrace),
    pub build_inspector_object:
        unsafe fn(*const V8StackTrace, i32) -> unique_ptr<StackTrace, default_delete<StackTrace>>,
    pub to_string: unsafe fn(*const V8StackTrace) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub clone: unsafe fn(*mut V8StackTrace) -> unique_ptr<V8StackTrace, default_delete<V8StackTrace>>,
    pub frames: unsafe fn(*mut vector<V8StackFrame, allocator<V8StackFrame>>, *const V8StackTrace),
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_STACK_TRACE_VTABLE: rt::Const<(rt::VTable<V8StackTraceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8StackTraceVtable {
        first_non_empty_source_url: |p0| rt::pure_virtual(),
        is_empty: |p0| rt::pure_virtual(),
        top_source_url: |p0| rt::pure_virtual(),
        top_line_number: |p0| rt::pure_virtual(),
        top_column_number: |p0| rt::pure_virtual(),
        top_script_id: |p0| rt::pure_virtual(),
        top_function_name: |p0| rt::pure_virtual(),
        is_top_script_opaque: |p0| rt::pure_virtual(),
        destroy: V8StackTrace::destroy,
        delete: |p0| unsafe {
            V8StackTrace::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        build_inspector_object: |p0, p1| rt::pure_virtual(),
        to_string: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        frames: |p0, p1| rt::pure_virtual(),
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(V8StackTrace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSession {
    pub vptr: *const rt::Table,
}

impl V8InspectorSession {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(V8_INSPECTOR_SESSION_VTABLE) } }
}

/// Cross-context inspectable values (DOM nodes in different worlds, etc.).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionInspectable {
    pub vptr: *const rt::Table,
}

impl V8InspectorSessionInspectable {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn get(this: *mut Self, p1: Local<Context>) -> Local<Value> {
        ((**(this as *const *const V8InspectorSessionInspectableVtable)).get)(this, rt::same_bytes(p1))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const V8InspectorSessionInspectableVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionInspectableVtable {
    pub get: unsafe fn(*mut V8InspectorSessionInspectable, usize) -> Local<Value>,
    pub destroy: unsafe fn(*mut V8InspectorSessionInspectable),
    pub delete: unsafe fn(*mut V8InspectorSessionInspectable),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateResult {
    pub type_: EvaluateResultResultType,
    pub value: Local<Value>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EvaluateResultResultType {
    NotRun,
    Success,
    Exception,
}

impl V8InspectorSession {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const V8InspectorSessionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl V8InspectorSessionInspectable {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(V8_INSPECTOR_SESSION_INSPECTABLE_VTABLE) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_INSPECTOR_SESSION_INSPECTABLE_VTABLE: rt::Const<(rt::VTable<V8InspectorSessionInspectableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorSessionInspectableVtable {
            get: |p0, p1| rt::pure_virtual(),
            destroy: V8InspectorSessionInspectable::destroy,
            delete: |p0| unsafe {
                V8InspectorSessionInspectable::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionVtable {
    pub destroy: unsafe fn(*mut V8InspectorSession),
    pub delete: unsafe fn(*mut V8InspectorSession),
    pub add_inspected_object: unsafe fn(*mut V8InspectorSession, usize),
    pub dispatch_protocol_message: unsafe fn(*mut V8InspectorSession, StringView, StringView),
    pub state: unsafe fn(*mut vector<u8, allocator<u8>>, *mut V8InspectorSession),
    pub supported_domains: unsafe fn(*mut VectorDomain, *mut V8InspectorSession),
    pub schedule_pause_on_next_statement: unsafe fn(*mut V8InspectorSession, StringView, StringView),
    pub cancel_pause_on_next_statement: unsafe fn(*mut V8InspectorSession),
    pub break_program: unsafe fn(*mut V8InspectorSession, StringView, StringView),
    pub set_skip_all_pauses: unsafe fn(*mut V8InspectorSession, bool),
    pub set_skip_all_pauses_for_internal_use: unsafe fn(*mut V8InspectorSession, bool),
    pub resume: unsafe fn(*mut V8InspectorSession, bool),
    pub step_over: unsafe fn(*mut V8InspectorSession),
    pub search_in_text_by_lines:
        unsafe fn(*mut VectorSearchMatch, *mut V8InspectorSession, StringView, StringView, bool, bool),
    pub wrap_object: unsafe fn(
        *mut V8InspectorSession,
        usize,
        usize,
        StringView,
        bool,
    ) -> unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub unwrap_object: unsafe fn(
        *mut V8InspectorSession,
        *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
        StringView,
        *mut Local<Value>,
        *mut Local<Context>,
        *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) -> bool,
    pub release_object_group: unsafe fn(*mut V8InspectorSession, StringView),
    pub trigger_precise_coverage_delta_update: unsafe fn(*mut V8InspectorSession, StringView),
    pub evaluate: unsafe fn(*mut V8InspectorSession, usize, StringView, bool) -> EvaluateResult,
    pub stop: unsafe fn(*mut V8InspectorSession),
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_INSPECTOR_SESSION_VTABLE: rt::Const<(rt::VTable<V8InspectorSessionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorSessionVtable {
            destroy: V8InspectorSession::destroy,
            delete: |p0| unsafe {
                V8InspectorSession::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            add_inspected_object: |p0, p1| rt::pure_virtual(),
            dispatch_protocol_message: |p0, p1, p2| rt::pure_virtual(),
            state: |p0, p1| rt::pure_virtual(),
            supported_domains: |p0, p1| rt::pure_virtual(),
            schedule_pause_on_next_statement: |p0, p1, p2| rt::pure_virtual(),
            cancel_pause_on_next_statement: |p0| rt::pure_virtual(),
            break_program: |p0, p1, p2| rt::pure_virtual(),
            set_skip_all_pauses: |p0, p1| rt::pure_virtual(),
            set_skip_all_pauses_for_internal_use: |p0, p1| rt::pure_virtual(),
            resume: |p0, p1| rt::pure_virtual(),
            step_over: |p0| rt::pure_virtual(),
            search_in_text_by_lines: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            wrap_object: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            unwrap_object: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            release_object_group: |p0, p1| rt::pure_virtual(),
            trigger_precise_coverage_delta_update: |p0, p1| rt::pure_virtual(),
            evaluate: |p0, p1, p2, p3| rt::pure_virtual(),
            stop: |p0| rt::pure_virtual(),
        },
    },));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(V8InspectorSession as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(V8InspectorSessionInspectable as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValue {
    pub type_: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub value: MaybeLocal<Value>,
}

#[cfg(not(feature = "libv8.so"))]
impl DeepSerializedValue {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::destroy::<(), (), ()>(&raw mut (*this).type_);
    }
}

rt::forward!(DeepSerializedValue as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl DeepSerializedValue {
    #[inline]
    pub unsafe fn new(
        mut type_: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
        value: MaybeLocal<Value>,
    ) -> Self {
        let _type = rt::guard(&raw mut type_);
        Self { type_: unique_ptr::<StringBuffer, default_delete<StringBuffer>>::new_move(&raw mut type_), value }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializationResult {
    /// Use std::variant when available.
    pub serialized_value: unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>,
    pub error_message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub is_success: bool,
}

#[cfg(not(feature = "libv8.so"))]
impl DeepSerializationResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::destroy::<(), (), ()>(&raw mut (*this).error_message);
        unique_ptr::<DeepSerializedValue, default_delete<DeepSerializedValue>>::destroy_2::<()>(
            &raw mut (*this).serialized_value,
        );
    }
}

rt::forward!(DeepSerializationResult as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[cfg(not(feature = "libv8.so"))]
impl DeepSerializationResult {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(
        mut serialized_value: unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>,
    ) -> Self {
        let _serialized_value = rt::guard(&raw mut serialized_value);
        Self {
            serialized_value: unique_ptr::<DeepSerializedValue, default_delete<DeepSerializedValue>>::new_move(
                &raw mut serialized_value,
            ),
            error_message: unique_ptr::<StringBuffer, default_delete<StringBuffer>>::new(),
            is_success: true,
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DeepSerializationResult as NewWithNativeModule<unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>>: new(serialized_value: unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorClient {
    pub vptr: *const rt::Table,
}

impl V8InspectorClient {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(V8_INSPECTOR_CLIENT_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_run_message_loop_on_pause(this: *mut Self, context_group_id: i32) {
        ((**(this as *const *const V8InspectorClientVtable)).run_message_loop_on_pause)(this, context_group_id)
    }

    #[inline]
    pub unsafe fn run_message_loop_on_pause(this: *mut Self, context_group_id: i32) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_run_message_loop_on_instrumentation_pause(this: *mut Self, context_group_id: i32) {
        ((**(this as *const *const V8InspectorClientVtable)).run_message_loop_on_instrumentation_pause)(
            this,
            context_group_id,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run_message_loop_on_instrumentation_pause(this: *mut Self, context_group_id: i32) {
        Self::dyn_run_message_loop_on_pause(this, context_group_id);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_quit_message_loop_on_pause(this: *mut Self) {
        ((**(this as *const *const V8InspectorClientVtable)).quit_message_loop_on_pause)(this)
    }

    #[inline]
    pub unsafe fn quit_message_loop_on_pause(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_run_if_waiting_for_debugger(this: *mut Self, context_group_id: i32) {
        ((**(this as *const *const V8InspectorClientVtable)).run_if_waiting_for_debugger)(this, context_group_id)
    }

    #[inline]
    pub unsafe fn run_if_waiting_for_debugger(this: *mut Self, context_group_id: i32) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_mute_metrics(this: *mut Self, context_group_id: i32) {
        ((**(this as *const *const V8InspectorClientVtable)).mute_metrics)(this, context_group_id)
    }

    #[inline]
    pub unsafe fn mute_metrics(this: *mut Self, context_group_id: i32) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_unmute_metrics(this: *mut Self, context_group_id: i32) {
        ((**(this as *const *const V8InspectorClientVtable)).unmute_metrics)(this, context_group_id)
    }

    #[inline]
    pub unsafe fn unmute_metrics(this: *mut Self, context_group_id: i32) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_begin_user_gesture(this: *mut Self) {
        ((**(this as *const *const V8InspectorClientVtable)).begin_user_gesture)(this)
    }

    #[inline]
    pub unsafe fn begin_user_gesture(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_end_user_gesture(this: *mut Self) {
        ((**(this as *const *const V8InspectorClientVtable)).end_user_gesture)(this)
    }

    #[inline]
    pub unsafe fn end_user_gesture(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_deep_serialize(
        this: *mut Self,
        v8_value: Local<Value>,
        max_depth: i32,
        additional_parameters: Local<Object>,
    ) -> unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>> {
        ((**(this as *const *const V8InspectorClientVtable)).deep_serialize)(
            this,
            rt::same_bytes(v8_value),
            max_depth,
            rt::same_bytes(additional_parameters),
        )
    }

    #[inline]
    pub unsafe fn deep_serialize(
        this: *mut Self,
        v8_value: Local<Value>,
        max_depth: i32,
        additional_parameters: Local<Object>,
    ) -> unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>> {
        unique_ptr::<DeepSerializationResult, default_delete<DeepSerializationResult>>::from_mutrtcvoid(
            std::ptr::null_mut::<rt::c_void>(),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_value_subtype(
        this: *mut Self,
        p1: Local<Value>,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        ((**(this as *const *const V8InspectorClientVtable)).value_subtype)(this, rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn value_subtype(
        this: *mut Self,
        p1: Local<Value>,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_description_for_value_subtype(
        this: *mut Self,
        p1: Local<Context>,
        p2: Local<Value>,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        ((**(this as *const *const V8InspectorClientVtable)).description_for_value_subtype)(
            this,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
        )
    }

    #[inline]
    pub unsafe fn description_for_value_subtype(
        this: *mut Self,
        p1: Local<Context>,
        p2: Local<Value>,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_is_inspectable_heap_object(this: *mut Self, p1: Local<Object>) -> bool {
        ((**(this as *const *const V8InspectorClientVtable)).is_inspectable_heap_object)(this, rt::same_bytes(p1))
    }

    #[inline]
    pub unsafe fn is_inspectable_heap_object(this: *mut Self, p1: Local<Object>) -> bool { true }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_ensure_default_context_in_group(this: *mut Self, context_group_id: i32) -> Local<Context> {
        ((**(this as *const *const V8InspectorClientVtable)).ensure_default_context_in_group)(this, context_group_id)
    }

    #[inline]
    pub unsafe fn ensure_default_context_in_group(this: *mut Self, context_group_id: i32) -> Local<Context> {
        Local::<Context>::new()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_begin_ensure_all_contexts_in_group(this: *mut Self, context_group_id: i32) {
        ((**(this as *const *const V8InspectorClientVtable)).begin_ensure_all_contexts_in_group)(this, context_group_id)
    }

    #[inline]
    pub unsafe fn begin_ensure_all_contexts_in_group(this: *mut Self, context_group_id: i32) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_end_ensure_all_contexts_in_group(this: *mut Self, context_group_id: i32) {
        ((**(this as *const *const V8InspectorClientVtable)).end_ensure_all_contexts_in_group)(this, context_group_id)
    }

    #[inline]
    pub unsafe fn end_ensure_all_contexts_in_group(this: *mut Self, context_group_id: i32) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_install_additional_command_line_api(this: *mut Self, p1: Local<Context>, p2: Local<Object>) {
        ((**(this as *const *const V8InspectorClientVtable)).install_additional_command_line_api)(
            this,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
        )
    }

    #[inline]
    pub unsafe fn install_additional_command_line_api(this: *mut Self, p1: Local<Context>, p2: Local<Object>) {}

    /// Deprecated. Use version with contextId.
    #[inline]
    pub unsafe fn console_api_message(
        this: *mut Self,
        context_group_id: i32,
        level_: MessageErrorLevel,
        message: *const StringView,
        url: *const StringView,
        line_number: u32,
        column_number: u32,
        p7: *mut V8StackTrace,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_console_api_message(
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
        ((**(this as *const *const V8InspectorClientVtable)).console_api_message_2)(
            this,
            context_group_id,
            context_id,
            level_,
            message,
            url,
            line_number,
            column_number,
            stack_trace,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
        Self::console_api_message(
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_memory_info(this: *mut Self, p1: *mut Isolate, p2: Local<Context>) -> MaybeLocal<Value> {
        ((**(this as *const *const V8InspectorClientVtable)).memory_info)(this, p1, rt::same_bytes(p2))
    }

    #[inline]
    pub unsafe fn memory_info(this: *mut Self, p1: *mut Isolate, p2: Local<Context>) -> MaybeLocal<Value> {
        MaybeLocal::<Value>::new()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_console_time(this: *mut Self, isolate: *mut Isolate, label: Local<String>) {
        ((**(this as *const *const V8InspectorClientVtable)).console_time)(this, isolate, rt::same_bytes(label))
    }

    #[inline]
    pub unsafe fn console_time(this: *mut Self, isolate: *mut Isolate, label: Local<String>) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_console_time_end(this: *mut Self, isolate: *mut Isolate, label: Local<String>) {
        ((**(this as *const *const V8InspectorClientVtable)).console_time_end)(this, isolate, rt::same_bytes(label))
    }

    #[inline]
    pub unsafe fn console_time_end(this: *mut Self, isolate: *mut Isolate, label: Local<String>) {}

    #[inline]
    pub unsafe fn console_time_stamp(this: *mut Self, isolate: *mut Isolate, label: Local<String>) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_console_time_stamp_with_args(
        this: *mut Self,
        isolate: *mut Isolate,
        label: Local<String>,
        args: *const LocalVector<Value>,
    ) {
        ((**(this as *const *const V8InspectorClientVtable)).console_time_stamp_with_args)(
            this,
            isolate,
            rt::same_bytes(label),
            args,
        )
    }

    #[inline]
    pub unsafe fn console_time_stamp_with_args(
        this: *mut Self,
        isolate: *mut Isolate,
        label: Local<String>,
        args: *const LocalVector<Value>,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_console_clear(this: *mut Self, context_group_id: i32) {
        ((**(this as *const *const V8InspectorClientVtable)).console_clear)(this, context_group_id)
    }

    #[inline]
    pub unsafe fn console_clear(this: *mut Self, context_group_id: i32) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_current_time_ms(this: *mut Self) -> f64 {
        ((**(this as *const *const V8InspectorClientVtable)).current_time_ms)(this)
    }

    #[inline]
    pub unsafe fn current_time_ms(this: *mut Self) -> f64 { 0.0 }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_start_repeating_timer(
        this: *mut Self,
        p1: f64,
        p2: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        ((**(this as *const *const V8InspectorClientVtable)).start_repeating_timer)(this, p1, p2, data)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn start_repeating_timer(
        this: *mut Self,
        p1: f64,
        p2: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_cancel_timer(this: *mut Self, data: *mut rt::c_void) {
        ((**(this as *const *const V8InspectorClientVtable)).cancel_timer)(this, data)
    }

    #[inline]
    pub unsafe fn cancel_timer(this: *mut Self, data: *mut rt::c_void) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_can_execute_scripts(this: *mut Self, context_group_id: i32) -> bool {
        ((**(this as *const *const V8InspectorClientVtable)).can_execute_scripts)(this, context_group_id)
    }

    /// TODO(dgozman): this was added to support service worker shadow page. We
    /// should not connect at all.
    #[inline]
    pub unsafe fn can_execute_scripts(this: *mut Self, context_group_id: i32) -> bool { true }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_max_async_call_stack_depth_changed(this: *mut Self, depth: i32) {
        ((**(this as *const *const V8InspectorClientVtable)).max_async_call_stack_depth_changed)(this, depth)
    }

    #[inline]
    pub unsafe fn max_async_call_stack_depth_changed(this: *mut Self, depth: i32) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_resource_name_to_url(
        this: *mut Self,
        resource_name: *const StringView,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        ((**(this as *const *const V8InspectorClientVtable)).resource_name_to_url)(this, resource_name)
    }

    #[inline]
    pub unsafe fn resource_name_to_url(
        this: *mut Self,
        resource_name: *const StringView,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_generate_unique_id(this: *mut Self) -> isize {
        ((**(this as *const *const V8InspectorClientVtable)).generate_unique_id)(this)
    }

    /// The caller would defer to generating a random 64 bit integer if
    /// this method returns 0.
    #[inline]
    pub unsafe fn generate_unique_id(this: *mut Self) -> isize { 0 }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_dispatch_error(this: *mut Self, p1: Local<Context>, p2: Local<Message>, p3: Local<Value>) {
        ((**(this as *const *const V8InspectorClientVtable)).dispatch_error)(
            this,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
        )
    }

    #[inline]
    pub unsafe fn dispatch_error(this: *mut Self, p1: Local<Context>, p2: Local<Message>, p3: Local<Value>) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorClientVtable {
    pub destroy: unsafe fn(*mut V8InspectorClient),
    pub delete: unsafe fn(*mut V8InspectorClient),
    pub run_message_loop_on_pause: unsafe fn(*mut V8InspectorClient, i32),
    pub run_message_loop_on_instrumentation_pause: unsafe fn(*mut V8InspectorClient, i32),
    pub quit_message_loop_on_pause: unsafe fn(*mut V8InspectorClient),
    pub run_if_waiting_for_debugger: unsafe fn(*mut V8InspectorClient, i32),
    pub mute_metrics: unsafe fn(*mut V8InspectorClient, i32),
    pub unmute_metrics: unsafe fn(*mut V8InspectorClient, i32),
    pub begin_user_gesture: unsafe fn(*mut V8InspectorClient),
    pub end_user_gesture: unsafe fn(*mut V8InspectorClient),
    pub deep_serialize: unsafe fn(
        *mut V8InspectorClient,
        usize,
        i32,
        usize,
    ) -> unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>>,
    pub value_subtype:
        unsafe fn(*mut V8InspectorClient, usize) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub description_for_value_subtype:
        unsafe fn(*mut V8InspectorClient, usize, usize) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub is_inspectable_heap_object: unsafe fn(*mut V8InspectorClient, usize) -> bool,
    pub ensure_default_context_in_group: unsafe fn(*mut V8InspectorClient, i32) -> Local<Context>,
    pub begin_ensure_all_contexts_in_group: unsafe fn(*mut V8InspectorClient, i32),
    pub end_ensure_all_contexts_in_group: unsafe fn(*mut V8InspectorClient, i32),
    pub install_additional_command_line_api: unsafe fn(*mut V8InspectorClient, usize, usize),
    pub console_api_message: unsafe fn(
        *mut V8InspectorClient,
        i32,
        MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub console_api_message_2: unsafe fn(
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
    pub memory_info: unsafe fn(*mut V8InspectorClient, *mut Isolate, usize) -> MaybeLocal<Value>,
    pub console_time: unsafe fn(*mut V8InspectorClient, *mut Isolate, usize),
    pub console_time_end: unsafe fn(*mut V8InspectorClient, *mut Isolate, usize),
    pub console_time_stamp: unsafe fn(*mut V8InspectorClient, *mut Isolate, usize),
    pub console_time_stamp_with_args: unsafe fn(*mut V8InspectorClient, *mut Isolate, usize, *const LocalVector<Value>),
    pub console_clear: unsafe fn(*mut V8InspectorClient, i32),
    pub current_time_ms: unsafe fn(*mut V8InspectorClient) -> f64,
    pub start_repeating_timer:
        unsafe fn(*mut V8InspectorClient, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancel_timer: unsafe fn(*mut V8InspectorClient, *mut rt::c_void),
    pub can_execute_scripts: unsafe fn(*mut V8InspectorClient, i32) -> bool,
    pub max_async_call_stack_depth_changed: unsafe fn(*mut V8InspectorClient, i32),
    pub resource_name_to_url:
        unsafe fn(*mut V8InspectorClient, *const StringView) -> unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    pub generate_unique_id: unsafe fn(*mut V8InspectorClient) -> isize,
    pub dispatch_error: unsafe fn(*mut V8InspectorClient, usize, usize, usize),
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_INSPECTOR_CLIENT_VTABLE: rt::Const<(rt::VTable<V8InspectorClientVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorClientVtable {
            destroy: V8InspectorClient::destroy,
            delete: |p0| unsafe {
                V8InspectorClient::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run_message_loop_on_pause: V8InspectorClient::run_message_loop_on_pause,
            run_message_loop_on_instrumentation_pause: V8InspectorClient::run_message_loop_on_instrumentation_pause,
            quit_message_loop_on_pause: V8InspectorClient::quit_message_loop_on_pause,
            run_if_waiting_for_debugger: V8InspectorClient::run_if_waiting_for_debugger,
            mute_metrics: V8InspectorClient::mute_metrics,
            unmute_metrics: V8InspectorClient::unmute_metrics,
            begin_user_gesture: V8InspectorClient::begin_user_gesture,
            end_user_gesture: V8InspectorClient::end_user_gesture,
            deep_serialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deep_serialize(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            value_subtype: |p0, p1| unsafe { V8InspectorClient::value_subtype(p0, rt::same_bytes(p1)) },
            description_for_value_subtype: |p0, p1, p2| unsafe {
                V8InspectorClient::description_for_value_subtype(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            is_inspectable_heap_object: |p0, p1| unsafe {
                V8InspectorClient::is_inspectable_heap_object(p0, rt::same_bytes(p1))
            },
            ensure_default_context_in_group: V8InspectorClient::ensure_default_context_in_group,
            begin_ensure_all_contexts_in_group: V8InspectorClient::begin_ensure_all_contexts_in_group,
            end_ensure_all_contexts_in_group: V8InspectorClient::end_ensure_all_contexts_in_group,
            install_additional_command_line_api: |p0, p1, p2| unsafe {
                V8InspectorClient::install_additional_command_line_api(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            console_api_message: V8InspectorClient::console_api_message,
            console_api_message_2: V8InspectorClient::console_api_message_i32,
            memory_info: |p0, p1, p2| unsafe { V8InspectorClient::memory_info(p0, p1, rt::same_bytes(p2)) },
            console_time: |p0, p1, p2| unsafe { V8InspectorClient::console_time(p0, p1, rt::same_bytes(p2)) },
            console_time_end: |p0, p1, p2| unsafe { V8InspectorClient::console_time_end(p0, p1, rt::same_bytes(p2)) },
            console_time_stamp: |p0, p1, p2| unsafe {
                V8InspectorClient::console_time_stamp(p0, p1, rt::same_bytes(p2))
            },
            console_time_stamp_with_args: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::console_time_stamp_with_args(p0, p1, rt::same_bytes(p2), p3)
            },
            console_clear: V8InspectorClient::console_clear,
            current_time_ms: V8InspectorClient::current_time_ms,
            start_repeating_timer: V8InspectorClient::start_repeating_timer,
            cancel_timer: V8InspectorClient::cancel_timer,
            can_execute_scripts: V8InspectorClient::can_execute_scripts,
            max_async_call_stack_depth_changed: V8InspectorClient::max_async_call_stack_depth_changed,
            resource_name_to_url: V8InspectorClient::resource_name_to_url,
            generate_unique_id: V8InspectorClient::generate_unique_id,
            dispatch_error: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatch_error(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },));

/// These stack trace ids are intended to be passed between debuggers and be
/// resolved later. This allows to track cross-debugger calls and step between
/// them if a single client connects to multiple debuggers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTraceId {
    pub id: usize,
    pub debugger_id: pair<isize, isize>,
    pub should_pause: bool,
}

impl V8StackTraceId {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).id = (*other).id;
        pair::<isize, isize>::assign(&raw mut (*this).debugger_id, &raw const (*other).debugger_id);
        (*this).should_pause = (*other).should_pause;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8URLBreakpoint {
    pub breakpoint_id: StringView,
    pub line_number: i32,
    pub column_number: optional<i32>,
    pub selector_type: SelectorType,
    pub selector: StringView,
    pub condition: StringView,
}

impl V8URLBreakpoint {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            breakpoint_id: StringView::new(),
            line_number: 0,
            column_number: optional::<i32>::new_2(),
            selector_type: SelectorType::Url,
            selector: StringView::new(),
            condition: StringView::new(),
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SelectorType {
    Url,
    UrlRegex,
    ScriptHash,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8EmbedderState {
    pub url_breakpoints: vector<V8URLBreakpoint, allocator<V8URLBreakpoint>>,
}

impl V8EmbedderState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { url_breakpoints: vector::<V8URLBreakpoint, allocator<V8URLBreakpoint>>::new() }
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            url_breakpoints: vector::<V8URLBreakpoint, allocator<V8URLBreakpoint>>::new_copy(
                &raw const (*other).url_breakpoints,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            url_breakpoints: vector::<V8URLBreakpoint, allocator<V8URLBreakpoint>>::new_move(
                &raw mut (*other).url_breakpoints,
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<V8URLBreakpoint, allocator<V8URLBreakpoint>>::destroy(&raw mut (*this).url_breakpoints);
    }
}

impl rt::Destroy for V8EmbedderState {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8EmbedderState) { V8EmbedderState::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Inspector {
    pub vptr: *const rt::Table,
}

impl V8Inspector {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(V8_INSPECTOR_VTABLE) } }
}

/// Connection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorChannel {
    pub vptr: *const rt::Table,
}

impl V8InspectorChannel {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const V8InspectorChannelVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn send_response(
        this: *mut Self,
        call_id: i32,
        message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        ((**(this as *const *const V8InspectorChannelVtable)).send_response)(this, call_id, rt::same_bytes(message))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn send_notification(this: *mut Self, message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        ((**(this as *const *const V8InspectorChannelVtable)).send_notification)(this, rt::same_bytes(message))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {
        ((**(this as *const *const V8InspectorChannelVtable)).flush_protocol_notifications)(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorChannelVtable {
    pub destroy: unsafe fn(*mut V8InspectorChannel),
    pub delete: unsafe fn(*mut V8InspectorChannel),
    pub send_response: unsafe fn(*mut V8InspectorChannel, i32, usize),
    pub send_notification: unsafe fn(*mut V8InspectorChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut V8InspectorChannel),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedChannel {
    pub vptr: *const rt::Table,
}

impl ManagedChannel {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn send_response(
        this: *mut Self,
        call_id: i32,
        message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        ((**(this as *const *const ManagedChannelVtable)).send_response)(this, call_id, rt::same_bytes(message))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn send_notification(this: *mut Self, message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        ((**(this as *const *const ManagedChannelVtable)).send_notification)(this, rt::same_bytes(message))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {
        ((**(this as *const *const ManagedChannelVtable)).flush_protocol_notifications)(this)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_trace(this: *const Self, visitor: *mut Visitor) {
        ((**(this as *const *const ManagedChannelVtable)).trace)(this, visitor)
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedChannelVtable {
    pub destroy: unsafe fn(*mut ManagedChannel),
    pub delete: unsafe fn(*mut ManagedChannel),
    pub send_response: unsafe fn(*mut ManagedChannel, i32, usize),
    pub send_notification: unsafe fn(*mut ManagedChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut ManagedChannel),
    pub trace: unsafe fn(*const ManagedChannel, *mut Visitor),
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClientTrustLevel {
    Untrusted,
    FullyTrusted,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SessionPauseState {
    WaitingForDebugger,
    NotWaitingForDebugger,
}

impl V8Inspector {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const V8InspectorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl V8InspectorChannel {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(V8_INSPECTOR_CHANNEL_VTABLE) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_INSPECTOR_CHANNEL_VTABLE: rt::Const<(rt::VTable<V8InspectorChannelVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorChannelVtable {
            destroy: V8InspectorChannel::destroy,
            delete: |p0| unsafe {
                V8InspectorChannel::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            send_response: |p0, p1, p2| rt::pure_virtual(),
            send_notification: |p0, p1| rt::pure_virtual(),
            flush_protocol_notifications: |p0| rt::pure_virtual(),
        },
    },));

impl ManagedChannel {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(MANAGED_CHANNEL_VTABLE) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static MANAGED_CHANNEL_VTABLE: rt::Const<(rt::VTable<ManagedChannelVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedChannelVtable {
        destroy: ManagedChannel::destroy,
        delete: |p0| unsafe {
            ManagedChannel::destroy(p0);
            GarbageCollected::<ManagedChannel>::operator_delete(p0 as *mut rt::c_void);
        },
        send_response: |p0, p1, p2| rt::pure_virtual(),
        send_notification: |p0, p1| rt::pure_virtual(),
        flush_protocol_notifications: |p0| rt::pure_virtual(),
        trace: ManagedChannel::trace,
    },
},));

impl ClientTrustLevel {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::FullyTrusted as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl SessionPauseState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NotWaitingForDebugger as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorVtable {
    pub destroy: unsafe fn(*mut V8Inspector),
    pub delete: unsafe fn(*mut V8Inspector),
    pub context_created: unsafe fn(*mut V8Inspector, *const V8ContextInfo),
    pub context_destroyed: unsafe fn(*mut V8Inspector, usize),
    pub reset_context_group: unsafe fn(*mut V8Inspector, i32),
    pub context_by_id: unsafe fn(*mut V8Inspector, i32) -> MaybeLocal<Context>,
    pub unique_debugger_id: unsafe fn(*mut V8Inspector, i32) -> V8DebuggerId,
    pub isolate_id: unsafe fn(*mut V8Inspector) -> usize,
    pub idle_started: unsafe fn(*mut V8Inspector),
    pub idle_finished: unsafe fn(*mut V8Inspector),
    pub async_task_scheduled: unsafe fn(*mut V8Inspector, StringView, *mut rt::c_void, bool),
    pub async_task_canceled: unsafe fn(*mut V8Inspector, *mut rt::c_void),
    pub async_task_started: unsafe fn(*mut V8Inspector, *mut rt::c_void),
    pub async_task_finished: unsafe fn(*mut V8Inspector, *mut rt::c_void),
    pub all_async_tasks_canceled: unsafe fn(*mut V8Inspector),
    pub store_current_stack_trace: unsafe fn(*mut V8Inspector, StringView) -> V8StackTraceId,
    pub external_async_task_started: unsafe fn(*mut V8Inspector, *const V8StackTraceId),
    pub external_async_task_finished: unsafe fn(*mut V8Inspector, *const V8StackTraceId),
    pub exception_thrown:
        unsafe fn(*mut V8Inspector, usize, StringView, usize, StringView, StringView, u32, u32, usize, i32) -> u32,
    pub exception_revoked: unsafe fn(*mut V8Inspector, usize, u32, StringView),
    pub associate_exception_data: unsafe fn(*mut V8Inspector, usize, usize, usize, usize) -> bool,
    pub connect: unsafe fn(
        *mut V8Inspector,
        i32,
        *mut V8InspectorChannel,
        StringView,
        u32,
        u32,
    ) -> unique_ptr<V8InspectorSession, default_delete<V8InspectorSession>>,
    pub connect_shared: unsafe fn(
        *mut V8Inspector,
        i32,
        *mut V8InspectorChannel,
        StringView,
        u32,
        u32,
    ) -> shared_ptr<V8InspectorSession>,
    pub connect_shared_2: unsafe fn(
        *mut V8Inspector,
        i32,
        *mut ManagedChannel,
        StringView,
        u32,
        u32,
        *mut V8EmbedderState,
    ) -> shared_ptr<V8InspectorSession>,
    pub create_stack_trace:
        unsafe fn(*mut V8Inspector, usize) -> unique_ptr<V8StackTrace, default_delete<V8StackTrace>>,
    pub capture_stack_trace:
        unsafe fn(*mut V8Inspector, bool) -> unique_ptr<V8StackTrace, default_delete<V8StackTrace>>,
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_INSPECTOR_VTABLE: rt::Const<(rt::VTable<V8InspectorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8InspectorVtable {
        destroy: V8Inspector::destroy,
        delete: |p0| unsafe {
            V8Inspector::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        context_created: |p0, p1| rt::pure_virtual(),
        context_destroyed: |p0, p1| rt::pure_virtual(),
        reset_context_group: |p0, p1| rt::pure_virtual(),
        context_by_id: |p0, p1| rt::pure_virtual(),
        unique_debugger_id: |p0, p1| rt::pure_virtual(),
        isolate_id: |p0| rt::pure_virtual(),
        idle_started: |p0| rt::pure_virtual(),
        idle_finished: |p0| rt::pure_virtual(),
        async_task_scheduled: |p0, p1, p2, p3| rt::pure_virtual(),
        async_task_canceled: |p0, p1| rt::pure_virtual(),
        async_task_started: |p0, p1| rt::pure_virtual(),
        async_task_finished: |p0, p1| rt::pure_virtual(),
        all_async_tasks_canceled: |p0| rt::pure_virtual(),
        store_current_stack_trace: |p0, p1| rt::pure_virtual(),
        external_async_task_started: |p0, p1| rt::pure_virtual(),
        external_async_task_finished: |p0, p1| rt::pure_virtual(),
        exception_thrown: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9| rt::pure_virtual(),
        exception_revoked: |p0, p1, p2, p3| rt::pure_virtual(),
        associate_exception_data: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        connect: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        connect_shared: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        connect_shared_2: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        create_stack_trace: |p0, p1| rt::pure_virtual(),
        capture_stack_trace: |p0, p1| rt::pure_virtual(),
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(V8Inspector as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(V8InspectorChannel as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_inspector.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
