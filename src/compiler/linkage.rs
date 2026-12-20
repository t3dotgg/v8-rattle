// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/linkage.cc, src/compiler/linkage.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_MachineType;
use crate::opaque::LazyDeoptOnThrowTag;
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5, base_op_and_T_T_4be21};
use crate::src::base::logging::{CmpLTImpl_i32_i32, CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::interface_descriptors::{CallInterfaceDescriptor, stack_argument_order};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{IsFloatingPoint, MachineType, machine_representation};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register::AddArgumentPaddingSlots;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{Signature, SignatureBuilder_8166};
use crate::src::codegen::x64::register_x64::{
    Register, XMMRegister, kContextRegister, kJSFunctionRegister, kJavaScriptCallArgCountRegister,
    kJavaScriptCallDispatchHandleRegister, kJavaScriptCallNewTargetRegister, kReturnRegister0, kReturnRegister1,
    kReturnRegister2, kRuntimeCallArgCountRegister, kRuntimeCallFunctionRegister, kWasmImplicitArgRegister,
};
use crate::src::common::globals::{
    StubCallMode, kDontAdaptArgumentsSentinel, kInvalidWasmSignatureHash, kJSCallClosureParameterIndex, kMaxInt,
    stub_call_mode,
};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::wasm_compiler_definitions::BuildLocations_MachineType;
use crate::src::execution::encoded_c_signature::EncodedCSignature;
use crate::src::execution::frame_constants::{
    CWasmEntryFrameConstants, CommonFrameConstants, StandardFrameConstants, TypedFrameConstants,
    WasmExitFrameConstants, WasmFrameConstants,
};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::sandbox::code_entrypoint_tag::{
    CodeEntrypointTag, kBytecodeHandlerEntrypointTag, kCEntryEntrypointTag, kCodeEntrypointTagShift,
    kInvalidEntrypointTag, kJSEntrypointTag,
};
use crate::src::zone::zone::Zone;

/// Offsets from callee to caller frame, in slots.
pub const kFirstCallerSlotOffset: i32 = 1;

pub const kNoCallerSlotOffset: i32 = 0;

#[inline]
pub unsafe fn regloc(reg: Register, type_: MachineType) -> LinkageLocation {
    LinkageLocation::ForRegister(reg.base.code() as i32, type_)
}

#[inline]
pub unsafe fn regloc_XMMRegister(reg: XMMRegister, type_: MachineType) -> LinkageLocation {
    LinkageLocation::ForRegister(reg.base.code() as i32, type_)
}

pub unsafe fn op_shl(os: *mut ostream, k: *const CallDescriptor_Kind) -> *mut ostream {
    match *k {
        CallDescriptor::kCallCodeObject => {
            op_shl_char_traits_i8_i8_ptr(os, c"Code".as_ptr());
        }
        CallDescriptor::kCallJSFunction => {
            op_shl_char_traits_i8_i8_ptr(os, c"JS".as_ptr());
        }
        CallDescriptor::kCallAddress => {
            op_shl_char_traits_i8_i8_ptr(os, c"Addr".as_ptr());
        }
        CallDescriptor::kCallWasmCapiFunction => {
            op_shl_char_traits_i8_i8_ptr(os, c"WasmExit".as_ptr());
        }
        CallDescriptor::kCallWasmFunction => {
            op_shl_char_traits_i8_i8_ptr(os, c"WasmFunction".as_ptr());
        }
        CallDescriptor::kCallWasmFunctionIndirect => {
            op_shl_char_traits_i8_i8_ptr(os, c"WasmFunctionIndirect".as_ptr());
        }
        CallDescriptor::kCallWasmImportWrapper => {
            op_shl_char_traits_i8_i8_ptr(os, c"WasmImportWrapper".as_ptr());
        }
        CallDescriptor::kResumeWasmContinuation => {
            op_shl_char_traits_i8_i8_ptr(os, c"WasmResumeContinuation".as_ptr());
        }
        CallDescriptor::kCallBuiltinPointer => {
            op_shl_char_traits_i8_i8_ptr(os, c"BuiltinPointer".as_ptr());
        }
        _ => {}
    }
    os
}

pub unsafe fn op_shl_CallDescriptor_ref(os: *mut ostream, d: *const CallDescriptor) -> *mut ostream {
    // TODO(svenpanne) Output properties etc. and be less cryptic.
    ostream::op_shl_usize(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl(os, &CallDescriptor::kind(d)),
                                            c":".as_ptr(),
                                        ),
                                        CallDescriptor::debug_name(d),
                                    ),
                                    c":r".as_ptr(),
                                ),
                                CallDescriptor::ReturnCount(d),
                            ),
                            c"s".as_ptr(),
                        ),
                        CallDescriptor::ParameterSlotCount(d),
                    ),
                    c"i".as_ptr(),
                ),
                CallDescriptor::InputCount(d),
            ),
            c"f".as_ptr(),
        ),
        CallDescriptor::FrameStateCount(d),
    )
}

impl CallDescriptor {
    pub unsafe fn GetMachineSignature(this: *const Self, zone: *mut Zone) -> *mut Signature<MachineType> {
        let param_count = Self::ParameterCount(this);
        let return_count = Self::ReturnCount(this);
        let types = Zone::AllocateArray::<MachineType>(zone, param_count.wrapping_add(return_count));
        let mut current: i32 = 0;
        for i in 0..return_count {
            *types.offset(current as isize) = Self::GetReturnType(this, i);
            current = current.wrapping_add(1);
        }
        for i in 0..param_count {
            *types.offset(current as isize) = Self::GetParameterType(this, i);
            current = current.wrapping_add(1);
        }
        Zone::internal_New_T_102_41a51::<Signature<MachineType>>(
            zone,
            Signature::<MachineType>::new(return_count, param_count, types),
        )
    }

    /// Difference between the number of parameter slots of *this* and
    /// *tail_caller* (callee minus caller).
    pub unsafe fn GetStackParameterDelta(this: *const Self, tail_caller: *const Self) -> i32 {
        // In the IsTailCallForTierUp case, the callee has
        // identical linkage and runtime arguments to the caller, thus the stack
        // parameter delta is 0. We don't explicitly pass the runtime arguments as
        // inputs to the TailCall node, since they already exist on the stack.
        if Self::IsTailCallForTierUp(this) {
            return 0;
        }
        // Add padding if necessary before computing the stack parameter delta.
        let callee_slots_above_sp = AddArgumentPaddingSlots(Self::GetOffsetToReturns(this));
        let tail_caller_slots_above_sp = AddArgumentPaddingSlots(Self::GetOffsetToReturns(tail_caller));
        let stack_param_delta = callee_slots_above_sp.wrapping_sub(tail_caller_slots_above_sp);
        stack_param_delta
    }

    /// Returns the offset to the area below the parameter slots on the stack,
    /// relative to callee slot 0, the return address. If there are no parameter
    /// slots, returns +1.
    pub unsafe fn GetOffsetToFirstUnusedStackSlot(this: *const Self) -> i32 {
        let mut offset = kFirstCallerSlotOffset;
        let mut i: usize = 0;
        while i < Self::InputCount(this) {
            let operand = Self::GetInputLocation(this, i);
            if !operand.IsRegister() {
                let slot_offset = operand.GetLocation().wrapping_neg();
                offset = offset.max(slot_offset.wrapping_add(operand.GetSizeInPointers()));
            }
            i = i.wrapping_add(1);
        }
        offset
    }

    /// Returns the offset to the area above the return slots on the stack,
    /// relative to callee slot 0, the return address. If there are no return
    /// slots, returns the offset to the lowest slot of the parameter area.
    /// If there are no parameter slots, returns 0.
    pub unsafe fn GetOffsetToReturns(this: *const Self) -> i32 {
        // Find the return slot with the least offset relative to the callee.
        let mut offset = kNoCallerSlotOffset;
        let mut i: usize = 0;
        while i < Self::ReturnCount(this) {
            let operand = Self::GetReturnLocation(this, i);
            if !operand.IsRegister() {
                let slot_offset = operand.GetLocation().wrapping_neg();
                offset = offset.min(slot_offset);
            }
            i = i.wrapping_add(1);
        }
        // If there was a return slot, return the offset minus 1 slot.
        if offset != kNoCallerSlotOffset {
            return offset.wrapping_sub(1);
        }
        // Otherwise, return the first slot after the parameters area, including
        // optional padding slots.
        let last_argument_slot = Self::GetOffsetToFirstUnusedStackSlot(this).wrapping_sub(1);
        offset = AddArgumentPaddingSlots(last_argument_slot);
        offset
    }

