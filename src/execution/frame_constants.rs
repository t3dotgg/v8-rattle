// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/frame-constants.h

use crate::src::common::globals::{kFPOnStackSize, kPCOnStackSize, kSystemPointerSize};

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
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonFrameConstants {
    pub _empty: u8,
}

impl CommonFrameConstants {
    pub const kCallerFPOffset: i32 = 0 * kSystemPointerSize;

    pub const kCallerPCOffset: i32 = Self::kCallerFPOffset + 1 * kFPOnStackSize;

    pub const kCallerSPOffset: i32 = Self::kCallerPCOffset + 1 * kPCOnStackSize;

    /// Fixed part of the frame consists of return address, caller fp,
    /// constant pool (if V8_EMBEDDED_CONSTANT_POOL_BOOL), context, and
    /// function. CommonFrame::IterateExpressions assumes that kLastObjectOffset
    /// is the last object pointer.
    pub const kFixedFrameSizeAboveFp: i32 = kPCOnStackSize + kFPOnStackSize;

    pub const kFixedSlotCountAboveFp: i32 = Self::kFixedFrameSizeAboveFp / kSystemPointerSize;

    pub const kCPSlotSize: i32 = 0;

    pub const kCPSlotCount: i32 = Self::kCPSlotSize / kSystemPointerSize;

    pub const kConstantPoolOffset: i32 = if Self::kCPSlotSize != 0 { -1 * kSystemPointerSize } else { 0 };

    pub const kContextOrFrameTypeSize: i32 = kSystemPointerSize;

    pub const kContextOrFrameTypeOffset: i32 = -(Self::kCPSlotSize + Self::kContextOrFrameTypeSize);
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
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StandardFrameConstants {
    pub _empty: u8,
}

impl StandardFrameConstants {
    pub const kFixedFrameSizeFromFp: i32 = 3 * kSystemPointerSize + CommonFrameConstants::kCPSlotSize;

    pub const kFixedFrameSize: i32 = CommonFrameConstants::kFixedFrameSizeAboveFp + Self::kFixedFrameSizeFromFp;

    pub const kFixedSlotCountFromFp: i32 = Self::kFixedFrameSizeFromFp / kSystemPointerSize;

    pub const kFixedSlotCount: i32 = Self::kFixedFrameSize / kSystemPointerSize;

    pub const kContextOffset: i32 = CommonFrameConstants::kContextOrFrameTypeOffset;

    pub const kFunctionOffset: i32 = -2 * kSystemPointerSize - CommonFrameConstants::kCPSlotSize;

    pub const kArgCOffset: i32 = -3 * kSystemPointerSize - CommonFrameConstants::kCPSlotSize;

    pub const kExpressionsOffset: i32 = -4 * kSystemPointerSize - CommonFrameConstants::kCPSlotSize;

    pub const kFirstPushedFrameValueOffset: i32 = Self::kExpressionsOffset;

    pub const kLastObjectOffset: i32 = Self::kContextOffset;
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
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedFrameConstants {
    pub _empty: u8,
}

impl TypedFrameConstants {
    /// FP-relative.
    pub const kFrameTypeSize: i32 = CommonFrameConstants::kContextOrFrameTypeSize;

    pub const kFrameTypeOffset: i32 = CommonFrameConstants::kContextOrFrameTypeOffset;

    pub const kFixedFrameSizeFromFp: i32 = CommonFrameConstants::kCPSlotSize + Self::kFrameTypeSize;

    pub const kFixedFrameSize: i32 = CommonFrameConstants::kFixedFrameSizeAboveFp + Self::kFixedFrameSizeFromFp;

    pub const kFixedSlotCount: i32 = Self::kFixedFrameSize / kSystemPointerSize;

    pub const kFirstPushedFrameValueOffset: i32 = -Self::kFixedFrameSizeFromFp - kSystemPointerSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinFrameConstants {
    pub _empty: u8,
}

impl BuiltinFrameConstants {
    /// FP-relative.
    pub const kFunctionOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;

    pub const kLengthOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 1 * kSystemPointerSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructFrameConstants {
    pub _empty: u8,
}

impl ConstructFrameConstants {
    /// FP-relative.
    pub const kContextOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;

    pub const kLengthOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 1 * kSystemPointerSize;

    pub const kConstructorOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 2 * kSystemPointerSize;

