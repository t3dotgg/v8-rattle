// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/frame-constants.h

use crate::src::common::globals::{FP_ON_STACK_SIZE, PC_ON_STACK_SIZE, SYSTEM_POINTER_SIZE};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Every pointer in a frame has a slot id. On 32-bit platforms, doubles consume
/// two slots.
///
/// Stack slot indices >= 0 access the callee stack with slot 0 corresponding to
/// the callee's saved return address and 1 corresponding to the saved frame
/// pointer. Some frames have additional information stored in the fixed header,
/// for example JSFunctions store the function context and marker in the fixed
/// header, with slot index 2 corresponding to the current function context and 3
/// corresponding to the frame marker/JSFunction.
///
///  slot      JS frame
///       +-----------------+--------------------------------
///  -n-1 |   parameter n   |                            ^
///       |- - - - - - - - -|                            |
///  -n   |  parameter n-1  |                          Caller
///  ...  |       ...       |                       frame slots
///  -2   |   parameter 1   |                       (slot < 0)
///       |- - - - - - - - -|                            |
///  -1   |   parameter 0   |                            v
///  -----+-----------------+--------------------------------
///   0   |   return addr   |   ^                        ^
///       |- - - - - - - - -|   |                        |
///   1   | saved frame ptr | Fixed                      |
///       |- - - - - - - - -| Header <-- frame ptr       |
///   2   | [Constant Pool] |   |                        |
///       |- - - - - - - - -|   |                        |
/// 2+cp  |Context/Frm. Type|   v   if a constant pool   |
///       |-----------------+----    is used, cp = 1,    |
/// 3+cp  |                 |   ^   otherwise, cp = 0    |
///       |- - - - - - - - -|   |                        |
/// 4+cp  |                 |   |                      Callee
///       |- - - - - - - - -|   |                   frame slots
///  ...  |                 | Frame slots           (slot >= 0)
///       |- - - - - - - - -|   |                        |
///       |                 |   v                        |
///  -----+-----------------+----- <-- stack ptr -------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFrameConstants {
    pub _empty: u8,
}

impl CommonFrameConstants {
    pub const CALLER_FP_OFFSET: i32 = 0 * SYSTEM_POINTER_SIZE;

    pub const CALLER_PC_OFFSET: i32 = Self::CALLER_FP_OFFSET + 1 * FP_ON_STACK_SIZE;

    pub const CALLER_SP_OFFSET: i32 = Self::CALLER_PC_OFFSET + 1 * PC_ON_STACK_SIZE;

    /// Fixed part of the frame consists of return address, caller fp,
    /// constant pool (if V8_EMBEDDED_CONSTANT_POOL_BOOL), context, and
    /// function. CommonFrame::iterate_expressions assumes that LAST_OBJECT_OFFSET
    /// is the last object pointer.
    pub const FIXED_FRAME_SIZE_ABOVE_FP: i32 = PC_ON_STACK_SIZE + FP_ON_STACK_SIZE;

    pub const FIXED_SLOT_COUNT_ABOVE_FP: i32 = Self::FIXED_FRAME_SIZE_ABOVE_FP / SYSTEM_POINTER_SIZE;

    pub const CP_SLOT_SIZE: i32 = 0;

    pub const CP_SLOT_COUNT: i32 = Self::CP_SLOT_SIZE / SYSTEM_POINTER_SIZE;

    pub const CONSTANT_POOL_OFFSET: i32 = if Self::CP_SLOT_SIZE != 0 { -1 * SYSTEM_POINTER_SIZE } else { 0 };

    pub const CONTEXT_OR_FRAME_TYPE_SIZE: i32 = SYSTEM_POINTER_SIZE;

    pub const CONTEXT_OR_FRAME_TYPE_OFFSET: i32 = -(Self::CP_SLOT_SIZE + Self::CONTEXT_OR_FRAME_TYPE_SIZE);
}

/// StandardFrames are used for both unoptimized and optimized JavaScript
/// frames. They always have a context below the saved fp/constant
/// pool, below that the JSFunction of the executing function and below that an
/// integer (not a Smi) containing the actual number of arguments passed to the
/// JavaScript code.
///
///  slot      JS frame
///       +-----------------+--------------------------------
///  -n-1 |   parameter n   |                            ^
///       |- - - - - - - - -|                            |
///  -n   |  parameter n-1  |                          Caller
///  ...  |       ...       |                       frame slots
///  -2   |   parameter 1   |                       (slot < 0)
///       |- - - - - - - - -|                            |
///  -1   |   parameter 0   |                            v
///  -----+-----------------+--------------------------------
///   0   |   return addr   |   ^                        ^
///       |- - - - - - - - -|   |                        |
///   1   | saved frame ptr | Fixed                      |
///       |- - - - - - - - -| Header <-- frame ptr       |
///   2   | [Constant Pool] |   |                        |
///       |- - - - - - - - -|   |                        |
/// 2+cp  |     Context     |   |   if a constant pool   |
///       |- - - - - - - - -|   |    is used, cp = 1,    |
/// 3+cp  |    JSFunction   |   |   otherwise, cp = 0    |
///       |- - - - - - - - -|   |                        |
/// 4+cp  |      argc       |   v                        |
///       +-----------------+----                        |
/// 5+cp  |  expressions or |   ^                      Callee
///       |- - - - - - - - -|   |                   frame slots
///  ...  |  pushed values  | Frame slots           (slot >= 0)
///       |- - - - - - - - -|   |                        |
///       |                 |   v                        |
///  -----+-----------------+----- <-- stack ptr -------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StandardFrameConstants {
    pub _empty: u8,
}