    /// Returns two 16-bit numbers packed together: (first slot << 16) | num_slots.
    pub unsafe fn GetTaggedParameterSlots(this: *const Self) -> u32 {
        let mut count: u32 = 0;
        let mut untagged_count: u32 = 0;
        let mut first_offset = kMaxInt as u32;
        let mut i: usize = 0;
        while i < Self::InputCount(this) {
            let operand = Self::GetInputLocation(this, i);
            if !operand.IsRegister() {
                if operand.GetType().IsTagged() {
                    count = count.wrapping_add(1);
                    // Caller frame slots have negative indices and start at -1. Flip it
                    // back to a positive offset (to be added to the frame's SP to find the
                    // slot).
                    let slot_offset = operand.GetLocation().wrapping_neg().wrapping_sub(1);
                    first_offset = first_offset.min(slot_offset as u32);
                } else {
                    untagged_count = untagged_count.wrapping_add(operand.GetSizeInPointers() as u32);
                }
            }
            i = i.wrapping_add(1);
        }
        if count == 0 {
            // If we don't have any tagged parameter slots, still initialize the offset
            // to point past the untagged parameter slots, so that
            // offset + count == stack slot count.
            first_offset = untagged_count;
        }
        (first_offset << 16) | (count & 0xFFFF)
    }

    pub unsafe fn CanTailCall(this: *const Self, callee: *const Self) -> bool {
        if Self::ReturnCount(this) != Self::ReturnCount(callee) {
            return false;
        }
        let stack_returns_delta = Self::GetOffsetToReturns(this).wrapping_sub(Self::GetOffsetToReturns(callee));
        let mut i: usize = 0;
        while i < Self::ReturnCount(this) {
            if Self::GetReturnLocation(this, i).IsCallerFrameSlot()
                && Self::GetReturnLocation(callee, i).IsCallerFrameSlot()
            {
                if Self::GetReturnLocation(this, i).AsCallerFrameSlot().wrapping_add(stack_returns_delta)
                    != Self::GetReturnLocation(callee, i).AsCallerFrameSlot()
                {
                    return false;
                }
            } else if !LinkageLocation::IsSameLocation(
                &Self::GetReturnLocation(this, i),
                &Self::GetReturnLocation(callee, i),
            ) {
                return false;
            }
            i = i.wrapping_add(1);
        }
        true
    }