    pub const kFixedFrameSize: i32 = TypedFrameConstants::kFixedFrameSize + 5 * kSystemPointerSize;

    pub const kLastObjectOffset: i32 = Self::kContextOffset;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastConstructFrameConstants {
    pub _empty: u8,
}

impl FastConstructFrameConstants {
    /// FP-relative.
    pub const kContextOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;

    pub const kImplicitReceiverOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 1 * kSystemPointerSize;

    pub const kFixedFrameSize: i32 = TypedFrameConstants::kFixedFrameSize + 2 * kSystemPointerSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryFrameConstants {
    pub _empty: u8,
}

impl CWasmEntryFrameConstants {
    /// FP-relative:
    pub const kCEntryFPOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;

    pub const kFixedFrameSize: i32 = TypedFrameConstants::kFixedFrameSize + 1 * kSystemPointerSize;

    pub const kFixedSlotCount: i32 = Self::kFixedFrameSize / kSystemPointerSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFrameConstants {
    pub _empty: u8,
}

impl WasmFrameConstants {
    /// FP-relative.
    pub const kWasmInstanceDataOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;

    pub const kFixedFrameSize: i32 = TypedFrameConstants::kFixedFrameSize + 1 * kSystemPointerSize;

    pub const kFixedFrameSizeFromFp: i32 = TypedFrameConstants::kFixedFrameSizeFromFp + 1 * kSystemPointerSize;

    pub const kFixedSlotCount: i32 = Self::kFixedFrameSize / kSystemPointerSize;

    /// The WasmTrapHandlerLandingPad builtin gets called from the WebAssembly
    /// trap handler when an out-of-bounds memory access happened or when a null
    /// reference gets dereferenced. This builtin then fakes a call from the
    /// instruction that triggered the signal to the runtime. This is done by
    /// setting a return address and then jumping to a builtin which will call
    /// further to the runtime. As the return address we use the fault address +
    /// {kTrappingInstructionReturnAddressOffset}. Using the fault address itself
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
    pub const kTrappingInstructionReturnAddressOffset: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExitFrameConstants {
    pub _empty: u8,
}

impl WasmExitFrameConstants {
    /// FP-relative.
    pub const kCallingPCOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 1 * kSystemPointerSize;

    pub const kFixedFrameSize: i32 = TypedFrameConstants::kFixedFrameSize + 2 * kSystemPointerSize;

    pub const kFixedSlotCount: i32 = Self::kFixedFrameSize / kSystemPointerSize;
}

/// Fixed frame slots used by the js-to-wasm wrapper.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSToWasmWrapperFrameConstants {
    pub _empty: u8,
}
const _: () = assert!(
    JSToWasmWrapperFrameConstants::kWrapperBufferParamEnd + kSystemPointerSize as usize
        <= JSToWasmWrapperFrameConstants::kWrapperBufferSize as usize
);

impl JSToWasmWrapperFrameConstants {
    /// FP-relative.
    pub const kResultArrayParamOffset: i32 = 2 * kSystemPointerSize;

    /// A WasmTrustedInstanceData or WasmImportData depending on the callee.
    pub const kImplicitArgOffset: i32 = 3 * kSystemPointerSize;

    /// Contains RawPtr to stack-allocated buffer.
    pub const kWrapperBufferOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;

    /// Offsets into the wrapper buffer for values passed from Torque to the
    /// assembly builtin.
    pub const kWrapperBufferReturnCount: usize = 0;

    pub const kWrapperBufferRefReturnCount: usize = 4;

    pub const kWrapperBufferSigRepresentationArray: usize = 8;

    pub const kWrapperBufferStackReturnBufferSize: usize = 16;

    pub const kWrapperBufferCallTarget: usize = 24;

    pub const kWrapperBufferParamStart: usize = 32;

    pub const kWrapperBufferParamEnd: usize = 40;

    /// Offsets into the wrapper buffer for values passed from the assembly builtin
    /// to Torque.
    pub const kWrapperBufferStackReturnBufferStart: usize = 16;

    pub const kWrapperBufferFPReturnRegister1: usize = 24;

    pub const kWrapperBufferFPReturnRegister2: usize = 32;

    pub const kWrapperBufferGPReturnRegister1: usize = 40;

    pub const kWrapperBufferGPReturnRegister2: usize =
        Self::kWrapperBufferGPReturnRegister1 + kSystemPointerSize as usize;