impl StandardFrameConstants {
    pub const FIXED_FRAME_SIZE_FROM_FP: i32 = 3 * SYSTEM_POINTER_SIZE + CommonFrameConstants::CP_SLOT_SIZE;

    pub const FIXED_FRAME_SIZE: i32 = CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP + Self::FIXED_FRAME_SIZE_FROM_FP;

    pub const FIXED_SLOT_COUNT_FROM_FP: i32 = Self::FIXED_FRAME_SIZE_FROM_FP / SYSTEM_POINTER_SIZE;

    pub const FIXED_SLOT_COUNT: i32 = Self::FIXED_FRAME_SIZE / SYSTEM_POINTER_SIZE;

    pub const CONTEXT_OFFSET: i32 = CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET;

    pub const FUNCTION_OFFSET: i32 = -2 * SYSTEM_POINTER_SIZE - CommonFrameConstants::CP_SLOT_SIZE;

    pub const ARG_C_OFFSET: i32 = -3 * SYSTEM_POINTER_SIZE - CommonFrameConstants::CP_SLOT_SIZE;

    pub const EXPRESSIONS_OFFSET: i32 = -4 * SYSTEM_POINTER_SIZE - CommonFrameConstants::CP_SLOT_SIZE;

    pub const FIRST_PUSHED_FRAME_VALUE_OFFSET: i32 = Self::EXPRESSIONS_OFFSET;

    pub const LAST_OBJECT_OFFSET: i32 = Self::CONTEXT_OFFSET;
}

/// TypedFrames have a type maker value below the saved FP/constant pool to
/// distinguish them from StandardFrames, which have a context in that position
/// instead.
///
///  slot      JS frame
///       +-----------------+--------------------------------
///  -n-1 |   parameter n   |                            ^
///       |- - - - - - - - -|                            |
///  -n   |  parameter n-1  |                          Caller
///  ...  |       ...       |                       frame slots
///  -2   |   parameter 1   |                       (slot < 0)
///       |- - - - - - - - -|                            |
///  -1   |   parameter 0   |                            v
///  -----+-----------------+--------------------------------
///   0   |   return addr   |   ^                        ^
///       |- - - - - - - - -|   |                        |
///   1   | saved frame ptr | Fixed                      |
///       |- - - - - - - - -| Header <-- frame ptr       |
///   2   | [Constant Pool] |   |                        |
///       |- - - - - - - - -|   |                        |
/// 2+cp  |Frame Type Marker|   v   if a constant pool   |
///       |-----------------+----    is used, cp = 1,    |
/// 3+cp  |  pushed value 0 |   ^   otherwise, cp = 0    |
///       |- - - - - - - - -|   |                        |
/// 4+cp  |  pushed value 1 |   |                      Callee
///       |- - - - - - - - -|   |                   frame slots
///  ...  |                 | Frame slots           (slot >= 0)
///       |- - - - - - - - -|   |                        |
///       |                 |   v                        |
///  -----+-----------------+----- <-- stack ptr -------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFrameConstants {
    pub _empty: u8,
}

impl TypedFrameConstants {
    /// FP-relative.
    pub const FRAME_TYPE_SIZE: i32 = CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_SIZE;

    pub const FRAME_TYPE_OFFSET: i32 = CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET;

    pub const FIXED_FRAME_SIZE_FROM_FP: i32 = CommonFrameConstants::CP_SLOT_SIZE + Self::FRAME_TYPE_SIZE;

    pub const FIXED_FRAME_SIZE: i32 = CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP + Self::FIXED_FRAME_SIZE_FROM_FP;

    pub const FIXED_SLOT_COUNT: i32 = Self::FIXED_FRAME_SIZE / SYSTEM_POINTER_SIZE;

    pub const FIRST_PUSHED_FRAME_VALUE_OFFSET: i32 = -Self::FIXED_FRAME_SIZE_FROM_FP - SYSTEM_POINTER_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinFrameConstants {
    pub _empty: u8,
}

impl BuiltinFrameConstants {
    /// FP-relative.
    pub const FUNCTION_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;

    pub const LENGTH_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 1 * SYSTEM_POINTER_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructFrameConstants {
    pub _empty: u8,
}

impl ConstructFrameConstants {
    /// FP-relative.
    pub const CONTEXT_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;

    pub const LENGTH_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 1 * SYSTEM_POINTER_SIZE;

    pub const CONSTRUCTOR_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 2 * SYSTEM_POINTER_SIZE;

    pub const FIXED_FRAME_SIZE: i32 = TypedFrameConstants::FIXED_FRAME_SIZE + 5 * SYSTEM_POINTER_SIZE;

    pub const LAST_OBJECT_OFFSET: i32 = Self::CONTEXT_OFFSET;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastConstructFrameConstants {
    pub _empty: u8,
}

impl FastConstructFrameConstants {
    /// FP-relative.
    pub const CONTEXT_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;

    pub const IMPLICIT_RECEIVER_OFFSET: i32 =
        TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 1 * SYSTEM_POINTER_SIZE;

