// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-callbacks.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::String;
use crate::include::v8_script::UnboundScript;
use crate::test_::cctest::test_api::New;

/// A JIT code event is issued each time code is added, moved or removed.
///
/// \note removal events are not currently issued.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitCodeEvent {
    /// Type of event.
    pub type_: JitCodeEventEventType,
    pub code_type: JitCodeEventCodeType,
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
    pub wasm_source_info: *mut wasm_source_info_t,
    /// Only valid for CODE_ADD_LINE_POS_INFO
    pub line_info: line_info_t,
    pub isolate: *mut Isolate,
}

impl JitCodeEvent {
    /// Only valid for CODE_ADDED.
    #[inline(always)]
    pub unsafe fn name(&self) -> *mut name_t { &raw const self.line_info as *mut name_t }

    /// New location of instructions. Only valid for CODE_MOVED.
    #[inline(always)]
    pub unsafe fn new_code_start(&self) -> *mut *mut rt::c_void { &raw const self.line_info as *mut *mut rt::c_void }
}

impl JitCodeEvent {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: JitCodeEventEventType::CODE_ADDED,
            code_type: JitCodeEventCodeType::BYTE_CODE,
            code_start: std::ptr::null_mut::<rt::c_void>(),
            code_len: 0,
            script: Local::<UnboundScript>::new(),
            user_data: std::ptr::null_mut::<rt::c_void>(),
            wasm_source_info: std::ptr::null_mut::<wasm_source_info_t>(),
            line_info: rt::zeroed!(line_info_t),
            isolate: std::ptr::null_mut::<Isolate>(),
        }
    }
}

rt::forward!(JitCodeEvent as New: new() -> Self = Self::new);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JitCodeEventEventType {
    CODE_ADDED,
    CODE_MOVED,
    CODE_REMOVED,
    CODE_ADD_LINE_POS_INFO,
    CODE_START_LINE_INFO_RECORDING,
    CODE_END_LINE_INFO_RECORDING,
}

/// Definition of the code position type. The "POSITION" type means the place
/// in the source code which are of interest when making stack traces to
/// pin-point the source location of a stack frame as close as possible.
/// The "STATEMENT_POSITION" means the place at the beginning of each
/// statement, and is used to indicate possible break locations.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JitCodeEventPositionType {
    POSITION,
    STATEMENT_POSITION,
}

