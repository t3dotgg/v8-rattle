// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-unwinder.h

use crate::include::v8_embedder_state_scope::EmbedderStateTag;
use crate::lib::__memory::unique_ptr::unique_ptr_CalleeSavedRegisters;

/// A RegisterState represents the current state of registers used
/// by the sampling profiler API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterState {
    /// Instruction pointer.
    pub pc: *mut rt::c_void,
    /// Stack pointer.
    pub sp: *mut rt::c_void,
    /// Frame pointer.
    pub fp: *mut rt::c_void,
    /// Link register (or nullptr on platforms without a link register).
    pub lr: *mut rt::c_void,
    /// Callee saved registers (or null if no callee saved registers were stored)
    pub callee_saved: unique_ptr_CalleeSavedRegisters,
}

impl rt::Destroy for RegisterState {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegisterState) { RegisterState::dtor(this) }
}

/// A StateTag represents a possible state of the VM.
/// This enum is append-only to preserve compatibility with historical logs.
/// Add new states only at the end and do not reorder or remove existing values.
/// LINT.IfChange
pub type StateTag = u16;
pub const JS: StateTag = 0;
pub const GC: StateTag = 1;
pub const PARSER: StateTag = 2;
pub const BYTECODE_COMPILER: StateTag = 3;
pub const COMPILER: StateTag = 4;
pub const OTHER: StateTag = 5;
pub const EXTERNAL: StateTag = 6;
pub const ATOMICS_WAIT: StateTag = 7;
pub const IDLE: StateTag = 8;
pub const LOGGING: StateTag = 9;
pub const IDLE_EXTERNAL: StateTag = 10;

// LINT.ThenChange(../tools/profile.mjs, ../tools/tickprocessor.mjs)

#[inline]
pub unsafe fn IsExternal(state: StateTag) -> bool { state == EXTERNAL || state == IDLE_EXTERNAL }

#[inline]
pub unsafe fn IsIdle(state: StateTag) -> bool { state == IDLE || state == IDLE_EXTERNAL }

/// The output structure filled up by GetStackSample API function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SampleInfo {
    /// Number of frames collected.
    pub frames_count: usize,
    /// External callback address if VM is
    /// executing an external callback.
    pub external_callback_entry: *mut rt::c_void,
    /// Incumbent native context address.
    pub context: *mut rt::c_void,
    /// Native context address for embedder state
    pub embedder_context: *mut rt::c_void,
    /// Current VM state.
    pub vm_state: StateTag,
    /// Current Embedder state
    pub embedder_state: EmbedderStateTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRange {
    pub start: *const rt::c_void,
    pub length_in_bytes: usize,
}

impl MemoryRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: std::ptr::null::<rt::c_void>(), length_in_bytes: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSEntryStub {
    pub code: MemoryRange,
}

impl JSEntryStub {
    #[inline]
    pub unsafe fn new() -> Self { Self { code: MemoryRange::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSEntryStubs {
    pub js_entry_stub: JSEntryStub,
    pub js_construct_entry_stub: JSEntryStub,
    pub js_run_microtasks_entry_stub: JSEntryStub,
}

impl JSEntryStubs {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            js_entry_stub: JSEntryStub::new(),
            js_construct_entry_stub: JSEntryStub::new(),
            js_run_microtasks_entry_stub: JSEntryStub::new(),
        }
    }
}

/// *
/// Various helpers for skipping over V8 frames in a given stack.
///
/// The unwinder API is only supported on the x64, ARM64 and ARM32 architectures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Unwinder {
    pub _empty: u8,
}