    pub const FIXED_FRAME_SIZE: i32 = TypedFrameConstants::FIXED_FRAME_SIZE + 2 * SYSTEM_POINTER_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryFrameConstants {
    pub _empty: u8,
}

impl CWasmEntryFrameConstants {
    /// FP-relative:
    pub const C_ENTRY_FP_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;

    pub const FIXED_FRAME_SIZE: i32 = TypedFrameConstants::FIXED_FRAME_SIZE + 1 * SYSTEM_POINTER_SIZE;

    pub const FIXED_SLOT_COUNT: i32 = Self::FIXED_FRAME_SIZE / SYSTEM_POINTER_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFrameConstants {
    pub _empty: u8,
}

impl WasmFrameConstants {
    /// FP-relative.
    pub const WASM_INSTANCE_DATA_OFFSET: i32 =
        TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;

    pub const FIXED_FRAME_SIZE: i32 = TypedFrameConstants::FIXED_FRAME_SIZE + 1 * SYSTEM_POINTER_SIZE;

    pub const FIXED_FRAME_SIZE_FROM_FP: i32 = TypedFrameConstants::FIXED_FRAME_SIZE_FROM_FP + 1 * SYSTEM_POINTER_SIZE;

    pub const FIXED_SLOT_COUNT: i32 = Self::FIXED_FRAME_SIZE / SYSTEM_POINTER_SIZE;

    /// The WasmTrapHandlerLandingPad builtin gets called from the WebAssembly
    /// trap handler when an out-of-bounds memory access happened or when a null
    /// reference gets dereferenced. This builtin then fakes a call from the
    /// instruction that triggered the signal to the runtime. This is done by
    /// setting a return address and then jumping to a builtin which will call
    /// further to the runtime. As the return address we use the fault address +
    /// {TRAPPING_INSTRUCTION_RETURN_ADDRESS_OFFSET}. Using the fault address itself
    /// would cause problems with safepoints and source positions.
    ///
    /// The problem with safepoints is that a safepoint has to be registered at the
    /// return address, and that at most one safepoint should be registered at a
    /// location. However, there could already be a safepoint registered at the
    /// fault address if the fault address is the return address of a call.
    ///
    /// The problem with source positions is that the stack trace code looks for
    /// the source position of a call before the return address. The source
    /// position of the faulty memory access, however, is recorded at the fault
    /// address. Therefore the stack trace code would not find the source position
    /// if we used the fault address as the return address.
    pub const TRAPPING_INSTRUCTION_RETURN_ADDRESS_OFFSET: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExitFrameConstants {
    pub _empty: u8,
}

impl WasmExitFrameConstants {
    /// FP-relative.
    pub const CALLING_PC_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 1 * SYSTEM_POINTER_SIZE;

    pub const FIXED_FRAME_SIZE: i32 = TypedFrameConstants::FIXED_FRAME_SIZE + 2 * SYSTEM_POINTER_SIZE;

    pub const FIXED_SLOT_COUNT: i32 = Self::FIXED_FRAME_SIZE / SYSTEM_POINTER_SIZE;
}

/// Fixed frame slots used by the js-to-wasm wrapper.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSToWasmWrapperFrameConstants {
    pub _empty: u8,
}
const _: () = assert!(
    JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_PARAM_END + SYSTEM_POINTER_SIZE as usize
        <= JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_SIZE as usize
);

impl JSToWasmWrapperFrameConstants {
    /// FP-relative.
    pub const RESULT_ARRAY_PARAM_OFFSET: i32 = 2 * SYSTEM_POINTER_SIZE;

    /// A WasmTrustedInstanceData or WasmImportData depending on the callee.
    pub const IMPLICIT_ARG_OFFSET: i32 = 3 * SYSTEM_POINTER_SIZE;

    /// Contains RawPtr to stack-allocated buffer.
    pub const WRAPPER_BUFFER_OFFSET: i32 =
        TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;

    /// Offsets into the wrapper buffer for values passed from Torque to the
    /// assembly builtin.
    pub const WRAPPER_BUFFER_RETURN_COUNT: usize = 0;

    pub const WRAPPER_BUFFER_REF_RETURN_COUNT: usize = 4;

    pub const WRAPPER_BUFFER_SIG_REPRESENTATION_ARRAY: usize = 8;

    pub const WRAPPER_BUFFER_STACK_RETURN_BUFFER_SIZE: usize = 16;

    pub const WRAPPER_BUFFER_CALL_TARGET: usize = 24;

    pub const WRAPPER_BUFFER_PARAM_START: usize = 32;

    pub const WRAPPER_BUFFER_PARAM_END: usize = 40;

    /// Offsets into the wrapper buffer for values passed from the assembly builtin
    /// to Torque.
    pub const WRAPPER_BUFFER_STACK_RETURN_BUFFER_START: usize = 16;

    pub const WRAPPER_BUFFER_FP_RETURN_REGISTER1: usize = 24;

    pub const WRAPPER_BUFFER_FP_RETURN_REGISTER2: usize = 32;

    pub const WRAPPER_BUFFER_GP_RETURN_REGISTER1: usize = 40;

    pub const WRAPPER_BUFFER_GP_RETURN_REGISTER2: usize =
        Self::WRAPPER_BUFFER_GP_RETURN_REGISTER1 + SYSTEM_POINTER_SIZE as usize;