    /// Size of the wrapper buffer
    pub const kWrapperBufferSize: i32 = (Self::kWrapperBufferGPReturnRegister2 as i32).wrapping_add(kSystemPointerSize);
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
    pub const kParentReturnAddressOffset: i32 = JSToWasmWrapperFrameConstants::kWrapperBufferOffset;

    /// This slot contains the number of slots at the top of the frame that need to
    /// be scanned by the GC.
    pub const kGCScanSlotCountOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 1 * kSystemPointerSize;

    /// Tagged pointer to WasmTrustedInstanceData or WasmImportData.
    pub const kImplicitArgOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 2 * kSystemPointerSize;

    /// Tagged pointer to a JS Array for result values.
    pub const kResultArrayOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 3 * kSystemPointerSize;

    pub const kLastSpillOffset: i32 = Self::kResultArrayOffset;

    pub const kNumSpillSlots: i32 = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJSWrapperConstants {
    pub _empty: u8,
}

impl WasmToJSWrapperConstants {
    /// FP-relative.
    pub const kSignatureOffset: usize = (2 * kSystemPointerSize) as usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinContinuationFrameConstants {
    pub _empty: u8,
}

impl BuiltinContinuationFrameConstants {
    /// FP-relative.
    pub const kFunctionOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;

    pub const kFrameSPtoFPDeltaAtDeoptimize: i32 =
        TypedFrameConstants::kFirstPushedFrameValueOffset - 1 * kSystemPointerSize;

    pub const kBuiltinContextOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 2 * kSystemPointerSize;

    /// The argument count is in the first allocatable register, stored below the
    /// fixed part of the frame and therefore is not part of the fixed frame size.
    pub const kArgCOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 4 * kSystemPointerSize;

    pub const kFixedFrameSize: i32 = TypedFrameConstants::kFixedFrameSize + 4 * kSystemPointerSize;

    pub const kFixedFrameSizeFromFp: i32 = TypedFrameConstants::kFixedFrameSizeFromFp + 4 * kSystemPointerSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitFrameConstants {
    pub _empty: u8,
}

impl ExitFrameConstants {
    /// FP-relative.
    pub const kSPOffset: i32 = TypedFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;

    pub const kFirstPushedFrameValueOffset: i32 =
        TypedFrameConstants::kFirstPushedFrameValueOffset - 1 * kSystemPointerSize;

    pub const kFixedFrameSize: i32 = TypedFrameConstants::kFixedFrameSize + 1 * kSystemPointerSize;

    pub const kFixedSlotCount: i32 = Self::kFixedFrameSize / kSystemPointerSize;

    /// FP-relative displacement of the caller's SP.  It points just
    /// below the saved PC.
    pub const kCallerSPDisplacement: i32 = CommonFrameConstants::kCallerSPOffset;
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
///  -2   |   extra arg 1   |                    k := kNumExtraArgs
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
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinExitFrameConstants {
    pub _empty: u8,
}

impl BuiltinExitFrameConstants {
    /// The following constants must be in sync with BuiltinArguments' extra
    /// arguments layout. This is guaraneed by static_asserts elsewhere.
    pub const kNewTargetIndex: i32 = 0;

    pub const kTargetIndex: i32 = 1;

    pub const kArgcIndex: i32 = 2;

    pub const kNumExtraArgs: i32 = 3;

    pub const kNumExtraArgsWithReceiver: i32 = Self::kNumExtraArgs + 1;

    /// BuiltinArguments' arguments_ array.
    pub const kArgumentsArrayOffset: i32 = CommonFrameConstants::kFixedFrameSizeAboveFp;

    pub const kTargetOffset: i32 = Self::kArgumentsArrayOffset + Self::kTargetIndex * kSystemPointerSize;

    pub const kNewTargetOffset: i32 = Self::kArgumentsArrayOffset + Self::kNewTargetIndex * kSystemPointerSize;

    pub const kArgcOffset: i32 = Self::kArgumentsArrayOffset + Self::kArgcIndex * kSystemPointerSize;

    /// JS arguments.
    pub const kReceiverOffset: i32 = Self::kArgumentsArrayOffset + Self::kNumExtraArgs * kSystemPointerSize;