    /// TODO(jkummerow, sigurds): Arguably frame size calculation should be
    /// keyed on code/frame type, not on CallDescriptor kind. Think about a
    /// good way to organize this logic.
    pub unsafe fn CalculateFixedFrameSize(this: *const Self, code_kind: CodeKind) -> i32 {
        match (*this).kind_ {
            Self::kCallJSFunction => return StandardFrameConstants::kFixedSlotCount,
            Self::kCallAddress => {
                if code_kind == code_kind::C_WASM_ENTRY {
                    return CWasmEntryFrameConstants::kFixedSlotCount;
                }
                return CommonFrameConstants::kFixedSlotCountAboveFp + CommonFrameConstants::kCPSlotCount;
            }
            Self::kCallCodeObject | Self::kCallBuiltinPointer => return TypedFrameConstants::kFixedSlotCount,
            Self::kCallWasmFunction | Self::kCallWasmFunctionIndirect | Self::kCallWasmImportWrapper => {
                return WasmFrameConstants::kFixedSlotCount;
            }
            Self::kResumeWasmContinuation => return TypedFrameConstants::kFixedSlotCount,
            Self::kCallWasmCapiFunction => return WasmExitFrameConstants::kFixedSlotCount,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn signature_hash(this: *const Self) -> usize { (*this).signature_hash_ }

    pub unsafe fn ToEncodedCSignature(this: *const Self) -> EncodedCSignature {
        let parameter_count = Self::ParameterCount(this) as i32;
        let mut sig = EncodedCSignature::new(parameter_count);
        let _cmp = CmpLTImpl_i32_i32(parameter_count, EncodedCSignature::kInvalidParamCount);
        rt::check!(_cmp, V8_Fatal, c"parameter_count < EncodedCSignature::kInvalidParamCount");
        for i in 0..parameter_count {
            if IsFloatingPoint(Self::GetParameterType(this, i as usize).representation()) {
                EncodedCSignature::SetFloat(&raw mut sig, i);
            }
        }
        if Self::ReturnCount(this) > 0 {
            if IsFloatingPoint(Self::GetReturnType(this, 0).representation()) {
                if Self::GetReturnType(this, 0).representation() == machine_representation::kFloat64 {
                    EncodedCSignature::SetReturnFloat64(&raw mut sig);
                } else {
                    EncodedCSignature::SetReturnFloat32(&raw mut sig);
                }
            }
        }
        sig
    }

    pub unsafe fn ComputeParamCounts(this: *const Self) {
        __Cr_optional_15d95::<usize>::__Cr_op_assign_i32_0_i32_ref_444_4389a(
            &raw mut (*(this as *mut Self)).gp_param_count_,
            0,
        );
        __Cr_optional_15d95::<usize>::__Cr_op_assign_i32_0_i32_ref_444_4389a(
            &raw mut (*(this as *mut Self)).fp_param_count_,
            0,
        );
        let mut i: usize = 0;
        while i < Self::ParameterCount(this) {
            if IsFloatingPoint(Self::GetParameterType(this, i).representation()) {
                let p_1 =
                    __Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut (*(this as *mut Self)).fp_param_count_);
                *p_1 = (*p_1).wrapping_add(1);
            } else {
                let p_2 =
                    __Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut (*(this as *mut Self)).gp_param_count_);
                *p_2 = (*p_2).wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub unsafe fn ReplaceTypeInCallDescriptorWith(
    zone: *mut Zone,
    call_descriptor: *const CallDescriptor,
    num_replacements: usize,
    from: MachineType,
    to: MachineType,
) -> *mut CallDescriptor {
    // The last parameter may be the special callable parameter. In that case we
    // have to preserve it as the last parameter, i.e. we allocate it in the new
    // location signature again in the same register.
    let extra_callable_param =
        CallDescriptor::GetInputLocation(call_descriptor, CallDescriptor::InputCount(call_descriptor).wrapping_sub(1))
            .op_eq(LinkageLocation::ForRegister(kJSFunctionRegister.base.code() as i32, MachineType::TaggedPointer()));
    let mut return_count = CallDescriptor::ReturnCount(call_descriptor);
    // To recover the function parameter count, disregard the instance parameter,
    // and the extra callable parameter if present.
    let mut parameter_count =
        CallDescriptor::ParameterCount(call_descriptor)
            .wrapping_sub(if extra_callable_param { 2i32 } else { 1i32 } as usize);
    // Precompute if the descriptor contains {from}.
    let mut needs_change = false;
    let mut i: usize = 0;
    while !needs_change && i < return_count {
        needs_change = CallDescriptor::GetReturnType(call_descriptor, i).op_eq(from);
        i = i.wrapping_add(1);
    }
    let mut i: usize = 1;
    while !needs_change && i < parameter_count.wrapping_add(1) {
        needs_change = CallDescriptor::GetParameterType(call_descriptor, i).op_eq(from);
        i = i.wrapping_add(1);
    }
    if !needs_change {
        return call_descriptor as *mut CallDescriptor;
    }
    let mut reps = vector_MachineType::new();
    let _reps = rt::guard(&raw mut reps);
    let mut i: usize = 0;
    let limit = return_count;
    while i < limit {
        let initial_type = CallDescriptor::GetReturnType(call_descriptor, i);
        if initial_type.op_eq(from) {
            for _ in 0..num_replacements {
                vector_MachineType::__Cr_push_back_T_7444b(&raw mut reps, to);
            }
            return_count = return_count.wrapping_add(num_replacements.wrapping_sub(1));
        } else {
            vector_MachineType::__Cr_push_back_T_7444b(&raw mut reps, initial_type);
        }
        i = i.wrapping_add(1);
    }
    // Disregard the instance (first) parameter.
    let mut i: usize = 1;
    let limit = parameter_count.wrapping_add(1);
    while i < limit {
        let initial_type = CallDescriptor::GetParameterType(call_descriptor, i);
        if initial_type.op_eq(from) {
            for _ in 0..num_replacements {
                vector_MachineType::__Cr_push_back_T_7444b(&raw mut reps, to);
            }
            parameter_count = parameter_count.wrapping_add(num_replacements.wrapping_sub(1));
        } else {
            vector_MachineType::__Cr_push_back_T_7444b(&raw mut reps, initial_type);
        }
        i = i.wrapping_add(1);
    }
    let sig = Signature::<MachineType>::new(return_count, parameter_count, vector_MachineType::data(&raw mut reps));
    let mut parameter_slots: i32 = 0;
    let mut return_slots: i32 = 0;
    let location_sig = BuildLocations_MachineType(
        zone,
        &raw const sig,
        extra_callable_param,
        &raw mut parameter_slots,
        &raw mut return_slots,
    );
    // --
    // kind
    // tag
    // target MachineType
    // target location
    // location_sig
    // parameter slot count
    // properties
    // callee-saved registers
    // callee-saved fp regs
    // flags
    // debug name
    // allocatable registers
    // return slot count
    // signature hash
    let a_2 = CallDescriptor::kind(call_descriptor);
    let a_3 = CallDescriptor::tag(call_descriptor);
    let a_4 = CallDescriptor::GetInputType(call_descriptor, 0);
    let a_5 = CallDescriptor::GetInputLocation(call_descriptor, 0);
    let a_6 = CallDescriptor::properties(call_descriptor);
    let a_7 = CallDescriptor::CalleeSavedRegisters(call_descriptor);
    let a_8 = CallDescriptor::CalleeSavedFPRegisters(call_descriptor);
    let a_9 = CallDescriptor::flags(call_descriptor);
    let a_10 = CallDescriptor::debug_name(call_descriptor);
    let a_11 = CallDescriptor::AllocatableRegisters(call_descriptor);
    let a_12 = if CallDescriptor::IsIndirectWasmFunctionCall(call_descriptor) {
        CallDescriptor::signature_hash(call_descriptor)
    } else {
        kInvalidWasmSignatureHash
    };
    Zone::New_CallDescriptor(
        zone,
        a_2,
        a_3,
        a_4,
        a_5,
        location_sig,
        parameter_slots as usize,
        a_6,
        a_7,
        a_8,
        a_9,
        a_10,
        a_11,
        return_slots as usize,
        a_12,
        kDontAdaptArgumentsSentinel,
    )
}

pub unsafe fn GetI32WasmCallDescriptor(zone: *mut Zone, call_descriptor: *const CallDescriptor) -> *mut CallDescriptor {
    ReplaceTypeInCallDescriptorWith(zone, call_descriptor, 2, MachineType::Int64(), MachineType::Int32())
}

impl Linkage {
    pub unsafe fn ComputeIncoming(zone: *mut Zone, info: *mut OptimizedCompilationInfo) -> *mut CallDescriptor {
        if !OptimizedCompilationInfo::closure(info).base.is_null() {
            // If we are compiling a JS function, use a JS call descriptor,
            // plus the receiver.
            return Self::GetJSCallDescriptor(
                zone,
                OptimizedCompilationInfo::is_osr(info),
                BytecodeArray::parameter_count(
                    OptimizedCompilationInfo::bytecode_array(info).internal_op_arrow_const_e867b().op_arrow(),
                ) as i32,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            );
        }
        // TODO(titzer): ?
        std::ptr::null_mut::<CallDescriptor>()
    }

    pub unsafe fn NeedsFrameStateInput(function: Runtime_FunctionId) -> bool {
        match function {
            // Most runtime functions need a FrameState. A few chosen ones that we know
            // not to call into arbitrary JavaScript, not to throw, and not to lazily
            // deoptimize are allowlisted here and can be called without a FrameState.
            // TODO(conradw): Is it safe?
            Runtime::kAbort
            | Runtime::kAllocateInOldGeneration
            | Runtime::kCreateIterResultObject
            | Runtime::kGrowableSharedArrayBufferByteLength
            | Runtime::kIncBlockCounter
            | Runtime::kNewClosure
            | Runtime::kNewFunctionContext
            | Runtime::kPushBlockContext
            | Runtime::kPushCatchContext
            | Runtime::kStringEqual
            | Runtime::kStringLessThan
            | Runtime::kStringLessThanOrEqual
            | Runtime::kStringGreaterThan
            | Runtime::kStringGreaterThanOrEqual
            | Runtime::kToFastProperties
            | Runtime::kTraceEnter
            | Runtime::kTraceExit => return false,
            // Some inline intrinsics are also safe to call without a FrameState.
            Runtime::kInlineCreateIterResultObject
            | Runtime::kInlineIncBlockCounter
            | Runtime::kInlineGeneratorClose
            | Runtime::kInlineGeneratorGetResumeMode => return false,
            _ => {}
        }
        // For safety, default to needing a FrameState unless allowlisted.
        true
    }

    pub unsafe fn GetRuntimeCallDescriptor(
        zone: *mut Zone,
        function_id: Runtime_FunctionId,
        parameter_count: i32,
        properties: Flags<u8, u8>,
        mut flags: Flags<u32, u32>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> *mut CallDescriptor {
        let function = Runtime::FunctionForId(function_id);
        let return_count = (*function).result_size as i32;
        let debug_name = (*function).name;
        if !*StrongAlias::<LazyDeoptOnThrowTag, bool>::to_bool_ref(&raw const lazy_deopt_on_throw)
            && !Self::NeedsFrameStateInput(function_id)
        {
            flags = base_op_and_T_T_4be21(flags, op_not(CallDescriptor::kNeedsFrameState));
        }
        let descriptor = Self::GetCEntryStubCallDescriptor_0(
            zone,
            return_count,
            parameter_count,
            debug_name,
            properties,
            flags,
            kCEntryEntrypointTag,
        );
        (*descriptor).runtime_function_id_ = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(function_id);
        descriptor
    }

    /// |js_parameter_count| must include BuiltinArguments::kNumExtraArgs and
    /// receiver.
    pub unsafe fn GetCPPBuiltinCallDescriptor(
        zone: *mut Zone,
        js_parameter_count: i32,
        debug_name: *const i8,
        properties: Flags<u8, u8>,
        flags: Flags<u32, u32>,
    ) -> *mut CallDescriptor {
        Self::GetCEntryStubCallDescriptor_1(
            zone,
            1,
            js_parameter_count,
            debug_name,
            properties,
            flags,
            kInvalidEntrypointTag,
        )
    }

    pub unsafe fn GetCEntryStubCallDescriptor_0(
        zone: *mut Zone,
        return_count: i32,
        stack_parameter_count: i32,
        debug_name: *const i8,
        properties: Flags<u8, u8>,
        flags: Flags<u32, u32>,
        entrypoint_tag: CodeEntrypointTag,
    ) -> *mut CallDescriptor {
        let function_count: usize = 1;
        let num_args_count: usize = 1;
        let context_count: usize = 1;
        let parameter_count = function_count
            .wrapping_add(stack_parameter_count as usize)
            .wrapping_add(num_args_count)
            .wrapping_add(context_count);
        let mut locations = SignatureBuilder_8166::new(zone, return_count as usize, parameter_count);
        // Add returns.
        if locations.return_count_ > 0 {
            SignatureBuilder_8166::AddReturn_LinkageLocation(
                &raw mut locations,
                regloc(kReturnRegister0, MachineType::AnyTagged()),
            );
        }
        if locations.return_count_ > 1 {
            SignatureBuilder_8166::AddReturn_LinkageLocation(
                &raw mut locations,
                regloc(kReturnRegister1, MachineType::AnyTagged()),
            );
        }
        if locations.return_count_ > 2 {
            SignatureBuilder_8166::AddReturn_LinkageLocation(
                &raw mut locations,
                regloc(kReturnRegister2, MachineType::AnyTagged()),
            );
        }
        // All parameters for the runtime function go on the stack.
        for i in 0..stack_parameter_count {
            // Convert [0..stack_param_count) to [-stack_param_count, 0) while also
            // reversing the order (argument #0 goes to sp[stack_param_count - 1]).
            let stack_slot = i.wrapping_sub(stack_parameter_count);
            SignatureBuilder_8166::AddParam_LinkageLocation(
                &raw mut locations,
                LinkageLocation::ForCallerFrameSlot(stack_slot, MachineType::AnyTagged()),
            );
        }
        // Add runtime function itself.
        SignatureBuilder_8166::AddParam_LinkageLocation(
            &raw mut locations,
            regloc(kRuntimeCallFunctionRegister, MachineType::Pointer()),
        );
        // Add runtime call argument count.
        SignatureBuilder_8166::AddParam_LinkageLocation(
            &raw mut locations,
            regloc(kRuntimeCallArgCountRegister, MachineType::Int32()),
        );
        // Add context.
        SignatureBuilder_8166::AddParam_LinkageLocation(
            &raw mut locations,
            regloc(kContextRegister, MachineType::AnyTagged()),
        );
        // The target for runtime calls is a code object.
        let target_type = MachineType::AnyTagged();
        let target_loc = LinkageLocation::ForAnyRegister(MachineType::AnyTagged());
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // properties
        // callee-saved
        // callee-saved fp
        // flags
        // debug name
        Zone::New_CallDescriptor(
            zone,
            CallDescriptor::kCallCodeObject,
            entrypoint_tag,
            target_type,
            target_loc,
            SignatureBuilder_8166::Get(&raw const locations),
            stack_parameter_count as usize,
            properties,
            kNoCalleeSaved,
            kNoCalleeSavedFp,
            flags,
            debug_name,
            RegListBase::<Register>::new(),
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        )
    }

    pub unsafe fn GetCEntryStubCallDescriptor_1(
        zone: *mut Zone,
        return_count: i32,
        stack_parameter_count: i32,
        debug_name: *const i8,
        properties: Flags<u8, u8>,
        flags: Flags<u32, u32>,
        entrypoint_tag: CodeEntrypointTag,
    ) -> *mut CallDescriptor {
        let function_count: usize = 1;
        let num_args_count: usize = 1;
        let context_count: usize = 1;
        let parameter_count = function_count
            .wrapping_add(stack_parameter_count as usize)
            .wrapping_add(num_args_count)
            .wrapping_add(context_count);
        let mut locations = SignatureBuilder_8166::new(zone, return_count as usize, parameter_count);
        // Add returns.
        if locations.return_count_ > 0 {
            SignatureBuilder_8166::AddReturn_LinkageLocation(
                &raw mut locations,
                regloc(kReturnRegister0, MachineType::AnyTagged()),
            );
        }
        if locations.return_count_ > 1 {
            SignatureBuilder_8166::AddReturn_LinkageLocation(
                &raw mut locations,
                regloc(kReturnRegister1, MachineType::AnyTagged()),
            );
        }
        if locations.return_count_ > 2 {
            SignatureBuilder_8166::AddReturn_LinkageLocation(
                &raw mut locations,
                regloc(kReturnRegister2, MachineType::AnyTagged()),
            );
        }
        // All parameters for the runtime function go on the stack.
        for i in 0..stack_parameter_count {
            // Convert [0..stack_param_count) to [-stack_param_count, 0) without
            // reversing the order (element #0 goes to sp[0]).
            let stack_slot = i.wrapping_neg().wrapping_sub(1);
            SignatureBuilder_8166::AddParam_LinkageLocation(
                &raw mut locations,
                LinkageLocation::ForCallerFrameSlot(stack_slot, MachineType::AnyTagged()),
            );
        }
        // Add runtime function itself.
        SignatureBuilder_8166::AddParam_LinkageLocation(
            &raw mut locations,
            regloc(kRuntimeCallFunctionRegister, MachineType::Pointer()),
        );
        // Add runtime call argument count.
        SignatureBuilder_8166::AddParam_LinkageLocation(
            &raw mut locations,
            regloc(kRuntimeCallArgCountRegister, MachineType::Int32()),
        );
        // Add context.
        SignatureBuilder_8166::AddParam_LinkageLocation(
            &raw mut locations,
            regloc(kContextRegister, MachineType::AnyTagged()),
        );
        // The target for runtime calls is a code object.
        let target_type = MachineType::AnyTagged();
        let target_loc = LinkageLocation::ForAnyRegister(MachineType::AnyTagged());
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // properties
        // callee-saved
        // callee-saved fp
        // flags
        // debug name
        Zone::New_CallDescriptor(
            zone,
            CallDescriptor::kCallCodeObject,
            entrypoint_tag,
            target_type,
            target_loc,
            SignatureBuilder_8166::Get(&raw const locations),
            stack_parameter_count as usize,
            properties,
            kNoCalleeSaved,
            kNoCalleeSavedFp,
            flags,
            debug_name,
            RegListBase::<Register>::new(),
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        )
    }

    /// Calls to JSFunctions should never overwrite the {properties}, but calls to
    /// known builtins might.
    pub unsafe fn GetJSCallDescriptor_u16(
        zone: *mut Zone,
        is_osr: bool,
        js_parameter_count: i32,
        expected_parameter_count: u16,
        flags: Flags<u32, u32>,
        properties: Flags<u8, u8>,
    ) -> *mut CallDescriptor {
        let return_count: usize = 1;
        let context_count: usize = 1;
        let new_target_count: usize = 1;
        let num_args_count: usize = 1;
        let dispatch_handle_count: usize = 1;
        let parameter_count = (js_parameter_count as usize)
            .wrapping_add(new_target_count)
            .wrapping_add(num_args_count)
            .wrapping_add(dispatch_handle_count)
            .wrapping_add(context_count);
        // The JSCallDescriptor must be compatible both with the interface descriptor
        // of JS builtins and with the general JS calling convention (as defined by
        // the JSTrampolineDescriptor). The JS builtin descriptors are already
        // statically asserted to be compatible with the JS calling convention, so
        // here we just ensure compatibility with the JS builtin descriptors.
        let mut locations = SignatureBuilder_8166::new(zone, return_count, parameter_count);
        // All JS calls have exactly one return value.
        SignatureBuilder_8166::AddReturn_LinkageLocation(
            &raw mut locations,
            regloc(kReturnRegister0, MachineType::AnyTagged()),
        );
        // All parameters to JS calls go on the stack.
        for i in 0..js_parameter_count {
            let spill_slot_index = i.wrapping_neg().wrapping_sub(1);
            SignatureBuilder_8166::AddParam_LinkageLocation(
                &raw mut locations,
                LinkageLocation::ForCallerFrameSlot(spill_slot_index, MachineType::AnyTagged()),
            );
        }
        // Add JavaScript call new target value.
        SignatureBuilder_8166::AddParam_LinkageLocation(
            &raw mut locations,
            regloc(kJavaScriptCallNewTargetRegister, MachineType::AnyTagged()),
        );
        // Add JavaScript call argument count.
        SignatureBuilder_8166::AddParam_LinkageLocation(
            &raw mut locations,
            regloc(kJavaScriptCallArgCountRegister, MachineType::Int32()),
        );
        // Add dispatch handle.
        SignatureBuilder_8166::AddParam_LinkageLocation(
            &raw mut locations,
            regloc(kJavaScriptCallDispatchHandleRegister, MachineType::Int32()),
        );
        // Add context.
        SignatureBuilder_8166::AddParam_LinkageLocation(
            &raw mut locations,
            regloc(kContextRegister, MachineType::AnyTagged()),
        );
        // The target for JS function calls is the JSFunction object.
        let target_type = MachineType::AnyTagged();
        // When entering into an OSR function from unoptimized code the JSFunction
        // is not in a register, but it is on the stack in the marker spill slot.
        // For kind == JSDescKind::kBuiltin, we should still use the regular
        // kJSFunctionRegister, so that frame attribution for stack traces works.
        let target_loc: LinkageLocation =
            if is_osr { LinkageLocation::ForSavedCallerFunction() } else { regloc(kJSFunctionRegister, target_type) };
        let descriptor_kind = CallDescriptor::kCallJSFunction;
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // properties
        // callee-saved
        // callee-saved fp
        // flags
        // debug name
        // allocatable_registers
        // return_slot_count
        // signature_hash
        // expected_parameter_count
        Zone::New_CallDescriptor(
            zone,
            descriptor_kind,
            kJSEntrypointTag,
            target_type,
            target_loc,
            SignatureBuilder_8166::Get(&raw const locations),
            js_parameter_count as usize,
            properties,
            kNoCalleeSaved,
            kNoCalleeSavedFp,
            flags,
            c"js-call".as_ptr(),
            RegListBase::<Register>::new(),
            0,
            kInvalidWasmSignatureHash,
            expected_parameter_count,
        )
    }

    /// TODO(turbofan): cache call descriptors for code stub calls.
    /// TODO(jgruber): Clean up stack parameter count handling. The descriptor
    /// already knows the formal stack parameter count and ideally only additional
    /// stack parameters should be passed into this method. All call-sites should
    /// be audited for correctness (e.g. many used to assume a stack parameter count
    /// of 0).
    pub unsafe fn GetStubCallDescriptor(
        zone: *mut Zone,
        descriptor: *const CallInterfaceDescriptor,
        stack_parameter_count: i32,
        flags: Flags<u32, u32>,
        properties: Flags<u8, u8>,
        stub_mode: StubCallMode,
    ) -> *mut CallDescriptor {
        let register_parameter_count = (*descriptor).GetRegisterParameterCount();
        let js_parameter_count = register_parameter_count.wrapping_add(stack_parameter_count);
        let context_count: i32 = if (*descriptor).HasContextParameter() { 1 } else { 0 };
        let parameter_count = js_parameter_count.wrapping_add(context_count) as usize;
        let return_count = (*descriptor).GetReturnCount();
        let mut locations = SignatureBuilder_8166::new(zone, return_count as usize, parameter_count);
        // Add returns.
        for i in 0..return_count {
            let type_ = (*descriptor).GetReturnType(i);
            if IsFloatingPoint(type_.representation()) {
                let reg = (*descriptor).GetDoubleRegisterReturn(i);
                SignatureBuilder_8166::AddReturn_LinkageLocation(&raw mut locations, regloc_XMMRegister(reg, type_));
            } else {
                let reg = (*descriptor).GetRegisterReturn(i);
                SignatureBuilder_8166::AddReturn_LinkageLocation(&raw mut locations, regloc(reg, type_));
            }
        }
        // Add parameters in registers and on the stack.
        // The first |register_parameter_count| parameters go in registers.
        for i in 0..register_parameter_count {
            let type_ = (*descriptor).GetParameterType(i);
            if IsFloatingPoint(type_.representation()) {
                let reg = (*descriptor).GetDoubleRegisterParameter(i);
                SignatureBuilder_8166::AddParam_LinkageLocation(&raw mut locations, regloc_XMMRegister(reg, type_));
            } else {
                let reg = (*descriptor).GetRegisterParameter(i);
                SignatureBuilder_8166::AddParam_LinkageLocation(&raw mut locations, regloc(reg, type_));
            }
        }
        // The rest of the parameters go on the stack.
        let descriptor_parameter_count = (*descriptor).GetParameterCount();
        if (*descriptor).GetStackArgumentOrder() == stack_argument_order::kHighToLow {
            for i in register_parameter_count..js_parameter_count {
                // Convert [0..stack_param_count) to [-stack_param_count, 0) while also
                // reversing the order (argument #0 goes to sp[stack_param_count - 1]).
                let stack_slot = i.wrapping_sub(register_parameter_count).wrapping_sub(stack_parameter_count);
                SignatureBuilder_8166::AddParam_LinkageLocation(
                    &raw mut locations,
                    LinkageLocation::ForCallerFrameSlot(
                        stack_slot,
                        if i < descriptor_parameter_count {
                            (*descriptor).GetParameterType(i)
                        } else {
                            MachineType::AnyTagged()
                        },
                    ),
                );
            }
        } else {
            for i in register_parameter_count..js_parameter_count {
                // Convert [0..stack_param_count) to [-stack_param_count, 0) without
                // reversing the order (element #0 goes to sp[0]).
                let stack_slot = i.wrapping_sub(register_parameter_count).wrapping_neg().wrapping_sub(1);
                SignatureBuilder_8166::AddParam_LinkageLocation(
                    &raw mut locations,
                    LinkageLocation::ForCallerFrameSlot(
                        stack_slot,
                        if i < descriptor_parameter_count {
                            (*descriptor).GetParameterType(i)
                        } else {
                            MachineType::AnyTagged()
                        },
                    ),
                );
            }
        }
        // Add context.
        if context_count != 0 {
            SignatureBuilder_8166::AddParam_LinkageLocation(
                &raw mut locations,
                regloc(kContextRegister, MachineType::AnyTagged()),
            );
        }
        // The target for stub calls depends on the requested mode.
        let mut kind: CallDescriptor_Kind = 0;
        let mut target_type = MachineType::new();
        match stub_mode {
            stub_call_mode::kCallCodeObject => {
                kind = CallDescriptor::kCallCodeObject;
                target_type = MachineType::AnyTagged();
            }
            stub_call_mode::kCallWasmRuntimeStub => {
                kind = CallDescriptor::kCallWasmFunction;
                target_type = MachineType::Pointer();
            }
            stub_call_mode::kCallBuiltinPointer => {
                kind = CallDescriptor::kCallBuiltinPointer;
                target_type = MachineType::AnyTagged();
            }
            _ => {}
        }
        let allocatable_registers = (*descriptor).allocatable_registers();
        let mut callee_saved_registers = kNoCalleeSaved;
        if (*descriptor).CalleeSaveRegisters() {
            callee_saved_registers = allocatable_registers;
        }
        let target_loc = LinkageLocation::ForAnyRegister(target_type);
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // properties
        // callee-saved registers
        // callee-saved fp
        // flags
        // debug name
        Zone::New_CallDescriptor(
            zone,
            kind,
            (*descriptor).tag(),
            target_type,
            target_loc,
            SignatureBuilder_8166::Get(&raw const locations),
            stack_parameter_count as usize,
            properties,
            callee_saved_registers,
            kNoCalleeSavedFp,
            flags,
            CallInterfaceDescriptor::DebugName(descriptor),
            allocatable_registers,
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        )
    }

    pub unsafe fn GetBytecodeDispatchCallDescriptor(
        zone: *mut Zone,
        descriptor: *const CallInterfaceDescriptor,
        stack_parameter_count: i32,
    ) -> *mut CallDescriptor {
        let register_parameter_count = (*descriptor).GetRegisterParameterCount();
        let parameter_count = register_parameter_count.wrapping_add(stack_parameter_count);
        let mut locations = SignatureBuilder_8166::new(zone, 1, parameter_count as usize);
        SignatureBuilder_8166::AddReturn_LinkageLocation(
            &raw mut locations,
            regloc(kReturnRegister0, (*descriptor).GetReturnType(0)),
        );
        // Add parameters in registers and on the stack.
        for i in 0..parameter_count {
            if i < register_parameter_count {
                // The first parameters go in registers.
                let reg = (*descriptor).GetRegisterParameter(i);
                let type_ = (*descriptor).GetParameterType(i);
                SignatureBuilder_8166::AddParam_LinkageLocation(&raw mut locations, regloc(reg, type_));
            } else {
                // The rest of the parameters go on the stack.
                let stack_slot = i.wrapping_sub(register_parameter_count).wrapping_sub(stack_parameter_count);
                SignatureBuilder_8166::AddParam_LinkageLocation(
                    &raw mut locations,
                    LinkageLocation::ForCallerFrameSlot(stack_slot, MachineType::AnyTagged()),
                );
            }
        }
        // The target for interpreter dispatches is a code entry address.
        let target_type = MachineType::Pointer();
        let target_loc = LinkageLocation::ForAnyRegister(target_type);
        let kFlags = Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kFixedTargetRegister);
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // callee-saved registers
        // callee-saved fp
        // flags
        let a_1 = SignatureBuilder_8166::Get(&raw const locations);
        let a_2 = CallInterfaceDescriptor::DebugName(descriptor);
        Zone::New_CallDescriptor(
            zone,
            CallDescriptor::kCallAddress,
            kBytecodeHandlerEntrypointTag,
            target_type,
            target_loc,
            a_1,
            stack_parameter_count as usize,
            Flags::<u8, u8>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
            kNoCalleeSaved,
            kNoCalleeSavedFp,
            kFlags,
            a_2,
            RegListBase::<Register>::new(),
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        )
    }

    /// Get the location where an incoming OSR value is stored.
    pub unsafe fn GetOsrValueLocation(this: *const Self, index: i32) -> LinkageLocation {
        rt::check!(CallDescriptor::IsJSFunctionCall((*this).incoming_), V8_Fatal, c"incoming_->IsJSFunctionCall()");
        let parameter_count_with_receiver = CallDescriptor::JSParameterCount((*this).incoming_) as i32;
        let first_stack_slot = OsrHelper::FirstStackSlotIndex(parameter_count_with_receiver.wrapping_sub(1));
        if index == Self::kOsrContextSpillSlotIndex {
            let context_index = Self::GetJSCallContextParamIndex(parameter_count_with_receiver);
            Self::GetParameterLocation(this, context_index)
        } else if index >= first_stack_slot {
            // Local variable stored in this (callee) stack.
            let spill_index =
                index.wrapping_sub(first_stack_slot).wrapping_add(StandardFrameConstants::kFixedSlotCount);
            LinkageLocation::ForCalleeFrameSlot(spill_index, MachineType::AnyTagged())
        } else {
            // Parameter. Use the assigned location from the incoming call descriptor.
            Self::GetParameterLocation(this, index)
        }
    }
}

#[inline]
pub unsafe fn IsTaggedReg(loc: LinkageLocation, reg: Register) -> bool {
    loc.IsRegister()
        && loc.AsRegister() == reg.base.code() as i32
        && loc.GetType().representation() == machine_representation::kTaggedPointer
}

impl Linkage {
    pub unsafe fn ParameterHasSecondaryLocation(this: *const Self, index: i32) -> bool {
        // TODO(titzer): this should be configurable, not call-type specific.
        if CallDescriptor::IsJSFunctionCall((*this).incoming_) {
            let loc = Self::GetParameterLocation(this, index);
            return IsTaggedReg(loc, kJSFunctionRegister) || IsTaggedReg(loc, kContextRegister);
        }
        if CallDescriptor::IsAnyWasmFunctionCall((*this).incoming_)
            || CallDescriptor::IsWasmImportWrapper((*this).incoming_)
            || CallDescriptor::IsWasmCapiFunction((*this).incoming_)
        {
            let loc = Self::GetParameterLocation(this, index);
            return IsTaggedReg(loc, kWasmImplicitArgRegister);
        }
        false
    }

    pub unsafe fn GetParameterSecondaryLocation(this: *const Self, index: i32) -> LinkageLocation {
        // TODO(titzer): these constants are necessary due to offset/slot# mismatch
        let loc = Self::GetParameterLocation(this, index);
        // TODO(titzer): this should be configurable, not call-type specific.
        if CallDescriptor::IsJSFunctionCall((*this).incoming_) {
            if IsTaggedReg(loc, kJSFunctionRegister) {
                return LinkageLocation::ForCalleeFrameSlot(
                    Linkage_GetParameterSecondaryLocation_kJSFunctionSlot,
                    MachineType::AnyTagged(),
                );
            } else {
                return LinkageLocation::ForCalleeFrameSlot(
                    Linkage_GetParameterSecondaryLocation_kJSContextSlot,
                    MachineType::AnyTagged(),
                );
            }
        }
        if CallDescriptor::IsAnyWasmFunctionCall((*this).incoming_)
            || CallDescriptor::IsWasmImportWrapper((*this).incoming_)
            || CallDescriptor::IsWasmCapiFunction((*this).incoming_)
        {
            return LinkageLocation::ForCalleeFrameSlot(
                Linkage_GetParameterSecondaryLocation_kWasmInstanceDataSlot,
                MachineType::AnyTagged(),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// TODO(titzer): these constants are necessary due to offset/slot# mismatch
pub const Linkage_GetParameterSecondaryLocation_kJSContextSlot: i32 = 2 + CommonFrameConstants::kCPSlotCount;

pub const Linkage_GetParameterSecondaryLocation_kJSFunctionSlot: i32 = 3 + CommonFrameConstants::kCPSlotCount;

pub const Linkage_GetParameterSecondaryLocation_kWasmInstanceDataSlot: i32 = 3 + CommonFrameConstants::kCPSlotCount;

pub const kNoCalleeSaved: RegListBase<Register> = RegListBase::<Register> { regs_: 0, _of: std::marker::PhantomData };

pub const kNoCalleeSavedFp: RegListBase<XMMRegister> =
    RegListBase::<XMMRegister> { regs_: 0, _of: std::marker::PhantomData };

/// Describes a call to various parts of the compiler. Every call has the notion
/// of a "target", which is the first input to the call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallDescriptor {
    pub kind_: CallDescriptor_Kind,
    pub tag_: CodeEntrypointTag,
    pub target_type_: MachineType,
    pub target_loc_: LinkageLocation,
    pub location_sig_: *const Signature<LinkageLocation>,
    pub param_slot_count_: usize,
    pub return_slot_count_: usize,
    pub expected_parameter_count_: u16,
    pub properties_: Flags<u8, u8>,
    pub callee_saved_registers_: RegListBase<Register>,
    pub callee_saved_fp_registers_: RegListBase<XMMRegister>,
    /// Non-zero value means restricting the set of allocatable registers for
    /// register allocator to use.
    pub allocatable_registers_: RegListBase<Register>,
    pub flags_: Flags<u32, u32>,
    pub debug_name_: *const i8,
    pub signature_hash_: usize,
    /// If this is a descriptor for a call to a runtime function,
    /// {runtime_function_id_} will contain the corresponding ID.
    pub runtime_function_id_: __Cr_optional_15d95<i32>,
    pub gp_param_count_: __Cr_optional_15d95<usize>,
    pub fp_param_count_: __Cr_optional_15d95<usize>,
}

/// Describes the kind of this call, which determines the target.
pub type CallDescriptor_Kind = u32;
impl CallDescriptor {
    /// target is a Code object
    pub const kCallCodeObject: CallDescriptor_Kind = 0;
    /// target is a JSFunction object
    pub const kCallJSFunction: CallDescriptor_Kind = 1;
    /// target is a machine pointer
    pub const kCallAddress: CallDescriptor_Kind = 2;
    /// target is a Wasm C API function
    pub const kCallWasmCapiFunction: CallDescriptor_Kind = 3;
    /// target is a wasm function
    pub const kCallWasmFunction: CallDescriptor_Kind = 4;
    /// target is a wasm function that will be called
    /// indirectly
    pub const kCallWasmFunctionIndirect: CallDescriptor_Kind = 5;
    /// target is a wasm import wrapper
    pub const kCallWasmImportWrapper: CallDescriptor_Kind = 6;
    /// target is a wasm continuation
    pub const kResumeWasmContinuation: CallDescriptor_Kind = 7;
    /// target is a builtin pointer
    pub const kCallBuiltinPointer: CallDescriptor_Kind = 8;
}

pub type CallDescriptor_Flag = u32;
impl CallDescriptor {
    pub const kNoFlags: CallDescriptor_Flag = 0;
    pub const kNeedsFrameState: CallDescriptor_Flag = 1 << 0;
    pub const kHasExceptionHandler: CallDescriptor_Flag = 1 << 1;
    /// Causes the code generator to initialize the root register.
    pub const kInitializeRootRegister: CallDescriptor_Flag = 1 << 2;
    /// Does not ever try to allocate space on our heap.
    pub const kNoAllocate: CallDescriptor_Flag = 1 << 3;
    /// Repurpose this bit during instruction selection. Signal the presence of
    /// an effect handler to code generation.
    pub const kHasEffectHandler: CallDescriptor_Flag = CallDescriptor::kNoAllocate;
    /// Use the kJavaScriptCallCodeStartRegister (fixed) register for the
    /// indirect target address when calling.
    pub const kFixedTargetRegister: CallDescriptor_Flag = 1 << 4;
    pub const kCallerSavedRegisters: CallDescriptor_Flag = 1 << 5;
    /// The kCallerSavedFPRegisters only matters (and set) when the more general
    /// flag for kCallerSavedRegisters above is also set.
    pub const kCallerSavedFPRegisters: CallDescriptor_Flag = 1 << 6;
    /// Tail calls for tier up are special (in fact they are different enough
    /// from normal tail calls to warrant a dedicated opcode; but they also have
    /// enough similar aspects that reusing the TailCall opcode is pragmatic).
    /// Specifically:
    ///
    /// 1. Caller and callee are both JS-linkage Code objects.
    /// 2. JS runtime arguments are passed unchanged from caller to callee.
    /// 3. JS runtime arguments are not attached as inputs to the TailCall node.
    /// 4. Prior to the tail call, frame and register state is torn down to just
    ///    before the caller frame was constructed.
    /// 5. Unlike normal tail calls, inlined arguments frames (if present) are
    ///    *not* torn down.
    ///
    /// In other words, behavior is identical to a jmp instruction prior caller
    /// frame construction.
    pub const kIsTailCallForTierUp: CallDescriptor_Flag = 1 << 7;
    /// AIX has a function descriptor by default but it can be disabled for a
    /// certain CFunction call (only used for Kind::kCallAddress).
    pub const kNoFunctionDescriptor: CallDescriptor_Flag = 1 << 8;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: CallDescriptor_Kind,
        tag: CodeEntrypointTag,
        target_type: MachineType,
        target_loc: LinkageLocation,
        location_sig: *mut Signature<LinkageLocation>,
        param_slot_count: usize,
        properties: Flags<u8, u8>,
        callee_saved_registers: RegListBase<Register>,
        callee_saved_fp_registers: RegListBase<XMMRegister>,
        flags: Flags<u32, u32>,
        debug_name: *const i8,
        allocatable_registers: RegListBase<Register>,
        return_slot_count: usize,
        signature_hash: usize,
        expected_parameter_count: u16,
    ) {
        (*this).kind_ = kind;
        (*this).tag_ = tag;
        (*this).target_type_ = target_type;
        (*this).target_loc_ = target_loc;
        (*this).location_sig_ = location_sig;
        (*this).param_slot_count_ = param_slot_count;
        (*this).return_slot_count_ = return_slot_count;
        (*this).expected_parameter_count_ = expected_parameter_count;
        (*this).properties_ = properties;
        (*this).callee_saved_registers_ = callee_saved_registers;
        (*this).callee_saved_fp_registers_ = callee_saved_fp_registers;
        (*this).allocatable_registers_ = allocatable_registers;
        (*this).flags_ = flags;
        (*this).debug_name_ = debug_name;
        (*this).signature_hash_ = signature_hash;
        (*this).runtime_function_id_ = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).gp_param_count_ = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        (*this).fp_param_count_ = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        if kind == Self::kCallWasmFunctionIndirect {
            let _cmp = CmpNEImpl_usize_usize(signature_hash, kInvalidWasmSignatureHash);
            rt::check!(_cmp, V8_Fatal, c"signature_hash != kInvalidWasmSignatureHash");
        }
    }

    /// Returns the kind of this call.
    #[inline]
    pub unsafe fn kind(this: *const Self) -> CallDescriptor_Kind { (*this).kind_ }

    /// Returns the entrypoint tag for this call.
    #[inline]
    pub unsafe fn tag(this: *const Self) -> CodeEntrypointTag { (*this).tag_ }

    /// Returns the entrypoint tag for this call, shifted to the right by
    /// kCodeEntrypointTagShift so that it fits into a 32-bit immediate.
    #[inline]
    pub unsafe fn shifted_tag(this: *const Self) -> u32 {
        (*this).tag_.wrapping_shr(kCodeEntrypointTagShift as u32) as u32
    }

    /// Returns {true} if this descriptor is a call to a Code object.
    #[inline]
    pub unsafe fn IsCodeObjectCall(this: *const Self) -> bool { (*this).kind_ == Self::kCallCodeObject }

    /// Returns {true} if this descriptor is a call to a C function.
    #[inline]
    pub unsafe fn IsCFunctionCall(this: *const Self) -> bool { (*this).kind_ == Self::kCallAddress }

    /// Returns {true} if this descriptor is a call to a JSFunction.
    #[inline]
    pub unsafe fn IsJSFunctionCall(this: *const Self) -> bool { (*this).kind_ == Self::kCallJSFunction }

    /// Returns {true} if this descriptor is a direct call to a WebAssembly
    /// function.
    #[inline]
    pub unsafe fn IsDirectWasmFunctionCall(this: *const Self) -> bool { (*this).kind_ == Self::kCallWasmFunction }

    /// Returns {true} if this descriptor is a indirect call to a WebAssembly
    /// function.
    #[inline]
    pub unsafe fn IsIndirectWasmFunctionCall(this: *const Self) -> bool {
        (*this).kind_ == Self::kCallWasmFunctionIndirect
    }

    /// Returns {true} if this descriptor is either a direct or an indirect call to
    /// a WebAssembly function.
    #[inline]
    pub unsafe fn IsAnyWasmFunctionCall(this: *const Self) -> bool {
        Self::IsDirectWasmFunctionCall(this) || Self::IsIndirectWasmFunctionCall(this)
    }

    /// Returns {true} if this descriptor is a call to a WebAssembly function.
    #[inline]
    pub unsafe fn IsWasmImportWrapper(this: *const Self) -> bool { (*this).kind_ == Self::kCallWasmImportWrapper }

    /// Returns {true} if this descriptor is a call to a Wasm C API function.
    #[inline]
    pub unsafe fn IsWasmCapiFunction(this: *const Self) -> bool { (*this).kind_ == Self::kCallWasmCapiFunction }

    #[inline]
    pub unsafe fn IsBuiltinPointerCall(this: *const Self) -> bool { (*this).kind_ == Self::kCallBuiltinPointer }

    #[inline]
    pub unsafe fn RequiresFrameAsIncoming(this: *const Self) -> bool {
        if Self::IsCFunctionCall(this) || Self::IsJSFunctionCall(this) {
            return true;
        }
        if Self::IsAnyWasmFunctionCall(this) {
            return true;
        }
        if Self::CalleeSavedRegisters(this).op_ne(kNoCalleeSaved) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn RequiresEntrypointTagForCall(this: *const Self) -> bool { Self::IsCodeObjectCall(this) }

    /// The number of return values from this call.
    #[inline]
    pub unsafe fn ReturnCount(this: *const Self) -> usize {
        Signature::<LinkageLocation>::return_count((*this).location_sig_)
    }

    /// The number of C parameters to this call. The following invariant
    /// should hold true:
    /// ParameterCount() == GPParameterCount() + FPParameterCount()
    #[inline]
    pub unsafe fn ParameterCount(this: *const Self) -> usize {
        Signature::<LinkageLocation>::parameter_count((*this).location_sig_)
    }

    /// The number of general purpose C parameters to this call.
    #[inline]
    pub unsafe fn GPParameterCount(this: *const Self) -> usize {
        if !(*(this as *mut Self)).gp_param_count_.__Cr_to_bool_const_b2e93() {
            Self::ComputeParamCounts(this);
        }
        *__Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut (*(this as *mut Self)).gp_param_count_)
    }

    /// The number of floating point C parameters to this call.
    #[inline]
    pub unsafe fn FPParameterCount(this: *const Self) -> usize {
        if !(*(this as *mut Self)).fp_param_count_.__Cr_to_bool_const_b2e93() {
            Self::ComputeParamCounts(this);
        }
        *__Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut (*(this as *mut Self)).fp_param_count_)
    }

    /// The number of stack parameter slots to the call.
    #[inline]
    pub unsafe fn ParameterSlotCount(this: *const Self) -> usize { (*this).param_slot_count_ }

    /// The number of stack return value slots from the call.
    #[inline]
    pub unsafe fn ReturnSlotCount(this: *const Self) -> usize { (*this).return_slot_count_ }

    /// The expected formal parameter count of the target JSFunction. It's used
    /// for ensuring that potentially adapted number of arguments pushed on the
    /// stack matches the target function's parameter count read from the dispatch
    /// table entry (V8 sandbox only).
    #[inline]
    pub unsafe fn expected_parameter_count(this: *const Self) -> u16 { (*this).expected_parameter_count_ }

    /// The number of parameters to the JS function call.
    #[inline]
    pub unsafe fn JSParameterCount(this: *const Self) -> usize { (*this).param_slot_count_ }

    /// The total number of inputs to this call, which includes the target,
    /// receiver, context, etc.
    /// TODO(titzer): this should input the framestate input too.
    #[inline]
    pub unsafe fn InputCount(this: *const Self) -> usize {
        1usize.wrapping_add(Signature::<LinkageLocation>::parameter_count((*this).location_sig_))
    }

    #[inline]
    pub unsafe fn FrameStateCount(this: *const Self) -> usize {
        (if Self::NeedsFrameState(this) { 1i32 } else { 0i32 }) as usize
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<u32, u32> { (*this).flags_ }

    #[inline]
    pub unsafe fn NeedsFrameState(this: *const Self) -> bool {
        base_op_and_T_T_26ac5(Self::flags(this), Self::kNeedsFrameState).to_u32() != 0
    }

    #[inline]
    pub unsafe fn InitializeRootRegister(this: *const Self) -> bool {
        base_op_and_T_T_26ac5(Self::flags(this), Self::kInitializeRootRegister).to_u32() != 0
    }

    #[inline]
    pub unsafe fn NeedsCallerSavedRegisters(this: *const Self) -> bool {
        base_op_and_T_T_26ac5(Self::flags(this), Self::kCallerSavedRegisters).to_u32() != 0
    }

    #[inline]
    pub unsafe fn NeedsCallerSavedFPRegisters(this: *const Self) -> bool {
        base_op_and_T_T_26ac5(Self::flags(this), Self::kCallerSavedFPRegisters).to_u32() != 0
    }

    #[inline]
    pub unsafe fn IsTailCallForTierUp(this: *const Self) -> bool {
        base_op_and_T_T_26ac5(Self::flags(this), Self::kIsTailCallForTierUp).to_u32() != 0
    }

    #[inline]
    pub unsafe fn GetReturnLocation(this: *const Self, index: usize) -> LinkageLocation {
        Signature::<LinkageLocation>::GetReturn((*this).location_sig_, index)
    }

    #[inline]
    pub unsafe fn GetInputLocation(this: *const Self, index: usize) -> LinkageLocation {
        if index == 0 {
            return (*this).target_loc_;
        }
        Signature::<LinkageLocation>::GetParam((*this).location_sig_, index.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn GetReturnType(this: *const Self, index: usize) -> MachineType {
        Signature::<LinkageLocation>::GetReturn((*this).location_sig_, index).GetType()
    }

    #[inline]
    pub unsafe fn GetInputType(this: *const Self, index: usize) -> MachineType {
        if index == 0 {
            return (*this).target_type_;
        }
        Signature::<LinkageLocation>::GetParam((*this).location_sig_, index.wrapping_sub(1)).GetType()
    }

    #[inline]
    pub unsafe fn GetParameterType(this: *const Self, index: usize) -> MachineType {
        Signature::<LinkageLocation>::GetParam((*this).location_sig_, index).GetType()
    }

    /// Operator properties describe how this call can be optimized, if at all.
    #[inline]
    pub unsafe fn properties(this: *const Self) -> Flags<u8, u8> { (*this).properties_ }

    /// Get the callee-saved registers, if any, across this call.
    #[inline]
    pub unsafe fn CalleeSavedRegisters(this: *const Self) -> RegListBase<Register> { (*this).callee_saved_registers_ }

    /// Get the callee-saved FP registers, if any, across this call.
    #[inline]
    pub unsafe fn CalleeSavedFPRegisters(this: *const Self) -> RegListBase<XMMRegister> {
        (*this).callee_saved_fp_registers_
    }

    #[inline]
    pub unsafe fn debug_name(this: *const Self) -> *const i8 { (*this).debug_name_ }

    #[inline]
    pub unsafe fn AllocatableRegisters(this: *const Self) -> RegListBase<Register> { (*this).allocatable_registers_ }

    #[inline]
    pub unsafe fn HasRestrictedAllocatableRegisters(this: *const Self) -> bool {
        !(*this).allocatable_registers_.is_empty()
    }

    #[inline]
    pub unsafe fn runtime_function_id(this: *const Self) -> __Cr_optional_15d95<i32> { (*this).runtime_function_id_ }
}

#[inline]
pub unsafe fn op_not(val: CallDescriptor_Flag) -> Flags<u32, u32> {
    Flags::<u32, u32>::base_new_T_a7beb(val).base_op_not_const_0d4b9()
}

/// Defines the linkage for a compilation, including the calling conventions
/// for incoming parameters and return value(s) as well as the outgoing calling
/// convention for any kind of call. Linkage is generally architecture-specific.
///
/// Can be used to translate {arg_index} (i.e. index of the call node input) as
/// well as {param_index} (i.e. as stored in parameter nodes) into an operator
/// representing the architecture-specific location. The following call node
/// layouts are supported (where {n} is the number of value inputs):
///
///                        #0          #1     #2     [...]             #n
/// Call[CodeStub]         code,       arg 1, arg 2, [...],            context
/// Call[JSFunction]       function,   rcvr,  arg 1, [...], new, #arg, context
/// Call[Runtime]          CEntry,     arg 1, arg 2, [...], fun, #arg, context
/// Call[BytecodeDispatch] address,    arg 1, arg 2, [...]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Linkage {
    pub incoming_: *mut CallDescriptor,
}

impl Linkage {
    #[inline]
    pub unsafe fn new(incoming: *mut CallDescriptor) -> Self { Self { incoming_: incoming } }

    /// The call descriptor for this compilation unit describes the locations
    /// of incoming parameters and the outgoing return value(s).
    #[inline]
    pub unsafe fn GetIncomingDescriptor(this: *const Self) -> *mut CallDescriptor { (*this).incoming_ }

    #[inline]
    pub unsafe fn GetJSCallDescriptor(
        zone: *mut Zone,
        is_osr: bool,
        js_parameter_count: i32,
        flags: Flags<u32, u32>,
        properties: Flags<u8, u8>,
    ) -> *mut CallDescriptor {
        Self::GetJSCallDescriptor_u16(zone, is_osr, js_parameter_count, js_parameter_count as u16, flags, properties)
    }

    /// Get the location of an (incoming) parameter to this function.
    #[inline]
    pub unsafe fn GetParameterLocation(this: *const Self, index: i32) -> LinkageLocation {
        // + 1 to skip target.
        CallDescriptor::GetInputLocation((*this).incoming_, index.wrapping_add(1) as usize)
    }

    /// Get the machine type of an (incoming) parameter to this function.
    #[inline]
    pub unsafe fn GetParameterType(this: *const Self, index: i32) -> MachineType {
        // + 1 to skip target.
        CallDescriptor::GetInputType((*this).incoming_, index.wrapping_add(1) as usize)
    }

    /// Get the location where this function should place its return value.
    #[inline]
    pub unsafe fn GetReturnLocation(this: *const Self, index: usize) -> LinkageLocation {
        CallDescriptor::GetReturnLocation((*this).incoming_, index)
    }

    /// Get the machine type of this function's return value.
    #[inline]
    pub unsafe fn GetReturnType(this: *const Self, index: usize) -> MachineType {
        CallDescriptor::GetReturnType((*this).incoming_, index)
    }

    /// A special {Parameter} index for JSCalls that represents the new target.
    #[inline]
    pub unsafe fn GetJSCallNewTargetParamIndex(parameter_count: i32) -> i32 { parameter_count }

    /// A special {Parameter} index for JSCalls that represents the argument count.
    #[inline]
    pub unsafe fn GetJSCallArgCountParamIndex(parameter_count: i32) -> i32 {
        Self::GetJSCallNewTargetParamIndex(parameter_count).wrapping_add(1)
    }

    /// A special {Parameter} index for JSCalls that represents the dispatch
    /// handle.
    #[inline]
    pub unsafe fn GetJSCallDispatchHandleParamIndex(parameter_count: i32) -> i32 {
        Self::GetJSCallArgCountParamIndex(parameter_count).wrapping_add(1)
    }

    /// A special {Parameter} index for JSCalls that represents the context.
    #[inline]
    pub unsafe fn GetJSCallContextParamIndex(parameter_count: i32) -> i32 {
        Self::GetJSCallDispatchHandleParamIndex(parameter_count).wrapping_add(1)
    }

    /// A special {Parameter} index for JSCalls that represents the closure.
    pub const kJSCallClosureParamIndex: i32 = kJSCallClosureParameterIndex;

    /// A special {OsrValue} index to indicate the context spill slot.
    pub const kOsrContextSpillSlotIndex: i32 = -1;

    /// A special {OsrValue} index to indicate the accumulator register.
    pub const kOsrAccumulatorRegisterIndex: i32 = -1;
}