    /// Size of the wrapper buffer
    pub const WRAPPER_BUFFER_SIZE: i32 =
        (Self::WRAPPER_BUFFER_GP_RETURN_REGISTER2 as i32).wrapping_add(SYSTEM_POINTER_SIZE);
}

/// Fixed frame slots used by the ReturnPromiseOnSuspendAsm wrapper
/// and the WasmResume wrapper.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmJspiFrameConstants {
    pub _empty: u8,
}

impl WasmJspiFrameConstants {
    ///  StackSwitching stack layout
    ///  ------+-----------------+----------------------
    ///        |  return addr    |
    ///    fp  |- - - - - - - - -|  -------------------|
    ///        |       fp        |                     |
    ///   fp-p |- - - - - - - - -|                     |
    ///        |  frame marker   |                     | no GC scan
    ///  fp-2p |- - - - - - - - -|                     |
    ///        |   scan_count    |                     |
    ///  fp-3p |- - - - - - - - -|  -------------------|
    ///        |  wasm_instance  |                     |
    ///  fp-4p |- - - - - - - - -|                     | fixed GC scan
    ///        |  result_array   |                     |
    ///  fp-5p |- - - - - - - - -|  -------------------|
    ///        |      ....       | <- spill_slot_limit |
    ///        |   spill slots   |                     | GC scan scan_count slots
    ///        |      ....       | <- spill_slot_base--|
    ///        |- - - - - - - - -|                     |
    /// After switching back to a parent stack, its wrapper buffer is no longer
    /// needed. Preserve the parent's return address in this untagged slot while
    /// fulfilling or rejecting the promise, which can reenter JSPI.
    pub const PARENT_RETURN_ADDRESS_OFFSET: i32 = JSToWasmWrapperFrameConstants::WRAPPER_BUFFER_OFFSET;

    /// This slot contains the number of slots at the top of the frame that need to
    /// be scanned by the GC.
    pub const GC_SCAN_SLOT_COUNT_OFFSET: i32 =
        TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 1 * SYSTEM_POINTER_SIZE;

    /// Tagged pointer to WasmTrustedInstanceData or WasmImportData.
    pub const IMPLICIT_ARG_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 2 * SYSTEM_POINTER_SIZE;

    /// Tagged pointer to a JS Array for result values.
    pub const RESULT_ARRAY_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 3 * SYSTEM_POINTER_SIZE;

    pub const LAST_SPILL_OFFSET: i32 = Self::RESULT_ARRAY_OFFSET;

    pub const NUM_SPILL_SLOTS: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJSWrapperConstants {
    pub _empty: u8,
}

impl WasmToJSWrapperConstants {
    /// FP-relative.
    pub const SIGNATURE_OFFSET: usize = (2 * SYSTEM_POINTER_SIZE) as usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinContinuationFrameConstants {
    pub _empty: u8,
}

impl BuiltinContinuationFrameConstants {
    /// FP-relative.
    pub const FUNCTION_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;

    pub const FRAME_S_PTO_FP_DELTA_AT_DEOPTIMIZE: i32 =
        TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 1 * SYSTEM_POINTER_SIZE;

    pub const BUILTIN_CONTEXT_OFFSET: i32 =
        TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 2 * SYSTEM_POINTER_SIZE;

    /// The argument count is in the first allocatable register, stored below the
    /// fixed part of the frame and therefore is not part of the fixed frame size.
    pub const ARG_C_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 4 * SYSTEM_POINTER_SIZE;

    pub const FIXED_FRAME_SIZE: i32 = TypedFrameConstants::FIXED_FRAME_SIZE + 4 * SYSTEM_POINTER_SIZE;

    pub const FIXED_FRAME_SIZE_FROM_FP: i32 = TypedFrameConstants::FIXED_FRAME_SIZE_FROM_FP + 4 * SYSTEM_POINTER_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitFrameConstants {
    pub _empty: u8,
}

impl ExitFrameConstants {
    /// FP-relative.
    pub const SP_OFFSET: i32 = TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;

    pub const FIRST_PUSHED_FRAME_VALUE_OFFSET: i32 =
        TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 1 * SYSTEM_POINTER_SIZE;

    pub const FIXED_FRAME_SIZE: i32 = TypedFrameConstants::FIXED_FRAME_SIZE + 1 * SYSTEM_POINTER_SIZE;

    pub const FIXED_SLOT_COUNT: i32 = Self::FIXED_FRAME_SIZE / SYSTEM_POINTER_SIZE;