/// There are three different kinds of CodeType, one for JIT code generated
/// by the optimizing compiler, one for byte code generated for the
/// interpreter, and one for code generated from Wasm. For JIT_CODE and
/// WASM_CODE, |code_start| points to the beginning of jitted assembly code,
/// while for BYTE_CODE events, |code_start| points to the first bytecode of
/// the interpreted function.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JitCodeEventCodeType {
    BYTE_CODE,
    JIT_CODE,
    WASM_CODE,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct name_t {
    /// Name of the object associated with the code, note that the string is not
    /// zero-terminated.
    pub str_: *const i8,
    /// Number of chars in str.
    pub len: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct line_info_t {
    /// PC offset
    pub offset: usize,
    /// Code position
    pub pos: usize,
    /// The position type.
    pub position_type: JitCodeEventPositionType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wasm_source_info_t {
    /// Source file name.
    pub filename: *const i8,
    /// Length of filename.
    pub filename_size: usize,
    /// Line number table, which maps offsets of JITted code to line numbers of
    /// source file.
    pub line_number_table: *const line_info_t,
    /// Number of entries in the line number table.
    pub line_number_table_size: usize,
}

/// Option flags passed to the set_jit_code_event_handler function.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JitCodeEventOptions {
    JitCodeEventDefault = 0,
    /// Generate callbacks for already existent code.
    JitCodeEventEnumExisting = 1,
}

impl JitCodeEventOptions {
    pub const LAST_JIT_CODE_EVENT_OPTION: Self = Self::JitCodeEventEnumExisting;
}

// --- Garbage Collection Callbacks ---

/// Applications can register callback functions which will be called before and
/// after certain garbage collection operations.  Allocations are not allowed in
/// the callback functions, you therefore cannot manipulate objects (set or
/// delete properties for example) since it is possible such operations will
/// result in the allocation of objects.
/// TODO(v8:12612): Deprecate GC_TYPE_MINOR_MARK_SWEEP after updating blink.
pub type GCType = u32;
pub const GC_TYPE_SCAVENGE: GCType = 1 << 0;
pub const GC_TYPE_MINOR_MARK_SWEEP: GCType = 1 << 1;
pub const GC_TYPE_MARK_SWEEP_COMPACT: GCType = 1 << 2;
pub const GC_TYPE_INCREMENTAL_MARKING: GCType = 1 << 3;
pub const GC_TYPE_PROCESS_WEAK_CALLBACKS: GCType = 1 << 4;
pub const GC_TYPE_ALL: GCType = GC_TYPE_SCAVENGE
    | GC_TYPE_MINOR_MARK_SWEEP
    | GC_TYPE_MARK_SWEEP_COMPACT
    | GC_TYPE_INCREMENTAL_MARKING
    | GC_TYPE_PROCESS_WEAK_CALLBACKS;

/// GCCallbackFlags is used to notify additional information about the GC
/// callback.
///  - GC_CALLBACK_FLAG_CONSTRUCT_RETAINED_OBJECT_INFOS: The GC callback is for
///    constructing retained object infos.
///  - GC_CALLBACK_FLAG_FORCED: The GC callback is for a forced GC for testing.
///  - GC_CALLBACK_FLAG_SYNCHRONOUS_PHANTOM_CALLBACK_PROCESSING: The GC callback
///    is called synchronously without getting posted to an idle task.
///  - GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE: The GC callback is called
///    in a phase where V8 is trying to collect all available garbage
///    (e.g., handling a low memory notification).
///  - GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION: The GC callback is called to
///    trigger an idle garbage collection.
pub type GCCallbackFlags = u32;
pub const NO_GC_CALLBACK_FLAGS: GCCallbackFlags = 0;
pub const GC_CALLBACK_FLAG_CONSTRUCT_RETAINED_OBJECT_INFOS: GCCallbackFlags = 1 << 1;
pub const GC_CALLBACK_FLAG_FORCED: GCCallbackFlags = 1 << 2;
pub const GC_CALLBACK_FLAG_SYNCHRONOUS_PHANTOM_CALLBACK_PROCESSING: GCCallbackFlags = 1 << 3;
pub const GC_CALLBACK_FLAG_COLLECT_ALL_AVAILABLE_GARBAGE: GCCallbackFlags = 1 << 4;
pub const GC_CALLBACK_FLAG_COLLECT_ALL_EXTERNAL_MEMORY: GCCallbackFlags = 1 << 5;
pub const GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION: GCCallbackFlags = 1 << 6;
pub const GC_CALLBACK_FLAG_LAST_RESORT: GCCallbackFlags = 1 << 7;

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

rt::forward!(OOMDetails as New: new() -> Self = Self::new);

impl LogEventStatus {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Start as i32 || number > Self::Log as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LogEventStatus {
    Start = 0,
    End = 1,
    Log = 2,
}

/// --- Crashkeys Callback ---
/// Deprecated: use V8::set_crash_key_callbacks instead.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CrashKeyId {
    IsolateAddress,
    ReadonlySpaceFirstPageAddress,
    MapSpaceFirstPageAddress,
    OldSpaceFirstPageAddress,
    CodeRangeBaseAddress,
    CodeSpaceFirstPageAddress,
    DumpType,
    SnapshotChecksumCalculated,
    SnapshotChecksumExpected,
}

impl CrashKeyId {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::IsolateAddress as i32 || number > Self::SnapshotChecksumExpected as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CrashKeySize {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Size32 as i32 || number > Self::Size1024 as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CrashKeySize {
    Size32,
    Size64,
    Size256,
    Size1024,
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
    pub modified_source: MaybeLocal<String>,
}

// --- Failed Access Check Callback ---

/// Access type specification.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessType {
    ACCESS_GET,
    ACCESS_SET,
    ACCESS_HAS,
    ACCESS_DELETE,
    ACCESS_KEYS,
}

impl AccessType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::ACCESS_KEYS as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl WasmAsyncSuccess {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Success as i32 || number > Self::Fail as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmAsyncSuccess {
    Success,
    Fail,
}

/// Import phases in import requests.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModuleImportPhase {
    Source,
    Defer,
    Evaluation,
}

impl ModuleImportPhase {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Source as i32 || number > Self::Evaluation as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_callbacks.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
