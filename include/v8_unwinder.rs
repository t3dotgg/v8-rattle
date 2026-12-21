// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-unwinder.h

use crate::include::v8_embedder_state_scope::EmbedderStateTag;
use crate::include::v8_unwinder_state::CalleeSavedRegisters;
use crate::lib::memory::{default_delete, unique_ptr};
use rt::{Place as _, Ptr, Text as _};

/// A RegisterState represents the current state of registers used
/// by the sampling profiler API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterState {
    /// Instruction pointer.
    pub pc: Ptr<rt::c_void>,
    /// Stack pointer.
    pub sp: Ptr<rt::c_void>,
    /// Frame pointer.
    pub fp: Ptr<rt::c_void>,
    /// Link register (or nullptr on platforms without a link register).
    pub lr: Ptr<rt::c_void>,
    /// Callee saved registers (or null if no callee saved registers were stored)
    pub callee_saved: unique_ptr<CalleeSavedRegisters, default_delete<CalleeSavedRegisters>>,
}

impl rt::Destroy for RegisterState {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegisterState) { RegisterState::destroy(&*this) }
}

/// A StateTag represents a possible state of the VM.
/// This enum is append-only to preserve compatibility with historical logs.
/// Add new states only at the end and do not reorder or remove existing values.
/// LINT.IfChange
#[repr(u16)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StateTag {
    JS,
    GC,
    PARSER,
    BYTECODE_COMPILER,
    COMPILER,
    OTHER,
    EXTERNAL,
    ATOMICS_WAIT,
    IDLE,
    LOGGING,
    IDLE_EXTERNAL,
}

impl StateTag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u16) -> Self {
        if number > Self::IDLE_EXTERNAL as u16 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

// LINT.ThenChange(../tools/profile.mjs, ../tools/tickprocessor.mjs)

#[inline]
pub unsafe fn is_external(state: StateTag) -> bool { matches!(state, StateTag::EXTERNAL | StateTag::IDLE_EXTERNAL) }

#[inline]
pub unsafe fn is_idle(state: StateTag) -> bool { matches!(state, StateTag::IDLE | StateTag::IDLE_EXTERNAL) }

/// The output structure filled up by get_stack_sample API function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SampleInfo {
    /// Number of frames collected.
    pub frames_count: usize,
    /// External callback address if VM is
    /// executing an external callback.
    pub external_callback_entry: Ptr<rt::c_void>,
    /// Incumbent native context address.
    pub context: Ptr<rt::c_void>,
    /// Native context address for embedder state
    pub embedder_context: Ptr<rt::c_void>,
    /// Current VM state.
    pub vm_state: StateTag,
    /// Current Embedder state
    pub embedder_state: EmbedderStateTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRange {
    pub start: Ptr<rt::c_void>,
    pub length_in_bytes: usize,
}

impl MemoryRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: Ptr::null(), length_in_bytes: 0 } }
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

/// Various helpers for skipping over V8 frames in a given stack.
///
/// The unwinder API is only supported on the x64, ARM64 and ARM32 architectures.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Unwinder {
    pub _empty: u8,
}