    /// FP-relative displacement of the caller's SP.  It points just
    /// below the saved PC.
    pub const CALLER_SP_DISPLACEMENT: i32 = CommonFrameConstants::CALLER_SP_OFFSET;
}

/// Behaves like an exit frame but with extra arguments (target, new target and
/// JS arguments count), followed by JS arguments passed to the JS function
/// (receiver and etc.).
///
///  slot      JS frame
///       +-----------------+--------------------------------
/// -n-1-k|   parameter n   |                            ^
///       |- - - - - - - - -|                            |
///  -n-k |  parameter n-1  |                          Caller
///  ...  |       ...       |                       frame slots
///  -2-k |   parameter 1   |                       (slot < 0)
///       |- - - - - - - - -|                            |
///  -1-k |    receiver     |                            v
///  -----+-----------------+--------------------------------
///  -k   |  extra arg k-1  |                            ^
///       |- - - - - - - - -|                            |
///  -k+1 |  extra arg k-2  |                  Extra arguments passed
///  ...  |       ...       |                      to CPP builtin
///  -2   |   extra arg 1   |                    k := NUM_EXTRA_ARGS
///       |- - - - - - - - -|                            |
///  -1   |   extra arg 0   |                            v
///  -----+-----------------+--------------------------------
///   0   |   return addr   |   ^                        ^
///       |- - - - - - - - -|   |                        |
///   1   | saved frame ptr | ExitFrame                  |
///       |- - - - - - - - -| Header     <-- frame ptr   |
///   2   | [Constant Pool] |   |                        |
///       |- - - - - - - - -|   |                        |
/// 2+cp  |Frame Type Marker|   |   if a constant pool   |
///       |- - - - - - - - -|   |    is used, cp = 1,    |
/// 3+cp  |    caller SP    |   v   otherwise, cp = 0    |
///       |-----------------+----                        |
/// 4+cp  |       ...       |   ^                      Callee
///       |- - - - - - - - -|   |                   frame slots
///  ...  | C function args | Frame slots           (slot >= 0)
///       |- - - - - - - - -|   |                        |
///       |                 |   v                        |
///  -----+-----------------+----- <-- stack ptr -------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinExitFrameConstants {
    pub _empty: u8,
}

impl BuiltinExitFrameConstants {
    /// The following constants must be in sync with BuiltinArguments' extra
    /// arguments layout. This is guaraneed by static_asserts elsewhere.
    pub const NEW_TARGET_INDEX: i32 = 0;

    pub const TARGET_INDEX: i32 = 1;

    pub const ARGC_INDEX: i32 = 2;

    pub const NUM_EXTRA_ARGS: i32 = 3;

    pub const NUM_EXTRA_ARGS_WITH_RECEIVER: i32 = Self::NUM_EXTRA_ARGS + 1;

    /// BuiltinArguments' arguments array.
    pub const ARGUMENTS_ARRAY_OFFSET: i32 = CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP;

    pub const TARGET_OFFSET: i32 = Self::ARGUMENTS_ARRAY_OFFSET + Self::TARGET_INDEX * SYSTEM_POINTER_SIZE;

    pub const NEW_TARGET_OFFSET: i32 = Self::ARGUMENTS_ARRAY_OFFSET + Self::NEW_TARGET_INDEX * SYSTEM_POINTER_SIZE;

    pub const ARGC_OFFSET: i32 = Self::ARGUMENTS_ARRAY_OFFSET + Self::ARGC_INDEX * SYSTEM_POINTER_SIZE;

    /// JS arguments.
    pub const RECEIVER_OFFSET: i32 = Self::ARGUMENTS_ARRAY_OFFSET + Self::NUM_EXTRA_ARGS * SYSTEM_POINTER_SIZE;

    pub const FIRST_ARGUMENT_OFFSET: i32 = Self::RECEIVER_OFFSET + SYSTEM_POINTER_SIZE;
}

/// Behaves like an exit frame but with v8::FunctionCallbackInfo's implicit
/// arguments (FCI), followed by JS arguments passed to the JS function
/// (receiver and etc.).
///
///  slot      JS frame
///       +-----------------+--------------------------------
/// -n-1-k|   parameter n   |                            ^
///       |- - - - - - - - -|                            |
///  -n-k |  parameter n-1  |                          Caller
///  ...  |       ...       |                       frame slots
///  -2-k |   parameter 1   |                       (slot < 0)
///       |- - - - - - - - -|                            |
///  -1-k |    receiver     |                            v
///  -----+-----------------+--------------------------------
///  -k   |   FCI slot k-1  |                            ^
///       |- - - - - - - - -|                            |
///  -k+1 |   FCI slot k-2  |                 v8::FunctionCallbackInfo's
///  ...  |       ...       |                    Api arguments block
///  -2   |   FCI slot 1    |                  k := FCI::API_ARGS_LENGTH
///       |- - - - - - - - -|                            |
///  -1   |   FCI slot 0    |                            v
///  -----+-----------------+--------------------------------
///   0   |   return addr   |   ^                        ^
///       |- - - - - - - - -|   |                        |
///   1   | saved frame ptr | ExitFrame                  |
///       |- - - - - - - - -| Header     <-- frame ptr   |
///   2   | [Constant Pool] |   |                        |
///       |- - - - - - - - -|   |                        |
/// 2+cp  |Frame Type Marker|   |   if a constant pool   |
///       |- - - - - - - - -|   |    is used, cp = 1,    |
/// 3+cp  |    caller SP    |   v   otherwise, cp = 0    |
///       |-----------------+----                        |
/// 4+cp  | FCI::ARGC_INDEX |   ^                      Callee
///       |- - - - - - - - -|   |                   frame slots
///  ...  | C function args | Frame slots           (slot >= 0)
///       |- - - - - - - - -|   |                        |
///       |                 |   v                        |
///  -----+-----------------+----- <-- stack ptr -------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiCallbackExitFrameConstants {
    pub _empty: u8,
}
// Make sure there's no gap between ExitFrame and ARGC_INDEX slot.
const _: () =
    assert!(ExitFrameConstants::SP_OFFSET - SYSTEM_POINTER_SIZE == ApiCallbackExitFrameConstants::FCI_ARGC_OFFSET);

impl ApiCallbackExitFrameConstants {
    // FP-relative.

