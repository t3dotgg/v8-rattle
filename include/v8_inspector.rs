// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-inspector.h

use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::{Isolate, Isolate_MessageErrorLevel};
use crate::include::v8_local_handle::{Local, LocalVector, MaybeLocal};
use crate::include::v8_message::Message;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String_;
use crate::include::v8_value::Value;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_DeepSerializedValue_a42c1, __Cr_unique_ptr_RemoteObject_1e809, __Cr_unique_ptr_StackTrace_df7a0,
    unique_ptr_DeepSerializationResult, unique_ptr_StringBuffer, unique_ptr_V8InspectorSession,
    unique_ptr_V8StackTrace,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{
    __Cr_vector_unique_ptr_Domain_6497c, __Cr_vector_unique_ptr_SearchMatch_93a89, vector_JsType, vector_V8StackFrame,
    vector_V8URLBreakpoint,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringView {
    pub m_is8Bit: bool,
    pub m_length: usize,
    pub m_characters8: *const u8,
}

impl StringView {
    #[inline(always)]
    pub unsafe fn m_characters16(&self) -> *mut *const u16 { (&raw const *self as *mut u8).add(16) as *mut *const u16 }
}

impl StringView {
    #[inline]
    pub unsafe fn new() -> Self { Self { m_is8Bit: true, m_length: 0, m_characters8: std::ptr::null::<u8>() } }

    #[inline]
    pub unsafe fn new_u8_ptr(characters: *const u8, length: usize) -> Self {
        Self { m_is8Bit: true, m_length: length, m_characters8: characters }
    }

    #[inline]
    pub unsafe fn new_u16_ptr(characters: *const u16, length: usize) -> Self {
        let mut this = Self { m_is8Bit: false, m_length: length, m_characters8: std::ptr::null::<u8>() };
        *this.m_characters16() = characters;
        this
    }

    #[inline]
    pub unsafe fn is8Bit(this: *const Self) -> bool { (*this).m_is8Bit }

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
pub struct StringBuffer_vtable {
    pub destroy: unsafe fn(*mut StringBuffer),
    pub delete: unsafe fn(*mut StringBuffer),
    pub string: unsafe fn(*const StringBuffer) -> StringView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer {
    pub vptr: *const rt::Table,
}

pub static StringBuffer_VTABLE: rt::Const<(rt::VTable<StringBuffer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringBuffer_vtable {
        destroy: StringBuffer::dtor,
        delete: |p0| unsafe {
            StringBuffer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        string: |p0| rt::pure_virtual(),
    },
},));

impl StringBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const StringBuffer_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ContextInfo {
    pub context: Local<Context>,
    /// Each v8::Context is a part of a group. The group id must be non-zero.
    pub contextGroupId: i32,
    pub humanReadableName: StringView,
    pub origin: StringView,
    pub auxData: StringView,
    pub hasMemoryOnConsole: bool,
}

impl V8ContextInfo {
    #[inline]
    pub unsafe fn new(context: Local<Context>, contextGroupId: i32, humanReadableName: StringView) -> Self {
        Self {
            context,
            contextGroupId,
            humanReadableName,
            origin: StringView::new(),
            auxData: StringView::new(),
            hasMemoryOnConsole: false,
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
    pub sourceURL: StringView,
    pub functionName: StringView,
    pub lineNumber: i32,
    pub columnNumber: i32,
    pub scriptId: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTrace_vtable {
    pub firstNonEmptySourceURL: unsafe fn(*const V8StackTrace) -> StringView,
    pub isEmpty: unsafe fn(*const V8StackTrace) -> bool,
    pub topSourceURL: unsafe fn(*const V8StackTrace) -> StringView,
    pub topLineNumber: unsafe fn(*const V8StackTrace) -> i32,
    pub topColumnNumber: unsafe fn(*const V8StackTrace) -> i32,
    pub topScriptId: unsafe fn(*const V8StackTrace) -> i32,
    pub topFunctionName: unsafe fn(*const V8StackTrace) -> StringView,
    pub isTopScriptOpaque: unsafe fn(*const V8StackTrace) -> bool,
    pub destroy: unsafe fn(*mut V8StackTrace),
    pub delete: unsafe fn(*mut V8StackTrace),
    pub buildInspectorObject: unsafe fn(*const V8StackTrace, i32) -> __Cr_unique_ptr_StackTrace_df7a0,
    pub toString: unsafe fn(*const V8StackTrace) -> unique_ptr_StringBuffer,
    pub clone: unsafe fn(*mut V8StackTrace) -> unique_ptr_V8StackTrace,
    pub frames: unsafe fn(*mut vector_V8StackFrame, *const V8StackTrace),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8StackTrace {
    pub vptr: *const rt::Table,
}

pub static V8StackTrace_VTABLE: rt::Const<(rt::VTable<V8StackTrace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8StackTrace_vtable {
        firstNonEmptySourceURL: |p0| rt::pure_virtual(),
        isEmpty: |p0| rt::pure_virtual(),
        topSourceURL: |p0| rt::pure_virtual(),
        topLineNumber: |p0| rt::pure_virtual(),
        topColumnNumber: |p0| rt::pure_virtual(),
        topScriptId: |p0| rt::pure_virtual(),
        topFunctionName: |p0| rt::pure_virtual(),
        isTopScriptOpaque: |p0| rt::pure_virtual(),
        destroy: V8StackTrace::dtor,
        delete: |p0| unsafe {
            V8StackTrace::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        buildInspectorObject: |p0, p1| rt::pure_virtual(),
        toString: |p0| rt::pure_virtual(),
        clone: |p0| rt::pure_virtual(),
        frames: |p0, p1| rt::pure_virtual(),
    },
},));

impl V8StackTrace {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const V8StackTrace_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSession_vtable {
    pub destroy: unsafe fn(*mut V8InspectorSession),
    pub delete: unsafe fn(*mut V8InspectorSession),
    pub addInspectedObject: unsafe fn(*mut V8InspectorSession, usize),
    pub dispatchProtocolMessage: unsafe fn(*mut V8InspectorSession, StringView, StringView),
    pub state: unsafe fn(*mut vector_JsType, *mut V8InspectorSession),
    pub supportedDomains: unsafe fn(*mut __Cr_vector_unique_ptr_Domain_6497c, *mut V8InspectorSession),
    pub schedulePauseOnNextStatement: unsafe fn(*mut V8InspectorSession, StringView, StringView),
    pub cancelPauseOnNextStatement: unsafe fn(*mut V8InspectorSession),
    pub breakProgram: unsafe fn(*mut V8InspectorSession, StringView, StringView),
    pub setSkipAllPauses: unsafe fn(*mut V8InspectorSession, bool),
    pub setSkipAllPausesForInternalUse: unsafe fn(*mut V8InspectorSession, bool),
    pub resume: unsafe fn(*mut V8InspectorSession, bool),
    pub stepOver: unsafe fn(*mut V8InspectorSession),
    pub searchInTextByLines: unsafe fn(
        *mut __Cr_vector_unique_ptr_SearchMatch_93a89,
        *mut V8InspectorSession,
        StringView,
        StringView,
        bool,
        bool,
    ),
    pub wrapObject:
        unsafe fn(*mut V8InspectorSession, usize, usize, StringView, bool) -> __Cr_unique_ptr_RemoteObject_1e809,
    pub unwrapObject: unsafe fn(
        *mut V8InspectorSession,
        *mut unique_ptr_StringBuffer,
        StringView,
        *mut Local<Value>,
        *mut Local<Context>,
        *mut unique_ptr_StringBuffer,
    ) -> bool,
    pub releaseObjectGroup: unsafe fn(*mut V8InspectorSession, StringView),
    pub triggerPreciseCoverageDeltaUpdate: unsafe fn(*mut V8InspectorSession, StringView),
    pub evaluate: unsafe fn(*mut V8InspectorSession, usize, StringView, bool) -> V8InspectorSession_EvaluateResult,
    pub stop: unsafe fn(*mut V8InspectorSession),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSession {
    pub vptr: *const rt::Table,
}

pub static V8InspectorSession_VTABLE: rt::Const<(rt::VTable<V8InspectorSession_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorSession_vtable {
            destroy: V8InspectorSession::dtor,
            delete: |p0| unsafe {
                V8InspectorSession::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            addInspectedObject: |p0, p1| rt::pure_virtual(),
            dispatchProtocolMessage: |p0, p1, p2| rt::pure_virtual(),
            state: |p0, p1| rt::pure_virtual(),
            supportedDomains: |p0, p1| rt::pure_virtual(),
            schedulePauseOnNextStatement: |p0, p1, p2| rt::pure_virtual(),
            cancelPauseOnNextStatement: |p0| rt::pure_virtual(),
            breakProgram: |p0, p1, p2| rt::pure_virtual(),
            setSkipAllPauses: |p0, p1| rt::pure_virtual(),
            setSkipAllPausesForInternalUse: |p0, p1| rt::pure_virtual(),
            resume: |p0, p1| rt::pure_virtual(),
            stepOver: |p0| rt::pure_virtual(),
            searchInTextByLines: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            wrapObject: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            unwrapObject: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            releaseObjectGroup: |p0, p1| rt::pure_virtual(),
            triggerPreciseCoverageDeltaUpdate: |p0, p1| rt::pure_virtual(),
            evaluate: |p0, p1, p2, p3| rt::pure_virtual(),
            stop: |p0| rt::pure_virtual(),
        },
    },));

impl V8InspectorSession {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const V8InspectorSession_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// Cross-context inspectable values (DOM nodes in different worlds, etc.).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSession_Inspectable_vtable {
    pub get: unsafe fn(*mut V8InspectorSession_Inspectable, usize) -> Local<Value>,
    pub destroy: unsafe fn(*mut V8InspectorSession_Inspectable),
    pub delete: unsafe fn(*mut V8InspectorSession_Inspectable),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSession_Inspectable {
    pub vptr: *const rt::Table,
}

pub static V8InspectorSession_Inspectable_VTABLE: rt::Const<(rt::VTable<V8InspectorSession_Inspectable_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorSession_Inspectable_vtable {
            get: |p0, p1| rt::pure_virtual(),
            destroy: V8InspectorSession_Inspectable::dtor,
            delete: |p0| unsafe {
                V8InspectorSession_Inspectable::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl V8InspectorSession_Inspectable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const V8InspectorSession_Inspectable_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSession_EvaluateResult {
    pub type_: V8InspectorSession_EvaluateResult_ResultType,
    pub value: Local<Value>,
}

pub type V8InspectorSession_EvaluateResult_ResultType = i32;
pub mod v8_inspector_session_evaluate_result_result_type {
    pub const kNotRun: i32 = 0;
    pub const kSuccess: i32 = 1;
    pub const kException: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValue {
    pub type_: unique_ptr_StringBuffer,
    pub value: MaybeLocal<Value>,
}

impl DeepSerializedValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_StringBuffer::__Cr_dtor_70278(&raw mut (*this).type_); }

    #[inline]
    pub unsafe fn new(mut type_: unique_ptr_StringBuffer, value: MaybeLocal<Value>) -> Self {
        let _type = rt::guard(&raw mut type_);
        Self { type_: unique_ptr_StringBuffer::new(&raw mut type_), value }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializationResult {
    /// Use std::variant when available.
    pub serializedValue: __Cr_unique_ptr_DeepSerializedValue_a42c1,
    pub errorMessage: unique_ptr_StringBuffer,
    pub isSuccess: bool,
}

impl DeepSerializationResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_StringBuffer::__Cr_dtor_70278(&raw mut (*this).errorMessage);
        __Cr_unique_ptr_DeepSerializedValue_a42c1::__Cr_dtor_13a1d(&raw mut (*this).serializedValue);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(mut serializedValue: __Cr_unique_ptr_DeepSerializedValue_a42c1) -> Self {
        let _serializedValue = rt::guard(&raw mut serializedValue);
        Self {
            serializedValue: __Cr_unique_ptr_DeepSerializedValue_a42c1::new(&raw mut serializedValue),
            errorMessage: unique_ptr_StringBuffer::new_157(),
            isSuccess: true,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorClient_vtable {
    pub destroy: unsafe fn(*mut V8InspectorClient),
    pub delete: unsafe fn(*mut V8InspectorClient),
    pub runMessageLoopOnPause: unsafe fn(*mut V8InspectorClient, i32),
    pub runMessageLoopOnInstrumentationPause: unsafe fn(*mut V8InspectorClient, i32),
    pub quitMessageLoopOnPause: unsafe fn(*mut V8InspectorClient),
    pub runIfWaitingForDebugger: unsafe fn(*mut V8InspectorClient, i32),
    pub muteMetrics: unsafe fn(*mut V8InspectorClient, i32),
    pub unmuteMetrics: unsafe fn(*mut V8InspectorClient, i32),
    pub beginUserGesture: unsafe fn(*mut V8InspectorClient),
    pub endUserGesture: unsafe fn(*mut V8InspectorClient),
    pub deepSerialize: unsafe fn(*mut V8InspectorClient, usize, i32, usize) -> unique_ptr_DeepSerializationResult,
    pub valueSubtype: unsafe fn(*mut V8InspectorClient, usize) -> unique_ptr_StringBuffer,
    pub descriptionForValueSubtype: unsafe fn(*mut V8InspectorClient, usize, usize) -> unique_ptr_StringBuffer,
    pub isInspectableHeapObject: unsafe fn(*mut V8InspectorClient, usize) -> bool,
    pub ensureDefaultContextInGroup: unsafe fn(*mut V8InspectorClient, i32) -> Local<Context>,
    pub beginEnsureAllContextsInGroup: unsafe fn(*mut V8InspectorClient, i32),
    pub endEnsureAllContextsInGroup: unsafe fn(*mut V8InspectorClient, i32),
    pub installAdditionalCommandLineAPI: unsafe fn(*mut V8InspectorClient, usize, usize),
    pub consoleAPIMessage: unsafe fn(
        *mut V8InspectorClient,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub consoleAPIMessage_2: unsafe fn(
        *mut V8InspectorClient,
        i32,
        i32,
        Isolate_MessageErrorLevel,
        *const StringView,
        *const StringView,
        u32,
        u32,
        *mut V8StackTrace,
    ),
    pub memoryInfo: unsafe fn(*mut V8InspectorClient, *mut Isolate, usize) -> MaybeLocal<Value>,
    pub consoleTime: unsafe fn(*mut V8InspectorClient, *mut Isolate, usize),
    pub consoleTimeEnd: unsafe fn(*mut V8InspectorClient, *mut Isolate, usize),
    pub consoleTimeStamp: unsafe fn(*mut V8InspectorClient, *mut Isolate, usize),
    pub consoleTimeStampWithArgs: unsafe fn(*mut V8InspectorClient, *mut Isolate, usize, *const LocalVector<Value>),
    pub consoleClear: unsafe fn(*mut V8InspectorClient, i32),
    pub currentTimeMS: unsafe fn(*mut V8InspectorClient) -> f64,
    pub startRepeatingTimer:
        unsafe fn(*mut V8InspectorClient, f64, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub cancelTimer: unsafe fn(*mut V8InspectorClient, *mut rt::c_void),
    pub canExecuteScripts: unsafe fn(*mut V8InspectorClient, i32) -> bool,
    pub maxAsyncCallStackDepthChanged: unsafe fn(*mut V8InspectorClient, i32),
    pub resourceNameToUrl: unsafe fn(*mut V8InspectorClient, *const StringView) -> unique_ptr_StringBuffer,
    pub generateUniqueId: unsafe fn(*mut V8InspectorClient) -> isize,
    pub dispatchError: unsafe fn(*mut V8InspectorClient, usize, usize, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorClient {
    pub vptr: *const rt::Table,
}

pub static V8InspectorClient_VTABLE: rt::Const<(rt::VTable<V8InspectorClient_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorClient_vtable {
            destroy: V8InspectorClient::dtor,
            delete: |p0| unsafe {
                V8InspectorClient::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            runMessageLoopOnPause: V8InspectorClient::runMessageLoopOnPause,
            runMessageLoopOnInstrumentationPause: V8InspectorClient::runMessageLoopOnInstrumentationPause,
            quitMessageLoopOnPause: V8InspectorClient::quitMessageLoopOnPause,
            runIfWaitingForDebugger: V8InspectorClient::runIfWaitingForDebugger,
            muteMetrics: V8InspectorClient::muteMetrics,
            unmuteMetrics: V8InspectorClient::unmuteMetrics,
            beginUserGesture: V8InspectorClient::beginUserGesture,
            endUserGesture: V8InspectorClient::endUserGesture,
            deepSerialize: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::deepSerialize(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3))
            },
            valueSubtype: |p0, p1| unsafe { V8InspectorClient::valueSubtype(p0, rt::same_bytes(p1)) },
            descriptionForValueSubtype: |p0, p1, p2| unsafe {
                V8InspectorClient::descriptionForValueSubtype(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            isInspectableHeapObject: |p0, p1| unsafe {
                V8InspectorClient::isInspectableHeapObject(p0, rt::same_bytes(p1))
            },
            ensureDefaultContextInGroup: V8InspectorClient::ensureDefaultContextInGroup,
            beginEnsureAllContextsInGroup: V8InspectorClient::beginEnsureAllContextsInGroup,
            endEnsureAllContextsInGroup: V8InspectorClient::endEnsureAllContextsInGroup,
            installAdditionalCommandLineAPI: |p0, p1, p2| unsafe {
                V8InspectorClient::installAdditionalCommandLineAPI(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            consoleAPIMessage: V8InspectorClient::consoleAPIMessage,
            consoleAPIMessage_2: V8InspectorClient::consoleAPIMessage_i32,
            memoryInfo: |p0, p1, p2| unsafe { V8InspectorClient::memoryInfo(p0, p1, rt::same_bytes(p2)) },
            consoleTime: |p0, p1, p2| unsafe { V8InspectorClient::consoleTime(p0, p1, rt::same_bytes(p2)) },
            consoleTimeEnd: |p0, p1, p2| unsafe { V8InspectorClient::consoleTimeEnd(p0, p1, rt::same_bytes(p2)) },
            consoleTimeStamp: |p0, p1, p2| unsafe { V8InspectorClient::consoleTimeStamp(p0, p1, rt::same_bytes(p2)) },
            consoleTimeStampWithArgs: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::consoleTimeStampWithArgs(p0, p1, rt::same_bytes(p2), p3)
            },
            consoleClear: V8InspectorClient::consoleClear,
            currentTimeMS: V8InspectorClient::currentTimeMS,
            startRepeatingTimer: V8InspectorClient::startRepeatingTimer,
            cancelTimer: V8InspectorClient::cancelTimer,
            canExecuteScripts: V8InspectorClient::canExecuteScripts,
            maxAsyncCallStackDepthChanged: V8InspectorClient::maxAsyncCallStackDepthChanged,
            resourceNameToUrl: V8InspectorClient::resourceNameToUrl,
            generateUniqueId: V8InspectorClient::generateUniqueId,
            dispatchError: |p0, p1, p2, p3| unsafe {
                V8InspectorClient::dispatchError(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
        },
    },));

impl V8InspectorClient {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const V8InspectorClient_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn runMessageLoopOnPause(this: *mut Self, contextGroupId: i32) {}

    #[inline]
    pub unsafe fn runMessageLoopOnInstrumentationPause(this: *mut Self, contextGroupId: i32) {
        ((**(this as *const *const V8InspectorClient_vtable)).runMessageLoopOnPause)(this, contextGroupId);
    }

    #[inline]
    pub unsafe fn quitMessageLoopOnPause(this: *mut Self) {}

    #[inline]
    pub unsafe fn runIfWaitingForDebugger(this: *mut Self, contextGroupId: i32) {}

    #[inline]
    pub unsafe fn muteMetrics(this: *mut Self, contextGroupId: i32) {}

    #[inline]
    pub unsafe fn unmuteMetrics(this: *mut Self, contextGroupId: i32) {}

    #[inline]
    pub unsafe fn beginUserGesture(this: *mut Self) {}

    #[inline]
    pub unsafe fn endUserGesture(this: *mut Self) {}

    #[inline]
    pub unsafe fn deepSerialize(
        this: *mut Self,
        v8Value: Local<Value>,
        maxDepth: i32,
        additionalParameters: Local<Object>,
    ) -> unique_ptr_DeepSerializationResult {
        unique_ptr_DeepSerializationResult::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn valueSubtype(this: *mut Self, p1: Local<Value>) -> unique_ptr_StringBuffer {
        unique_ptr_StringBuffer::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn descriptionForValueSubtype(
        this: *mut Self,
        p1: Local<Context>,
        p2: Local<Value>,
    ) -> unique_ptr_StringBuffer {
        unique_ptr_StringBuffer::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn isInspectableHeapObject(this: *mut Self, p1: Local<Object>) -> bool { true }

    #[inline]
    pub unsafe fn ensureDefaultContextInGroup(this: *mut Self, contextGroupId: i32) -> Local<Context> {
        Local::<Context>::new()
    }

    #[inline]
    pub unsafe fn beginEnsureAllContextsInGroup(this: *mut Self, contextGroupId: i32) {}

    #[inline]
    pub unsafe fn endEnsureAllContextsInGroup(this: *mut Self, contextGroupId: i32) {}

    #[inline]
    pub unsafe fn installAdditionalCommandLineAPI(this: *mut Self, p1: Local<Context>, p2: Local<Object>) {}

    /// Deprecated. Use version with contextId.
    #[inline]
    pub unsafe fn consoleAPIMessage(
        this: *mut Self,
        contextGroupId: i32,
        level_: Isolate_MessageErrorLevel,
        message: *const StringView,
        url: *const StringView,
        lineNumber: u32,
        columnNumber: u32,
        p7: *mut V8StackTrace,
    ) {
    }

    #[inline]
    pub unsafe fn consoleAPIMessage_i32(
        this: *mut Self,
        contextGroupId: i32,
        contextId: i32,
        level_: Isolate_MessageErrorLevel,
        message: *const StringView,
        url: *const StringView,
        lineNumber: u32,
        columnNumber: u32,
        stackTrace: *mut V8StackTrace,
    ) {
        Self::consoleAPIMessage(this, contextGroupId, level_, message, url, lineNumber, columnNumber, stackTrace);
    }

    #[inline]
    pub unsafe fn memoryInfo(this: *mut Self, p1: *mut Isolate, p2: Local<Context>) -> MaybeLocal<Value> {
        MaybeLocal::<Value>::new()
    }

    #[inline]
    pub unsafe fn consoleTime(this: *mut Self, isolate: *mut Isolate, label: Local<String_>) {}

    #[inline]
    pub unsafe fn consoleTimeEnd(this: *mut Self, isolate: *mut Isolate, label: Local<String_>) {}

    #[inline]
    pub unsafe fn consoleTimeStamp(this: *mut Self, isolate: *mut Isolate, label: Local<String_>) {}

    #[inline]
    pub unsafe fn consoleTimeStampWithArgs(
        this: *mut Self,
        isolate: *mut Isolate,
        label: Local<String_>,
        args: *const LocalVector<Value>,
    ) {
    }

    #[inline]
    pub unsafe fn consoleClear(this: *mut Self, contextGroupId: i32) {}

    #[inline]
    pub unsafe fn currentTimeMS(this: *mut Self) -> f64 { 0.0 }

    #[inline]
    pub unsafe fn startRepeatingTimer(
        this: *mut Self,
        p1: f64,
        p2: Option<unsafe fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn cancelTimer(this: *mut Self, data: *mut rt::c_void) {}

    /// TODO(dgozman): this was added to support service worker shadow page. We
    /// should not connect at all.
    #[inline]
    pub unsafe fn canExecuteScripts(this: *mut Self, contextGroupId: i32) -> bool { true }

    #[inline]
    pub unsafe fn maxAsyncCallStackDepthChanged(this: *mut Self, depth: i32) {}

    #[inline]
    pub unsafe fn resourceNameToUrl(this: *mut Self, resourceName: *const StringView) -> unique_ptr_StringBuffer {
        unique_ptr_StringBuffer::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    /// The caller would defer to generating a random 64 bit integer if
    /// this method returns 0.
    #[inline]
    pub unsafe fn generateUniqueId(this: *mut Self) -> isize { 0 }

    #[inline]
    pub unsafe fn dispatchError(this: *mut Self, p1: Local<Context>, p2: Local<Message>, p3: Local<Value>) {}
}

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
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).id = (*p1).id;
        pair::<isize, isize>::__Cr_op_assign_T_137b1(&raw mut (*this).debugger_id, &raw const (*p1).debugger_id);
        (*this).should_pause = (*p1).should_pause;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8URLBreakpoint {
    pub breakpointId: StringView,
    pub lineNumber: i32,
    pub columnNumber: __Cr_optional_15d95<i32>,
    pub selectorType: V8URLBreakpoint_SelectorType,
    pub selector: StringView,
    pub condition: StringView,
}

impl V8URLBreakpoint {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            breakpointId: StringView::new(),
            lineNumber: 0,
            columnNumber: __Cr_optional_15d95::<i32>::__Cr_new_fc009(),
            selectorType: 0,
            selector: StringView::new(),
            condition: StringView::new(),
        }
    }
}

pub type V8URLBreakpoint_SelectorType = u32;
impl V8URLBreakpoint {
    pub const kUrl: V8URLBreakpoint_SelectorType = 0;
    pub const kUrlRegex: V8URLBreakpoint_SelectorType = 1;
    pub const kScriptHash: V8URLBreakpoint_SelectorType = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8EmbedderState {
    pub urlBreakpoints: vector_V8URLBreakpoint,
}

impl rt::Destroy for V8EmbedderState {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8EmbedderState) { V8EmbedderState::dtor(this) }
}

impl V8EmbedderState {
    #[inline]
    pub unsafe fn new() -> Self { Self { urlBreakpoints: vector_V8URLBreakpoint::new() } }

    #[inline]
    pub unsafe fn new_V8EmbedderState_ref(p1: *mut Self) -> Self {
        Self { urlBreakpoints: vector_V8URLBreakpoint::__Cr_new_T_8c437(&raw mut (*p1).urlBreakpoints) }
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_V8URLBreakpoint::__Cr_ctor_T_b7b0f(&raw mut (*this).urlBreakpoints, &raw const (*p1).urlBreakpoints);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_V8URLBreakpoint::__Cr_dtor_6810b(&raw mut (*this).urlBreakpoints); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Inspector_vtable {
    pub destroy: unsafe fn(*mut V8Inspector),
    pub delete: unsafe fn(*mut V8Inspector),
    pub contextCreated: unsafe fn(*mut V8Inspector, *const V8ContextInfo),
    pub contextDestroyed: unsafe fn(*mut V8Inspector, usize),
    pub resetContextGroup: unsafe fn(*mut V8Inspector, i32),
    pub contextById: unsafe fn(*mut V8Inspector, i32) -> MaybeLocal<Context>,
    pub uniqueDebuggerId: unsafe fn(*mut V8Inspector, i32) -> V8DebuggerId,
    pub isolateId: unsafe fn(*mut V8Inspector) -> usize,
    pub idleStarted: unsafe fn(*mut V8Inspector),
    pub idleFinished: unsafe fn(*mut V8Inspector),
    pub asyncTaskScheduled: unsafe fn(*mut V8Inspector, StringView, *mut rt::c_void, bool),
    pub asyncTaskCanceled: unsafe fn(*mut V8Inspector, *mut rt::c_void),
    pub asyncTaskStarted: unsafe fn(*mut V8Inspector, *mut rt::c_void),
    pub asyncTaskFinished: unsafe fn(*mut V8Inspector, *mut rt::c_void),
    pub allAsyncTasksCanceled: unsafe fn(*mut V8Inspector),
    pub storeCurrentStackTrace: unsafe fn(*mut V8Inspector, StringView) -> V8StackTraceId,
    pub externalAsyncTaskStarted: unsafe fn(*mut V8Inspector, *const V8StackTraceId),
    pub externalAsyncTaskFinished: unsafe fn(*mut V8Inspector, *const V8StackTraceId),
    pub exceptionThrown:
        unsafe fn(*mut V8Inspector, usize, StringView, usize, StringView, StringView, u32, u32, usize, i32) -> u32,
    pub exceptionRevoked: unsafe fn(*mut V8Inspector, usize, u32, StringView),
    pub associateExceptionData: unsafe fn(*mut V8Inspector, usize, usize, usize, usize) -> bool,
    pub connect: unsafe fn(
        *mut V8Inspector,
        i32,
        *mut V8Inspector_Channel,
        StringView,
        V8Inspector_ClientTrustLevel,
        V8Inspector_SessionPauseState,
    ) -> unique_ptr_V8InspectorSession,
    pub connectShared: unsafe fn(
        *mut V8Inspector,
        i32,
        *mut V8Inspector_Channel,
        StringView,
        V8Inspector_ClientTrustLevel,
        V8Inspector_SessionPauseState,
    ) -> shared_ptr<V8InspectorSession, *mut V8InspectorSession>,
    pub connectShared_2: unsafe fn(
        *mut V8Inspector,
        i32,
        *mut V8Inspector_ManagedChannel,
        StringView,
        V8Inspector_ClientTrustLevel,
        V8Inspector_SessionPauseState,
        *mut V8EmbedderState,
    ) -> shared_ptr<V8InspectorSession, *mut V8InspectorSession>,
    pub createStackTrace: unsafe fn(*mut V8Inspector, usize) -> unique_ptr_V8StackTrace,
    pub captureStackTrace: unsafe fn(*mut V8Inspector, bool) -> unique_ptr_V8StackTrace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Inspector {
    pub vptr: *const rt::Table,
}

pub static V8Inspector_VTABLE: rt::Const<(rt::VTable<V8Inspector_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8Inspector_vtable {
        destroy: V8Inspector::dtor,
        delete: |p0| unsafe {
            V8Inspector::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        contextCreated: |p0, p1| rt::pure_virtual(),
        contextDestroyed: |p0, p1| rt::pure_virtual(),
        resetContextGroup: |p0, p1| rt::pure_virtual(),
        contextById: |p0, p1| rt::pure_virtual(),
        uniqueDebuggerId: |p0, p1| rt::pure_virtual(),
        isolateId: |p0| rt::pure_virtual(),
        idleStarted: |p0| rt::pure_virtual(),
        idleFinished: |p0| rt::pure_virtual(),
        asyncTaskScheduled: |p0, p1, p2, p3| rt::pure_virtual(),
        asyncTaskCanceled: |p0, p1| rt::pure_virtual(),
        asyncTaskStarted: |p0, p1| rt::pure_virtual(),
        asyncTaskFinished: |p0, p1| rt::pure_virtual(),
        allAsyncTasksCanceled: |p0| rt::pure_virtual(),
        storeCurrentStackTrace: |p0, p1| rt::pure_virtual(),
        externalAsyncTaskStarted: |p0, p1| rt::pure_virtual(),
        externalAsyncTaskFinished: |p0, p1| rt::pure_virtual(),
        exceptionThrown: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9| rt::pure_virtual(),
        exceptionRevoked: |p0, p1, p2, p3| rt::pure_virtual(),
        associateExceptionData: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        connect: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        connectShared: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        connectShared_2: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        createStackTrace: |p0, p1| rt::pure_virtual(),
        captureStackTrace: |p0, p1| rt::pure_virtual(),
    },
},));

impl V8Inspector {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const V8Inspector_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// Connection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Inspector_Channel_vtable {
    pub destroy: unsafe fn(*mut V8Inspector_Channel),
    pub delete: unsafe fn(*mut V8Inspector_Channel),
    pub sendResponse: unsafe fn(*mut V8Inspector_Channel, i32, usize),
    pub sendNotification: unsafe fn(*mut V8Inspector_Channel, usize),
    pub flushProtocolNotifications: unsafe fn(*mut V8Inspector_Channel),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Inspector_Channel {
    pub vptr: *const rt::Table,
}

pub static V8Inspector_Channel_VTABLE: rt::Const<(rt::VTable<V8Inspector_Channel_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8Inspector_Channel_vtable {
            destroy: V8Inspector_Channel::dtor,
            delete: |p0| unsafe {
                V8Inspector_Channel::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            sendResponse: |p0, p1, p2| rt::pure_virtual(),
            sendNotification: |p0, p1| rt::pure_virtual(),
            flushProtocolNotifications: |p0| rt::pure_virtual(),
        },
    },));

impl V8Inspector_Channel {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const V8Inspector_Channel_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Inspector_ManagedChannel_vtable {
    pub destroy: unsafe fn(*mut V8Inspector_ManagedChannel),
    pub delete: unsafe fn(*mut V8Inspector_ManagedChannel),
    pub sendResponse: unsafe fn(*mut V8Inspector_ManagedChannel, i32, usize),
    pub sendNotification: unsafe fn(*mut V8Inspector_ManagedChannel, usize),
    pub flushProtocolNotifications: unsafe fn(*mut V8Inspector_ManagedChannel),
    pub Trace: unsafe fn(*const V8Inspector_ManagedChannel, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Inspector_ManagedChannel {
    pub vptr: *const rt::Table,
}

pub static V8Inspector_ManagedChannel_VTABLE: rt::Const<(rt::VTable<V8Inspector_ManagedChannel_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8Inspector_ManagedChannel_vtable {
            destroy: V8Inspector_ManagedChannel::dtor,
            delete: |p0| unsafe {
                V8Inspector_ManagedChannel::dtor(p0);
                GarbageCollected::<V8Inspector_ManagedChannel>::op_delete(p0 as *mut rt::c_void);
            },
            sendResponse: |p0, p1, p2| rt::pure_virtual(),
            sendNotification: |p0, p1| rt::pure_virtual(),
            flushProtocolNotifications: |p0| rt::pure_virtual(),
            Trace: V8Inspector_ManagedChannel::Trace,
        },
    },));

impl V8Inspector_ManagedChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const V8Inspector_ManagedChannel_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {}
}

pub type V8Inspector_ClientTrustLevel = u32;
impl V8Inspector {
    pub const kUntrusted: V8Inspector_ClientTrustLevel = 0;
    pub const kFullyTrusted: V8Inspector_ClientTrustLevel = 1;
}

pub type V8Inspector_SessionPauseState = u32;
impl V8Inspector {
    pub const kWaitingForDebugger: V8Inspector_SessionPauseState = 0;
    pub const kNotWaitingForDebugger: V8Inspector_SessionPauseState = 1;
}
