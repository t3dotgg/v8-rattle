// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-callbacks.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::String_;
use crate::include::v8_script::UnboundScript;

/// *
/// A JIT code event is issued each time code is added, moved or removed.
///
/// \note removal events are not currently issued.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitCodeEvent {
    /// Type of event.
    pub type_: JitCodeEvent_EventType,
    pub code_type: JitCodeEvent_CodeType,
    /// Start of the instructions.
    pub code_start: *mut rt::c_void,
    /// Size of the instructions.
    pub code_len: usize,
    /// Script info for CODE_ADDED event.
    pub script: Local<UnboundScript>,
    /// User-defined data for *_LINE_INFO_* event. It's used to hold the source
    /// code line information which is returned from the
    /// CODE_START_LINE_INFO_RECORDING event. And it's passed to subsequent
    /// CODE_ADD_LINE_POS_INFO and CODE_END_LINE_INFO_RECORDING events.
    pub user_data: *mut rt::c_void,
    pub wasm_source_info: *mut JitCodeEvent_wasm_source_info_t,
    /// Only valid for CODE_ADD_LINE_POS_INFO
    pub line_info: JitCodeEvent_line_info_t,
    pub isolate: *mut Isolate,
}

impl JitCodeEvent {
    /// Only valid for CODE_ADDED.
    #[inline(always)]
    pub unsafe fn name(&self) -> *mut JitCodeEvent_name_t {
        (&raw const *self as *mut u8).add(48) as *mut JitCodeEvent_name_t
    }

    /// New location of instructions. Only valid for CODE_MOVED.
    #[inline(always)]
    pub unsafe fn new_code_start(&self) -> *mut *mut rt::c_void {
        (&raw const *self as *mut u8).add(48) as *mut *mut rt::c_void
    }
}

impl JitCodeEvent {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: 0,
            code_type: 0,
            code_start: std::ptr::null_mut::<rt::c_void>(),
            code_len: 0,
            script: Local::<UnboundScript>::new(),
            user_data: std::ptr::null_mut::<rt::c_void>(),
            wasm_source_info: std::ptr::null_mut::<JitCodeEvent_wasm_source_info_t>(),
            line_info: rt::zeroed!(JitCodeEvent_line_info_t),
            isolate: std::ptr::null_mut::<Isolate>(),
        }
    }
}

pub type JitCodeEvent_EventType = u32;
impl JitCodeEvent {
    pub const CODE_ADDED: JitCodeEvent_EventType = 0;
    pub const CODE_MOVED: JitCodeEvent_EventType = 1;
    pub const CODE_REMOVED: JitCodeEvent_EventType = 2;
    pub const CODE_ADD_LINE_POS_INFO: JitCodeEvent_EventType = 3;
    pub const CODE_START_LINE_INFO_RECORDING: JitCodeEvent_EventType = 4;
    pub const CODE_END_LINE_INFO_RECORDING: JitCodeEvent_EventType = 5;
}

/// Definition of the code position type. The "POSITION" type means the place
/// in the source code which are of interest when making stack traces to
/// pin-point the source location of a stack frame as close as possible.
/// The "STATEMENT_POSITION" means the place at the beginning of each
/// statement, and is used to indicate possible break locations.
pub type JitCodeEvent_PositionType = u32;
impl JitCodeEvent {
    pub const POSITION: JitCodeEvent_PositionType = 0;
    pub const STATEMENT_POSITION: JitCodeEvent_PositionType = 1;
}