    /// Offset of v8::FunctionCallbackInfo<T>::ARGC_INDEX slot.
    pub const FCI_ARGC_OFFSET: i32 = ExitFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;

    #[inline]
    pub unsafe fn get_extra_slots_count_from() -> i32 { Self::FIXED_SLOT_COUNT - ExitFrameConstants::FIXED_SLOT_COUNT }

    pub const FIRST_PUSHED_FRAME_VALUE_OFFSET: i32 =
        ExitFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 1 * SYSTEM_POINTER_SIZE;

    pub const FIXED_FRAME_SIZE: i32 = ExitFrameConstants::FIXED_FRAME_SIZE + 1 * SYSTEM_POINTER_SIZE;

    pub const FIXED_SLOT_COUNT: i32 = Self::FIXED_FRAME_SIZE / SYSTEM_POINTER_SIZE;

    /// v8::FunctionCallbackInfo object starts at argc slot which must be
    /// right below the ExitFrame.
    pub const FUNCTION_CALLBACK_INFO_OFFSET: i32 = Self::FCI_ARGC_OFFSET;

    /// v8::FunctionCallbackInfo's Api arguments.
    pub const API_ARGS_ARRAY_OFFSET: i32 = CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP;

    pub const FUNCTION_CALLBACK_INFO_API_ARGS_LENGTH: i32 = 4;

    /// The following constants must be in sync with v8::FunctionCallbackInfo's
    /// layout. This is guaraneed by static_asserts elsewhere.
    pub const RETURN_VALUE_OFFSET: i32 = Self::API_ARGS_ARRAY_OFFSET + 1 * SYSTEM_POINTER_SIZE;

    pub const CONTEXT_OFFSET: i32 = Self::API_ARGS_ARRAY_OFFSET + 2 * SYSTEM_POINTER_SIZE;

    pub const TARGET_OFFSET: i32 = Self::API_ARGS_ARRAY_OFFSET + 3 * SYSTEM_POINTER_SIZE;

    /// JS arguments.
    pub const RECEIVER_OFFSET: i32 = Self::API_ARGS_ARRAY_OFFSET + 4 * SYSTEM_POINTER_SIZE;

    pub const FIRST_JS_ARGUMENT_OFFSET: i32 = Self::RECEIVER_OFFSET + SYSTEM_POINTER_SIZE;
}

/// This frame has almost the same layout as ApiCallbackExitFrameConstants with
/// the only difference that this frame also has a "new.target" slot located
/// in the frame.
///
///  slot      JS frame
///       +-----------------+--------------------------------
/// -n-1-k|   parameter n   |                            ^
///       |- - - - - - - - -|                            |
///  -n-k |  parameter n-1  |                          Caller
///  ...  |       ...       |                       frame slots
///  -2-k |   parameter 1   |                       (slot < 0)
///       |- - - - - - - - -|                            |
///  -1-k |    receiver     |                            v
///  -----+-----------------+--------------------------------
///  -k   |   FCI slot ...  |                            ^
///       |- - - - - - - - -|                            |
///  -k+1 |   FCI slot ...  |                 v8::FunctionCallbackInfo's
///  ...  |       ...       |                    Api arguments block
///  -2   |   FCI slot ...  |                  k := FCI::API_ARGS_LENGTH
///       |- - - - - - - - -|                            |
///  -1   |   FCI slot ...  |                            v
///  -----+-----------------+--------------------------------
///   0   |   return addr   |   ^                        ^
///       |- - - - - - - - -|   |                        |
///   1   | saved frame ptr | ExitFrame                  |
///       |- - - - - - - - -| Header     <-- frame ptr   |
///   2   | [Constant Pool] |   |                        |
///       |- - - - - - - - -|   |                        |
/// 2+cp  |Frame Type Marker|   |   if a constant pool   |
///       |- - - - - - - - -|   |    is used, cp = 1,    |
/// 3+cp  |    caller SP    |   v   otherwise, cp = 0    |
///       |-----------------+----                        |
/// 4+cp  | FCI::ARGC_INDEX |   ^                        |
///       |- - - - - - - - -|   |        <-- FCI object  |
/// 5+cp  | FCI::NewTarget |   |                        |
///       |- - - - - - - - -|   |                        |
/// 6+cp  | padding (arm64) | Frame slots              Callee
///       |- - - - - - - - -|   |                   frame slots
///  ...  | C function args |   |                   (slot >= 0)
///       |- - - - - - - - -|   |                        |
///       |                 |   v                        |
///  -----+-----------------+----- <-- stack ptr -------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiConstructExitFrameConstants {
    pub _empty: u8,
}
// Make sure there's no gap between ApiCallbackExitFrame and NEW_TARGET_INDEX
// slot.
const _: () = assert!(
    ApiCallbackExitFrameConstants::FCI_ARGC_OFFSET - SYSTEM_POINTER_SIZE
        == ApiConstructExitFrameConstants::FCI_NEW_TARGET_OFFSET
);

impl ApiConstructExitFrameConstants {
    /// FP-relative.
    /// Offset of v8::FunctionCallbackInfo<T>::NEW_TARGET_INDEX slot.
    pub const FCI_NEW_TARGET_OFFSET: i32 =
        ApiCallbackExitFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;
}

/// Behaves like an exit frame but with v8::PropertyCallbackInfo's (PCI)
/// fields allocated in GC-ed area of the exit frame, followed by zero or
/// more parameters (required by some callback kinds).
///
///  slot      JS frame
///       +-----------------+--------------------------------
/// -n-1-k|   parameter n   |                            ^
///       |- - - - - - - - -|                            |
///  -n-k |  parameter n-1  |                          Caller
///  ...  |       ...       |                       frame slots
///  -2-k |   parameter 1   |                       (slot < 0)
///       |- - - - - - - - -|                            |
///  -1-k |   parameter 0   |                            v
///  -----+-----------------+--------------------------------
///  -k   |   PCI slot ...  |                            ^
///       |- - - - - - - - -|                            |
///  -k+1 |   PCI slot ...  |                 v8::PropertyCallbackInfo's
///  ...  |       ...       |                       PCI::args[k]
///  -2   |   PCI slot ...  |                  k := PCI::API_ARGS_LENGTH
///       |- - - - - - - - -|                            |
///  -1   |   PCI slot ...  |                            v
///  -----+-----------------+--------------------------------
///   0   |   return addr   |   ^                        ^
///       |- - - - - - - - -|   |                        |
///   1   | saved frame ptr | ExitFrame                  |
///       |- - - - - - - - -| Header     <-- frame ptr   |
///   2   | [Constant Pool] |   |                        |
///       |- - - - - - - - -|   |                        |
/// 2+cp  |Frame Type Marker|   |   if a constant pool   |
///       |- - - - - - - - -|   |    is used, cp = 1,    |
/// 3+cp  |    caller SP    |   v   otherwise, cp = 0    |
///       |-----------------+----                        |
/// 4+cp  | PCI::kPKeyIndex |   ^                        |
///       |- - - - - - - - -|   |        <-- PCI object  |
///  ...  | C function args | Frame slots              Callee
///       |- - - - - - - - -|   |                   frame slots
///       |                 |   |                   (slot >= 0)
///       |                 |   v                        |
///  -----+-----------------+----- <-- stack ptr -------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiAccessorExitFrameConstants {
    pub _empty: u8,
}
// Make sure there's no gap between ExitFrame and PROPERTY_KEY_OFFSET slot.
const _: () =
    assert!(ExitFrameConstants::SP_OFFSET - SYSTEM_POINTER_SIZE == ApiAccessorExitFrameConstants::PROPERTY_KEY_OFFSET);

impl ApiAccessorExitFrameConstants {
    /// The following constants must be in sync with v8::PropertyCallbackInfo's
    /// layout. This is guaraneed by static_asserts elsewhere.
    pub const PROPERTY_CALLBACK_INFO_RETURN_VALUE_INDEX: i32 = 1;