    pub const kFirstArgumentOffset: i32 = Self::kReceiverOffset + kSystemPointerSize;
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
///  -2   |   FCI slot 1    |                  k := FCI::kApiArgsLength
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
/// 4+cp  | FCI::kArgcIndex |   ^                      Callee
///       |- - - - - - - - -|   |                   frame slots
///  ...  | C function args | Frame slots           (slot >= 0)
///       |- - - - - - - - -|   |                        |
///       |                 |   v                        |
///  -----+-----------------+----- <-- stack ptr -------------
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiCallbackExitFrameConstants {
    pub _empty: u8,
}
// Make sure there's no gap between ExitFrame and kArgcIndex slot.
const _: () =
    assert!(ExitFrameConstants::kSPOffset - kSystemPointerSize == ApiCallbackExitFrameConstants::kFCIArgcOffset);

impl ApiCallbackExitFrameConstants {
    // FP-relative.

    /// Offset of v8::FunctionCallbackInfo<T>::kArgcIndex slot.
    pub const kFCIArgcOffset: i32 = ExitFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;

    #[inline]
    pub unsafe fn getExtraSlotsCountFrom_ExitFrameConstants() -> i32 {
        Self::kFixedSlotCount - ExitFrameConstants::kFixedSlotCount
    }

    pub const kFirstPushedFrameValueOffset: i32 =
        ExitFrameConstants::kFirstPushedFrameValueOffset - 1 * kSystemPointerSize;

    pub const kFixedFrameSize: i32 = ExitFrameConstants::kFixedFrameSize + 1 * kSystemPointerSize;

    pub const kFixedSlotCount: i32 = Self::kFixedFrameSize / kSystemPointerSize;

    /// v8::FunctionCallbackInfo object starts at argc slot which must be
    /// right below the ExitFrame.
    pub const kFunctionCallbackInfoOffset: i32 = Self::kFCIArgcOffset;

    /// v8::FunctionCallbackInfo's Api arguments.
    pub const kApiArgsArrayOffset: i32 = CommonFrameConstants::kFixedFrameSizeAboveFp;

    pub const kFunctionCallbackInfoApiArgsLength: i32 = 4;

    /// The following constants must be in sync with v8::FunctionCallbackInfo's
    /// layout. This is guaraneed by static_asserts elsewhere.
    pub const kReturnValueOffset: i32 = Self::kApiArgsArrayOffset + 1 * kSystemPointerSize;

    pub const kContextOffset: i32 = Self::kApiArgsArrayOffset + 2 * kSystemPointerSize;

    pub const kTargetOffset: i32 = Self::kApiArgsArrayOffset + 3 * kSystemPointerSize;

    /// JS arguments.
    pub const kReceiverOffset: i32 = Self::kApiArgsArrayOffset + 4 * kSystemPointerSize;

    pub const kFirstJSArgumentOffset: i32 = Self::kReceiverOffset + kSystemPointerSize;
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
///  -2   |   FCI slot ...  |                  k := FCI::kApiArgsLength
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
/// 4+cp  | FCI::kArgcIndex |   ^                        |
///       |- - - - - - - - -|   |        <-- FCI object  |
/// 5+cp  | FCI::kNewTarget |   |                        |
///       |- - - - - - - - -|   |                        |
/// 6+cp  | padding (arm64) | Frame slots              Callee
///       |- - - - - - - - -|   |                   frame slots
///  ...  | C function args |   |                   (slot >= 0)
///       |- - - - - - - - -|   |                        |
///       |                 |   v                        |
///  -----+-----------------+----- <-- stack ptr -------------
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiConstructExitFrameConstants {
    pub _empty: u8,
}
// Make sure there's no gap between ApiCallbackExitFrame and kNewTargetIndex
// slot.
const _: () = assert!(
    ApiCallbackExitFrameConstants::kFCIArgcOffset - kSystemPointerSize
        == ApiConstructExitFrameConstants::kFCINewTargetOffset
);

impl ApiConstructExitFrameConstants {
    /// FP-relative.
    /// Offset of v8::FunctionCallbackInfo<T>::kNewTargetIndex slot.
    pub const kFCINewTargetOffset: i32 =
        ApiCallbackExitFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;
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
///  -2   |   PCI slot ...  |                  k := PCI::kApiArgsLength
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
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiAccessorExitFrameConstants {
    pub _empty: u8,
}
// Make sure there's no gap between ExitFrame and kPropertyKeyOffset slot.
const _: () =
    assert!(ExitFrameConstants::kSPOffset - kSystemPointerSize == ApiAccessorExitFrameConstants::kPropertyKeyOffset);

impl ApiAccessorExitFrameConstants {
    /// The following constants must be in sync with v8::PropertyCallbackInfo's
    /// layout. This is guaraneed by static_asserts elsewhere.
    pub const kPropertyCallbackInfoReturnValueIndex: i32 = 1;