/// There are three different kinds of CodeType, one for JIT code generated
/// by the optimizing compiler, one for byte code generated for the
/// interpreter, and one for code generated from Wasm. For JIT_CODE and
/// WASM_CODE, |code_start| points to the beginning of jitted assembly code,
/// while for BYTE_CODE events, |code_start| points to the first bytecode of
/// the interpreted function.
pub type JitCodeEvent_CodeType = u32;
impl JitCodeEvent {
    pub const BYTE_CODE: JitCodeEvent_CodeType = 0;
    pub const JIT_CODE: JitCodeEvent_CodeType = 1;
    pub const WASM_CODE: JitCodeEvent_CodeType = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitCodeEvent_name_t {
    /// Name of the object associated with the code, note that the string is not
    /// zero-terminated.
    pub str_: *const i8,
    /// Number of chars in str.
    pub len: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitCodeEvent_line_info_t {
    /// PC offset
    pub offset: usize,
    /// Code position
    pub pos: usize,
    /// The position type.
    pub position_type: JitCodeEvent_PositionType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitCodeEvent_wasm_source_info_t {
    /// Source file name.
    pub filename: *const i8,
    /// Length of filename.
    pub filename_size: usize,
    /// Line number table, which maps offsets of JITted code to line numbers of
    /// source file.
    pub line_number_table: *const JitCodeEvent_line_info_t,
    /// Number of entries in the line number table.
    pub line_number_table_size: usize,
}

/// *
/// Option flags passed to the SetJitCodeEventHandler function.
pub type JitCodeEventOptions = u32;
pub const kJitCodeEventDefault: JitCodeEventOptions = 0;
/// Generate callbacks for already existent code.
pub const kJitCodeEventEnumExisting: JitCodeEventOptions = 1;
pub const kLastJitCodeEventOption: JitCodeEventOptions = kJitCodeEventEnumExisting;

// --- Garbage Collection Callbacks ---

/// *
/// Applications can register callback functions which will be called before and
/// after certain garbage collection operations.  Allocations are not allowed in
/// the callback functions, you therefore cannot manipulate objects (set or
/// delete properties for example) since it is possible such operations will
/// result in the allocation of objects.
/// TODO(v8:12612): Deprecate kGCTypeMinorMarkSweep after updating blink.
pub type GCType = u32;
pub const kGCTypeScavenge: GCType = 1 << 0;
pub const kGCTypeMinorMarkSweep: GCType = 1 << 1;
pub const kGCTypeMarkSweepCompact: GCType = 1 << 2;
pub const kGCTypeIncrementalMarking: GCType = 1 << 3;
pub const kGCTypeProcessWeakCallbacks: GCType = 1 << 4;
pub const kGCTypeAll: GCType = kGCTypeScavenge
    | kGCTypeMinorMarkSweep
    | kGCTypeMarkSweepCompact
    | kGCTypeIncrementalMarking
    | kGCTypeProcessWeakCallbacks;

/// *
/// GCCallbackFlags is used to notify additional information about the GC
/// callback.
///  - kGCCallbackFlagConstructRetainedObjectInfos: The GC callback is for
///    constructing retained object infos.
///  - kGCCallbackFlagForced: The GC callback is for a forced GC for testing.
///  - kGCCallbackFlagSynchronousPhantomCallbackProcessing: The GC callback
///    is called synchronously without getting posted to an idle task.
///  - kGCCallbackFlagCollectAllAvailableGarbage: The GC callback is called
///    in a phase where V8 is trying to collect all available garbage
///    (e.g., handling a low memory notification).
///  - kGCCallbackScheduleIdleGarbageCollection: The GC callback is called to
///    trigger an idle garbage collection.
pub type GCCallbackFlags = u32;
pub const kNoGCCallbackFlags: GCCallbackFlags = 0;
pub const kGCCallbackFlagConstructRetainedObjectInfos: GCCallbackFlags = 1 << 1;
pub const kGCCallbackFlagForced: GCCallbackFlags = 1 << 2;
pub const kGCCallbackFlagSynchronousPhantomCallbackProcessing: GCCallbackFlags = 1 << 3;
pub const kGCCallbackFlagCollectAllAvailableGarbage: GCCallbackFlags = 1 << 4;
pub const kGCCallbackFlagCollectAllExternalMemory: GCCallbackFlags = 1 << 5;
pub const kGCCallbackScheduleIdleGarbageCollection: GCCallbackFlags = 1 << 6;
pub const kGCCallbackFlagLastResort: GCCallbackFlags = 1 << 7;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OOMDetails {
    pub is_heap_oom: bool,
    pub detail: *const i8,
}

impl OOMDetails {
    #[inline]
    pub unsafe fn new() -> Self { Self { is_heap_oom: false, detail: std::ptr::null::<i8>() } }
}

// --- Tracing ---

pub type LogEventStatus = i32;
pub const kStart: LogEventStatus = 0;
pub const kEnd: LogEventStatus = 1;
pub const kLog: LogEventStatus = 2;

/// --- Crashkeys Callback ---
/// Deprecated: use V8::SetCrashKeyCallbacks instead.
pub type CrashKeyId = i32;
pub mod crash_key_id {
    pub const kIsolateAddress: i32 = 0;
    pub const kReadonlySpaceFirstPageAddress: i32 = 1;
    pub const kMapSpaceFirstPageAddress: i32 = 2;
    pub const kOldSpaceFirstPageAddress: i32 = 3;
    pub const kCodeRangeBaseAddress: i32 = 4;
    pub const kCodeSpaceFirstPageAddress: i32 = 5;
    pub const kDumpType: i32 = 6;
    pub const kSnapshotChecksumCalculated: i32 = 7;
    pub const kSnapshotChecksumExpected: i32 = 8;
}

pub type CrashKeySize = i32;
pub mod crash_key_size {
    pub const Size32: i32 = 0;
    pub const Size64: i32 = 1;
    pub const Size256: i32 = 2;
    pub const Size1024: i32 = 3;
}

/// --- Modify Code Generation From Strings Callback ---
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModifyCodeGenerationFromStringsResult {
    /// If true, proceed with the codegen algorithm. Otherwise, block it.
    pub codegen_allowed: bool,
    /// Overwrite the original source with this string, if present.
    /// Use the original source if empty.
    /// This field is considered only if codegen_allowed is true.
    pub modified_source: MaybeLocal<String_>,
}

// --- Failed Access Check Callback ---

/// *
/// Access type specification.
pub type AccessType = u32;
pub const ACCESS_GET: AccessType = 0;
pub const ACCESS_SET: AccessType = 1;
pub const ACCESS_HAS: AccessType = 2;
pub const ACCESS_DELETE: AccessType = 3;
pub const ACCESS_KEYS: AccessType = 4;

pub type WasmAsyncSuccess = i32;
pub mod wasm_async_success {
    pub const kSuccess: i32 = 0;
    pub const kFail: i32 = 1;
}

/// *
/// Import phases in import requests.
pub type ModuleImportPhase = i32;
pub mod module_import_phase {
    pub const kSource: i32 = 0;
    pub const kDefer: i32 = 1;
    pub const kEvaluation: i32 = 2;
}