    pub const PROPERTY_CALLBACK_INFO_HOLDER_INDEX: i32 = 3;

    /// The number of Api arguments pushed on top of PC for getter/setter
    /// callbacks.
    pub const PROPERTY_CALLBACK_INFO_GETTER_API_ARGS_LENGTH: i32 = 4;

    pub const PROPERTY_CALLBACK_INFO_SETTER_API_ARGS_LENGTH: i32 = 6;

    // FP-relative.

    /// Offset of v8::PropertyCallbackInfo<T>::PROPERTY_KEY_INDEX slot.
    pub const PROPERTY_KEY_OFFSET: i32 = ExitFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;

    pub const FIXED_FRAME_SIZE: i32 = ExitFrameConstants::FIXED_FRAME_SIZE + 1 * SYSTEM_POINTER_SIZE;

    pub const FIXED_SLOT_COUNT: i32 = Self::FIXED_FRAME_SIZE / SYSTEM_POINTER_SIZE;

    /// v8::PropertyCallbackInfo object starts at property key slot which must be
    /// right below the ExitFrame.
    pub const PROPERTY_CALLBACK_INFO_OFFSET: i32 = Self::PROPERTY_KEY_OFFSET;

    /// v8::PropertyCallbackInfo's Api arguments (mandatory + optional).
    pub const ARGS_ARRAY_OFFSET: i32 = CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP;

    pub const RETURN_VALUE_OFFSET: i32 =
        Self::ARGS_ARRAY_OFFSET + Self::PROPERTY_CALLBACK_INFO_RETURN_VALUE_INDEX * SYSTEM_POINTER_SIZE;