    pub const kPropertyCallbackInfoHolderIndex: i32 = 3;

    /// The number of Api arguments pushed on top of PC for getter/setter
    /// callbacks.
    pub const kPropertyCallbackInfoGetterApiArgsLength: i32 = 4;

    pub const kPropertyCallbackInfoSetterApiArgsLength: i32 = 6;

    // FP-relative.

    /// Offset of v8::PropertyCallbackInfo<T>::kPropertyKeyIndex slot.
    pub const kPropertyKeyOffset: i32 = ExitFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;

    pub const kFixedFrameSize: i32 = ExitFrameConstants::kFixedFrameSize + 1 * kSystemPointerSize;

    pub const kFixedSlotCount: i32 = Self::kFixedFrameSize / kSystemPointerSize;

    /// v8::PropertyCallbackInfo object starts at property key slot which must be
    /// right below the ExitFrame.
    pub const kPropertyCallbackInfoOffset: i32 = Self::kPropertyKeyOffset;

    /// v8::PropertyCallbackInfo's Api arguments (mandatory + optional).
    pub const kArgsArrayOffset: i32 = CommonFrameConstants::kFixedFrameSizeAboveFp;

    pub const kReturnValueOffset: i32 =
        Self::kArgsArrayOffset + Self::kPropertyCallbackInfoReturnValueIndex * kSystemPointerSize;

    pub const kHolderOffset: i32 = Self::kArgsArrayOffset + Self::kPropertyCallbackInfoHolderIndex * kSystemPointerSize;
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
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnoptimizedFrameConstants {
    pub _empty: u8,
}

impl UnoptimizedFrameConstants {
    /// FP-relative.
    pub const kBytecodeArrayFromFp: i32 = StandardFrameConstants::kFirstPushedFrameValueOffset - 0 * kSystemPointerSize;

    pub const kBytecodeOffsetOrFeedbackCellFromFp: i32 =
        StandardFrameConstants::kFirstPushedFrameValueOffset - 1 * kSystemPointerSize;

    pub const kFeedbackVectorFromFp: i32 =
        StandardFrameConstants::kFirstPushedFrameValueOffset - 2 * kSystemPointerSize;

    pub const kExtraSlotCount: i32 = Self::kFixedSlotCount - StandardFrameConstants::kFixedSlotCount;

    pub const kFixedFrameSize: i32 = StandardFrameConstants::kFixedFrameSize + 3 * kSystemPointerSize;

    pub const kFixedFrameSizeFromFp: i32 = StandardFrameConstants::kFixedFrameSizeFromFp + 3 * kSystemPointerSize;

    pub const kFixedSlotCount: i32 = Self::kFixedFrameSize / kSystemPointerSize;

    pub const kFixedSlotCountFromFp: i32 = Self::kFixedFrameSizeFromFp / kSystemPointerSize;

    pub const kRegisterFileFromFp: i32 = -Self::kFixedFrameSizeFromFp - kSystemPointerSize;

    pub const kExpressionsOffset: i32 = Self::kRegisterFileFromFp;

    /// Expression index for {JavaScriptFrame::GetExpressionAddress}.
    pub const kBytecodeArrayExpressionIndex: i32 = -3;

    pub const kBytecodeOffsetOrFeedbackCellExpressionIndex: i32 = -2;

    pub const kRegisterFileExpressionIndex: i32 = 0;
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
    pub const kBytecodeOffsetExpressionIndex: i32 =
        UnoptimizedFrameConstants::kBytecodeOffsetOrFeedbackCellExpressionIndex;

    pub const kBytecodeOffsetFromFp: i32 = UnoptimizedFrameConstants::kBytecodeOffsetOrFeedbackCellFromFp;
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
    pub const kFeedbackCellFromFp: i32 = UnoptimizedFrameConstants::kBytecodeOffsetOrFeedbackCellFromFp;
}

#[inline]
pub unsafe fn FrameSlotToFPOffset(slot: i32) -> i32 {
    (CommonFrameConstants::kFixedSlotCountAboveFp - 1).wrapping_sub(slot).wrapping_mul(kSystemPointerSize)
}