    pub const HOLDER_OFFSET: i32 =
        Self::ARGS_ARRAY_OFFSET + Self::PROPERTY_CALLBACK_INFO_HOLDER_INDEX * SYSTEM_POINTER_SIZE;
}

/// Unoptimized frames are used for interpreted and baseline-compiled JavaScript
/// frames. They are a "standard" frame, with an additional fixed header for the
/// BytecodeArray, bytecode offset (if running interpreted), feedback vector (if
/// running baseline code), and then the interpreter register file.
///
///  slot      JS frame
///       +-----------------+--------------------------------
///  -n-1 |   parameter n   |                            ^
///       |- - - - - - - - -|                            |
///  -n   |  parameter n-1  |                          Caller
///  ...  |       ...       |                       frame slots
///  -2   |   parameter 1   |                       (slot < 0)
///       |- - - - - - - - -|                            |
///  -1   |   parameter 0   |                            v
///  -----+-----------------+--------------------------------
///   0   |   return addr   |   ^                        ^
///       |- - - - - - - - -|   |                        |
///   1   | saved frame ptr | Fixed                      |
///       |- - - - - - - - -| Header <-- frame ptr       |
///   2   | [Constant Pool] |   |                        |
///       |- - - - - - - - -|   |                        |
/// 2+cp  |     Context     |   |   if a constant pool   |
///       |- - - - - - - - -|   |    is used, cp = 1,    |
/// 3+cp  |    JSFunction   |   |   otherwise, cp = 0    |
///       |- - - - - - - - -|   |                        |
/// 4+cp  |      argc       |   v                        |
///       +-----------------+----                        |
/// 5+cp  |  BytecodeArray  |   ^                        |
///       |- - - - - - - - -|   |                        |
/// 6+cp  |  offset / cell  | Unoptimized code header    |
///       |- - - - - - - - -|   |                        |
/// 7+cp  |      FBV        |   v                        |
///       +-----------------+----                        |
/// 8+cp  |   register 0    |   ^                     Callee
///       |- - - - - - - - -|   |                   frame slots
/// 9+cp  |   register 1    | Register file         (slot >= 0)
///  ...  |       ...       |   |                        |
///       |  register n-1   |   |                        |
///       |- - - - - - - - -|   |                        |
/// 9+cp+n|   register n    |   v                        v
///  -----+-----------------+----- <-- stack ptr -------------
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedFrameConstants {
    pub _empty: u8,
}

impl UnoptimizedFrameConstants {
    /// FP-relative.
    pub const BYTECODE_ARRAY_FROM_FP: i32 =
        StandardFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 0 * SYSTEM_POINTER_SIZE;

    pub const BYTECODE_OFFSET_OR_FEEDBACK_CELL_FROM_FP: i32 =
        StandardFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 1 * SYSTEM_POINTER_SIZE;

    pub const FEEDBACK_VECTOR_FROM_FP: i32 =
        StandardFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET - 2 * SYSTEM_POINTER_SIZE;

    pub const EXTRA_SLOT_COUNT: i32 = Self::FIXED_SLOT_COUNT - StandardFrameConstants::FIXED_SLOT_COUNT;

    pub const FIXED_FRAME_SIZE: i32 = StandardFrameConstants::FIXED_FRAME_SIZE + 3 * SYSTEM_POINTER_SIZE;

    pub const FIXED_FRAME_SIZE_FROM_FP: i32 =
        StandardFrameConstants::FIXED_FRAME_SIZE_FROM_FP + 3 * SYSTEM_POINTER_SIZE;

    pub const FIXED_SLOT_COUNT: i32 = Self::FIXED_FRAME_SIZE / SYSTEM_POINTER_SIZE;

    pub const FIXED_SLOT_COUNT_FROM_FP: i32 = Self::FIXED_FRAME_SIZE_FROM_FP / SYSTEM_POINTER_SIZE;

    pub const FIRST_PARAM_FROM_FP: i32 = CommonFrameConstants::CALLER_SP_OFFSET;

    pub const REGISTER_FILE_FROM_FP: i32 = -Self::FIXED_FRAME_SIZE_FROM_FP - SYSTEM_POINTER_SIZE;

    pub const EXPRESSIONS_OFFSET: i32 = Self::REGISTER_FILE_FROM_FP;

    /// Expression index for {JavaScriptFrame::get_expression_address}.
    pub const BYTECODE_ARRAY_EXPRESSION_INDEX: i32 = -3;

    pub const BYTECODE_OFFSET_OR_FEEDBACK_CELL_EXPRESSION_INDEX: i32 = -2;

    pub const REGISTER_FILE_EXPRESSION_INDEX: i32 = 0;
}

/// Interpreter frames are unoptimized frames that are being executed by the
/// interpreter. In this case, the "offset or cell" slot contains the bytecode
/// offset of the currently executing bytecode.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterFrameConstants {
    pub _empty: u8,
}

impl InterpreterFrameConstants {
    pub const BYTECODE_OFFSET_EXPRESSION_INDEX: i32 =
        UnoptimizedFrameConstants::BYTECODE_OFFSET_OR_FEEDBACK_CELL_EXPRESSION_INDEX;

    pub const BYTECODE_OFFSET_FROM_FP: i32 = UnoptimizedFrameConstants::BYTECODE_OFFSET_OR_FEEDBACK_CELL_FROM_FP;
}

/// Sparkplug frames are unoptimized frames that are being executed by
/// sparkplug-compiled baseline code. base. In this case, the "offset or cell"
/// slot contains the closure feedback cell.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineFrameConstants {
    pub _empty: u8,
}

impl BaselineFrameConstants {
    pub const FEEDBACK_CELL_FROM_FP: i32 = UnoptimizedFrameConstants::BYTECODE_OFFSET_OR_FEEDBACK_CELL_FROM_FP;
}

#[inline]
pub unsafe fn frame_slot_to_fp_offset(slot: i32) -> i32 {
    (CommonFrameConstants::FIXED_SLOT_COUNT_ABOVE_FP - 1).wrapping_sub(slot).wrapping_mul(SYSTEM_POINTER_SIZE)
}
