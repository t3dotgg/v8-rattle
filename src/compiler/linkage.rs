// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/linkage.cc, src/compiler/linkage.h

use crate::lib::__optional::optional::optional_usize;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::{CmpLTImpl_i32_i32, CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::codegen::interface_descriptors::{CallInterfaceDescriptor, stack_argument_order};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{IsFloatingPoint, MachineType, machine_representation};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register::AddArgumentPaddingSlots;
use crate::src::codegen::reglist_base::{RegListBase_Register, RegListBase_XMMRegister};
use crate::src::codegen::signature::{LocationSignature, MachineSignature, SignatureBuilder_8166};
use crate::src::codegen::x64::register_x64::{
    Register, XMMRegister, kContextRegister, kJSFunctionRegister, kJavaScriptCallArgCountRegister,
    kJavaScriptCallDispatchHandleRegister, kJavaScriptCallNewTargetRegister, kReturnRegister0, kReturnRegister1,
    kReturnRegister2, kRuntimeCallArgCountRegister, kRuntimeCallFunctionRegister, kWasmImplicitArgRegister,
};
use crate::src::common::globals::{
    StubCallMode, kInvalidWasmSignatureHash, kInvalidWasmSignatureHash_, kJSCallClosureParameterIndex, kMaxInt,
    stub_call_mode,
};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::wasm_compiler_definitions::BuildLocations_MachineType;
use crate::src::copies::base::flags::{
    Flags_Property_u8, base_Flags_Flag_u32_e813d, base_op_and_Flags_Flag_u32_ref_Flag_5cbf9,
    base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_d9d9e,
};
use crate::src::copies::lib::__optional::optional::optional_FunctionId;
use crate::src::copies::lib::__vector::vector::vector_MachineType;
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

// Offsets from callee to caller frame, in slots.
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
    pub unsafe fn GetMachineSignature(this: *const Self, zone: *mut Zone) -> *mut MachineSignature {
        let mut param_count = Self::ParameterCount(this);
        let mut return_count = Self::ReturnCount(this);
        let mut types = Zone::AllocateArray_MachineType_MachineType_array(zone, param_count.wrapping_add(return_count));
        let mut current: i32 = 0;
        let mut i: usize = 0;
        while i < return_count {
            *types.offset(current as isize) = Self::GetReturnType(this, i);
            current = current.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < param_count {
            *types.offset(current as isize) = Self::GetParameterType(this, i);
            current = current.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        Zone::New_MachineSignature_e888(zone, &raw mut return_count, &raw mut param_count, &raw mut types)
    }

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
        let stack_param_delta: i32 = callee_slots_above_sp.wrapping_sub(tail_caller_slots_above_sp);
        stack_param_delta
    }

    pub unsafe fn GetOffsetToFirstUnusedStackSlot(this: *const Self) -> i32 {
        let mut offset: i32 = kFirstCallerSlotOffset;
        let mut i: usize = 0;
        while i < Self::InputCount(this) {
            let operand = Self::GetInputLocation(this, i);
            if !operand.IsRegister() {
                let slot_offset: i32 = operand.GetLocation().wrapping_neg();
                offset = offset.max(slot_offset.wrapping_add(operand.GetSizeInPointers()));
            }
            i = i.wrapping_add(1);
        }
        offset
    }

    pub unsafe fn GetOffsetToReturns(this: *const Self) -> i32 {
        // Find the return slot with the least offset relative to the callee.
        let mut offset: i32 = kNoCallerSlotOffset;
        let mut i: usize = 0;
        while i < Self::ReturnCount(this) {
            let operand = Self::GetReturnLocation(this, i);
            if !operand.IsRegister() {
                let slot_offset: i32 = operand.GetLocation().wrapping_neg();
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
        let last_argument_slot: i32 = Self::GetOffsetToFirstUnusedStackSlot(this).wrapping_sub(1);
        offset = AddArgumentPaddingSlots(last_argument_slot);
        offset
    }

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
                    let slot_offset: i32 = operand.GetLocation().wrapping_neg().wrapping_sub(1);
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
        let stack_returns_delta: i32 = Self::GetOffsetToReturns(this).wrapping_sub(Self::GetOffsetToReturns(callee));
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

    // TODO(jkummerow, sigurds): Arguably frame size calculation should be
    // keyed on code/frame type, not on CallDescriptor kind. Think about a
    // good way to organize this logic.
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
        optional_usize::op_assign_i32_0(&raw mut (*(this as *mut Self)).gp_param_count_, 0);
        optional_usize::op_assign_i32_0(&raw mut (*(this as *mut Self)).fp_param_count_, 0);
        let mut i: usize = 0;
        while i < Self::ParameterCount(this) {
            if IsFloatingPoint(Self::GetParameterType(this, i).representation()) {
                let p_1 = optional_usize::value(&raw mut (*(this as *mut Self)).fp_param_count_);
                *p_1 = (*p_1).wrapping_add(1);
            } else {
                let p_2 = optional_usize::value(&raw mut (*(this as *mut Self)).gp_param_count_);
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
    let extra_callable_param: bool =
        CallDescriptor::GetInputLocation(call_descriptor, CallDescriptor::InputCount(call_descriptor).wrapping_sub(1))
            .op_eq(LinkageLocation::ForRegister(kJSFunctionRegister.base.code() as i32, MachineType::TaggedPointer()));
    let mut return_count = CallDescriptor::ReturnCount(call_descriptor);
    // To recover the function parameter count, disregard the instance parameter,
    // and the extra callable parameter if present.
    let mut parameter_count: usize = CallDescriptor::ParameterCount(call_descriptor)
        .wrapping_sub(if extra_callable_param { 2i32 } else { 1i32 } as usize);
    // Precompute if the descriptor contains {from}.
    let mut needs_change: bool = false;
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
                vector_MachineType::push_back(&raw mut reps, &raw const to);
            }
            return_count = return_count.wrapping_add(num_replacements.wrapping_sub(1));
        } else {
            vector_MachineType::push_back(&raw mut reps, &raw const initial_type);
        }
        i = i.wrapping_add(1);
    }
    // Disregard the instance (first) parameter.
    let mut i: usize = 1;
    let limit: usize = parameter_count.wrapping_add(1);
    while i < limit {
        let initial_type = CallDescriptor::GetParameterType(call_descriptor, i);
        if initial_type.op_eq(from) {
            for _ in 0..num_replacements {
                vector_MachineType::push_back(&raw mut reps, &raw const to);
            }
            parameter_count = parameter_count.wrapping_add(num_replacements.wrapping_sub(1));
        } else {
            vector_MachineType::push_back(&raw mut reps, &raw const initial_type);
        }
        i = i.wrapping_add(1);
    }
    let sig = MachineSignature::new(return_count, parameter_count, vector_MachineType::data(&raw mut reps));
    let mut parameter_slots: i32 = 0;
    let mut return_slots: i32 = 0;
    let mut location_sig = BuildLocations_MachineType(
        zone,
        &raw const sig,
        extra_callable_param,
        &raw mut parameter_slots,
        &raw mut return_slots,
    );
    Zone::New_CallDescriptor_95ec(
        zone,
        &mut CallDescriptor::kind(call_descriptor),
        &mut CallDescriptor::tag(call_descriptor),
        &mut CallDescriptor::GetInputType(call_descriptor, 0),
        &mut CallDescriptor::GetInputLocation(call_descriptor, 0),
        &raw mut location_sig,
        &raw mut parameter_slots,
        &mut CallDescriptor::properties(call_descriptor),
        &mut CallDescriptor::CalleeSavedRegisters(call_descriptor),
        &mut CallDescriptor::CalleeSavedFPRegisters(call_descriptor),
        &mut CallDescriptor::flags(call_descriptor),
        &mut CallDescriptor::debug_name(call_descriptor),
        &mut CallDescriptor::AllocatableRegisters(call_descriptor),
        &raw mut return_slots,
        &mut if CallDescriptor::IsIndirectWasmFunctionCall(call_descriptor) {
            CallDescriptor::signature_hash(call_descriptor)
        } else {
            kInvalidWasmSignatureHash
        },
    )
}

pub unsafe fn GetI32WasmCallDescriptor(zone: *mut Zone, call_descriptor: *const CallDescriptor) -> *mut CallDescriptor {
    ReplaceTypeInCallDescriptorWith(zone, call_descriptor, 2, MachineType::Int64(), MachineType::Int32())
}

impl Linkage {
    pub unsafe fn ComputeIncoming(zone: *mut Zone, info: *mut OptimizedCompilationInfo) -> *mut CallDescriptor {
        if !OptimizedCompilationInfo::closure(info).base.is_null() {
            return Self::GetJSCallDescriptor(
                zone,
                OptimizedCompilationInfo::is_osr(info),
                BytecodeArray::parameter_count(OptimizedCompilationInfo::bytecode_array(info).op_arrow().op_arrow())
                    as i32,
                base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
                Flags_Property_u8::new_Property(Operator::kNoProperties),
            );
        }
        std::ptr::null_mut::<CallDescriptor>()
    }

    // static
    pub unsafe fn NeedsFrameStateInput(function: Runtime_FunctionId) -> bool {
        match function {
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
        properties: Flags_Property_u8,
        mut flags: base_Flags_Flag_u32_e813d,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> *mut CallDescriptor {
        let function = Runtime::FunctionForId(function_id);
        let return_count = (*function).result_size as i32;
        let debug_name = (*function).name;
        if !*LazyDeoptOnThrow::to_bool_ref(&raw const lazy_deopt_on_throw) && !Self::NeedsFrameStateInput(function_id) {
            flags = base_op_and_Flags_Flag_u32_ref_Flags_Flag_u32_ref_d9d9e(
                flags,
                op_not(CallDescriptor::kNeedsFrameState),
            );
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
        (*descriptor).runtime_function_id_ = optional_FunctionId::new_FunctionId_ref_0(function_id);
        descriptor
    }

    pub unsafe fn GetCPPBuiltinCallDescriptor(
        zone: *mut Zone,
        js_parameter_count: i32,
        debug_name: *const i8,
        properties: Flags_Property_u8,
        flags: base_Flags_Flag_u32_e813d,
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
        mut stack_parameter_count: i32,
        mut debug_name: *const i8,
        mut properties: Flags_Property_u8,
        mut flags: base_Flags_Flag_u32_e813d,
        mut entrypoint_tag: CodeEntrypointTag,
    ) -> *mut CallDescriptor {
        let function_count: usize = 1;
        let num_args_count: usize = 1;
        let context_count: usize = 1;
        let parameter_count: usize = function_count
            .wrapping_add(stack_parameter_count as usize)
            .wrapping_add(num_args_count)
            .wrapping_add(context_count);
        let mut locations = SignatureBuilder_8166::new_Zone(zone, return_count as usize, parameter_count);
        // Add returns.
        if locations.return_count_ > 0 {
            SignatureBuilder_8166::AddReturn(&raw mut locations, regloc(kReturnRegister0, MachineType::AnyTagged()));
        }
        if locations.return_count_ > 1 {
            SignatureBuilder_8166::AddReturn(&raw mut locations, regloc(kReturnRegister1, MachineType::AnyTagged()));
        }
        if locations.return_count_ > 2 {
            SignatureBuilder_8166::AddReturn(&raw mut locations, regloc(kReturnRegister2, MachineType::AnyTagged()));
        }
        // All parameters for the runtime function go on the stack.
        let mut i: i32 = 0;
        while i < stack_parameter_count {
            // Convert [0..stack_param_count) to [-stack_param_count, 0) while also
            // reversing the order (argument #0 goes to sp[stack_param_count - 1]).
            let stack_slot: i32 = i.wrapping_sub(stack_parameter_count);
            SignatureBuilder_8166::AddParam(
                &raw mut locations,
                LinkageLocation::ForCallerFrameSlot(stack_slot, MachineType::AnyTagged()),
            );
            i = i.wrapping_add(1);
        }
        // Add runtime function itself.
        SignatureBuilder_8166::AddParam(
            &raw mut locations,
            regloc(kRuntimeCallFunctionRegister, MachineType::Pointer()),
        );
        // Add runtime call argument count.
        SignatureBuilder_8166::AddParam(&raw mut locations, regloc(kRuntimeCallArgCountRegister, MachineType::Int32()));
        // Add context.
        SignatureBuilder_8166::AddParam(&raw mut locations, regloc(kContextRegister, MachineType::AnyTagged()));
        // The target for runtime calls is a code object.
        let mut target_type = MachineType::AnyTagged();
        let mut target_loc = LinkageLocation::ForAnyRegister(MachineType::AnyTagged());
        Zone::New_CallDescriptor_ee1d(
            zone,
            &mut CallDescriptor::kCallCodeObject,
            &raw mut entrypoint_tag,
            &raw mut target_type,
            &raw mut target_loc,
            &mut SignatureBuilder_8166::Get(&raw const locations),
            &raw mut stack_parameter_count,
            &raw mut properties,
            kNoCalleeSaved_.p(),
            kNoCalleeSavedFp_.p(),
            &raw mut flags,
            &raw mut debug_name,
        )
    }

    pub unsafe fn GetCEntryStubCallDescriptor_1(
        zone: *mut Zone,
        return_count: i32,
        mut stack_parameter_count: i32,
        mut debug_name: *const i8,
        mut properties: Flags_Property_u8,
        mut flags: base_Flags_Flag_u32_e813d,
        mut entrypoint_tag: CodeEntrypointTag,
    ) -> *mut CallDescriptor {
        let function_count: usize = 1;
        let num_args_count: usize = 1;
        let context_count: usize = 1;
        let parameter_count: usize = function_count
            .wrapping_add(stack_parameter_count as usize)
            .wrapping_add(num_args_count)
            .wrapping_add(context_count);
        let mut locations = SignatureBuilder_8166::new_Zone(zone, return_count as usize, parameter_count);
        // Add returns.
        if locations.return_count_ > 0 {
            SignatureBuilder_8166::AddReturn(&raw mut locations, regloc(kReturnRegister0, MachineType::AnyTagged()));
        }
        if locations.return_count_ > 1 {
            SignatureBuilder_8166::AddReturn(&raw mut locations, regloc(kReturnRegister1, MachineType::AnyTagged()));
        }
        if locations.return_count_ > 2 {
            SignatureBuilder_8166::AddReturn(&raw mut locations, regloc(kReturnRegister2, MachineType::AnyTagged()));
        }
        // All parameters for the runtime function go on the stack.
        let mut i: i32 = 0;
        while i < stack_parameter_count {
            // Convert [0..stack_param_count) to [-stack_param_count, 0) without
            // reversing the order (element #0 goes to sp[0]).
            let stack_slot: i32 = i.wrapping_neg().wrapping_sub(1);
            SignatureBuilder_8166::AddParam(
                &raw mut locations,
                LinkageLocation::ForCallerFrameSlot(stack_slot, MachineType::AnyTagged()),
            );
            i = i.wrapping_add(1);
        }
        // Add runtime function itself.
        SignatureBuilder_8166::AddParam(
            &raw mut locations,
            regloc(kRuntimeCallFunctionRegister, MachineType::Pointer()),
        );
        // Add runtime call argument count.
        SignatureBuilder_8166::AddParam(&raw mut locations, regloc(kRuntimeCallArgCountRegister, MachineType::Int32()));
        // Add context.
        SignatureBuilder_8166::AddParam(&raw mut locations, regloc(kContextRegister, MachineType::AnyTagged()));
        // The target for runtime calls is a code object.
        let mut target_type = MachineType::AnyTagged();
        let mut target_loc = LinkageLocation::ForAnyRegister(MachineType::AnyTagged());
        Zone::New_CallDescriptor_ee1d(
            zone,
            &mut CallDescriptor::kCallCodeObject,
            &raw mut entrypoint_tag,
            &raw mut target_type,
            &raw mut target_loc,
            &mut SignatureBuilder_8166::Get(&raw const locations),
            &raw mut stack_parameter_count,
            &raw mut properties,
            kNoCalleeSaved_.p(),
            kNoCalleeSavedFp_.p(),
            &raw mut flags,
            &raw mut debug_name,
        )
    }

    pub unsafe fn GetJSCallDescriptor_u16(
        zone: *mut Zone,
        is_osr: bool,
        mut js_parameter_count: i32,
        mut expected_parameter_count: u16,
        mut flags: base_Flags_Flag_u32_e813d,
        mut properties: Flags_Property_u8,
    ) -> *mut CallDescriptor {
        let return_count: usize = 1;
        let context_count: usize = 1;
        let new_target_count: usize = 1;
        let num_args_count: usize = 1;
        let dispatch_handle_count: usize = 1;
        let parameter_count: usize = (js_parameter_count as usize)
            .wrapping_add(new_target_count)
            .wrapping_add(num_args_count)
            .wrapping_add(dispatch_handle_count)
            .wrapping_add(context_count);
        let mut locations = SignatureBuilder_8166::new_Zone(zone, return_count, parameter_count);
        // All JS calls have exactly one return value.
        SignatureBuilder_8166::AddReturn(&raw mut locations, regloc(kReturnRegister0, MachineType::AnyTagged()));
        // All parameters to JS calls go on the stack.
        let mut i: i32 = 0;
        while i < js_parameter_count {
            let spill_slot_index: i32 = i.wrapping_neg().wrapping_sub(1);
            SignatureBuilder_8166::AddParam(
                &raw mut locations,
                LinkageLocation::ForCallerFrameSlot(spill_slot_index, MachineType::AnyTagged()),
            );
            i = i.wrapping_add(1);
        }
        // Add JavaScript call new target value.
        SignatureBuilder_8166::AddParam(
            &raw mut locations,
            regloc(kJavaScriptCallNewTargetRegister, MachineType::AnyTagged()),
        );
        // Add JavaScript call argument count.
        SignatureBuilder_8166::AddParam(
            &raw mut locations,
            regloc(kJavaScriptCallArgCountRegister, MachineType::Int32()),
        );
        // Add dispatch handle.
        SignatureBuilder_8166::AddParam(
            &raw mut locations,
            regloc(kJavaScriptCallDispatchHandleRegister, MachineType::Int32()),
        );
        // Add context.
        SignatureBuilder_8166::AddParam(&raw mut locations, regloc(kContextRegister, MachineType::AnyTagged()));
        // The target for JS function calls is the JSFunction object.
        let mut target_type = MachineType::AnyTagged();
        // When entering into an OSR function from unoptimized code the JSFunction
        // is not in a register, but it is on the stack in the marker spill slot.
        // For kind == JSDescKind::kBuiltin, we should still use the regular
        // kJSFunctionRegister, so that frame attribution for stack traces works.
        let mut target_loc: LinkageLocation =
            if is_osr { LinkageLocation::ForSavedCallerFunction() } else { regloc(kJSFunctionRegister, target_type) };
        let mut descriptor_kind: CallDescriptor_Kind = CallDescriptor::kCallJSFunction;
        Zone::New_CallDescriptor_b874(
            zone,
            &raw mut descriptor_kind,
            &mut kJSEntrypointTag,
            &raw mut target_type,
            &raw mut target_loc,
            &mut SignatureBuilder_8166::Get(&raw const locations),
            &raw mut js_parameter_count,
            &raw mut properties,
            kNoCalleeSaved_.p(),
            kNoCalleeSavedFp_.p(),
            &raw mut flags,
            c"js-call".as_ptr() as *const [i8; 8],
            &mut RegListBase_Register::new(),
            &mut 0,
            kInvalidWasmSignatureHash_.p(),
            &raw mut expected_parameter_count,
        )
    }

    // TODO(turbofan): cache call descriptors for code stub calls.
    // TODO(jgruber): Clean up stack parameter count handling. The descriptor
    // already knows the formal stack parameter count and ideally only additional
    // stack parameters should be passed into this method. All call-sites should
    // be audited for correctness (e.g. many used to assume a stack parameter count
    // of 0).
    pub unsafe fn GetStubCallDescriptor(
        zone: *mut Zone,
        descriptor: *const CallInterfaceDescriptor,
        mut stack_parameter_count: i32,
        mut flags: base_Flags_Flag_u32_e813d,
        mut properties: Flags_Property_u8,
        stub_mode: StubCallMode,
    ) -> *mut CallDescriptor {
        let register_parameter_count: i32 = (*descriptor).GetRegisterParameterCount();
        let js_parameter_count: i32 = register_parameter_count.wrapping_add(stack_parameter_count);
        let context_count: i32 = if (*descriptor).HasContextParameter() { 1 } else { 0 };
        let parameter_count = js_parameter_count.wrapping_add(context_count) as usize;
        let return_count: i32 = (*descriptor).GetReturnCount();
        let mut locations = SignatureBuilder_8166::new_Zone(zone, return_count as usize, parameter_count);
        // Add returns.
        for i in 0..return_count {
            let type_: MachineType = (*descriptor).GetReturnType(i);
            if IsFloatingPoint(type_.representation()) {
                let reg: XMMRegister = (*descriptor).GetDoubleRegisterReturn(i);
                SignatureBuilder_8166::AddReturn(&raw mut locations, regloc_XMMRegister(reg, type_));
            } else {
                let reg: Register = (*descriptor).GetRegisterReturn(i);
                SignatureBuilder_8166::AddReturn(&raw mut locations, regloc(reg, type_));
            }
        }
        // Add parameters in registers and on the stack.
        // The first |register_parameter_count| parameters go in registers.
        for i in 0..register_parameter_count {
            let type_: MachineType = (*descriptor).GetParameterType(i);
            if IsFloatingPoint(type_.representation()) {
                let reg: XMMRegister = (*descriptor).GetDoubleRegisterParameter(i);
                SignatureBuilder_8166::AddParam(&raw mut locations, regloc_XMMRegister(reg, type_));
            } else {
                let reg: Register = (*descriptor).GetRegisterParameter(i);
                SignatureBuilder_8166::AddParam(&raw mut locations, regloc(reg, type_));
            }
        }
        // The rest of the parameters go on the stack.
        let descriptor_parameter_count: i32 = (*descriptor).GetParameterCount();
        if (*descriptor).GetStackArgumentOrder() == stack_argument_order::kHighToLow {
            for i in register_parameter_count..js_parameter_count {
                // Convert [0..stack_param_count) to [-stack_param_count, 0) while also
                // reversing the order (argument #0 goes to sp[stack_param_count - 1]).
                let stack_slot: i32 = i.wrapping_sub(register_parameter_count).wrapping_sub(stack_parameter_count);
                SignatureBuilder_8166::AddParam(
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
                let stack_slot: i32 = i.wrapping_sub(register_parameter_count).wrapping_neg().wrapping_sub(1);
                SignatureBuilder_8166::AddParam(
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
            SignatureBuilder_8166::AddParam(&raw mut locations, regloc(kContextRegister, MachineType::AnyTagged()));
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
        let mut allocatable_registers: RegListBase_Register = (*descriptor).allocatable_registers();
        let mut callee_saved_registers: RegListBase_Register = kNoCalleeSaved;
        if (*descriptor).CalleeSaveRegisters() {
            callee_saved_registers = allocatable_registers;
        }
        let mut target_loc = LinkageLocation::ForAnyRegister(target_type);
        Zone::New_CallDescriptor_ca84(
            zone,
            &raw mut kind,
            &mut (*descriptor).tag(),
            &raw mut target_type,
            &raw mut target_loc,
            &mut SignatureBuilder_8166::Get(&raw const locations),
            &raw mut stack_parameter_count,
            &raw mut properties,
            &raw mut callee_saved_registers,
            kNoCalleeSavedFp_.p(),
            &raw mut flags,
            &mut CallInterfaceDescriptor::DebugName(descriptor),
            &raw mut allocatable_registers,
        )
    }

    // static
    pub unsafe fn GetBytecodeDispatchCallDescriptor(
        zone: *mut Zone,
        descriptor: *const CallInterfaceDescriptor,
        mut stack_parameter_count: i32,
    ) -> *mut CallDescriptor {
        let register_parameter_count: i32 = (*descriptor).GetRegisterParameterCount();
        let parameter_count: i32 = register_parameter_count.wrapping_add(stack_parameter_count);
        let mut locations = SignatureBuilder_8166::new_Zone(zone, 1, parameter_count as usize);
        SignatureBuilder_8166::AddReturn(&raw mut locations, regloc(kReturnRegister0, (*descriptor).GetReturnType(0)));
        // Add parameters in registers and on the stack.
        for i in 0..parameter_count {
            if i < register_parameter_count {
                // The first parameters go in registers.
                let reg: Register = (*descriptor).GetRegisterParameter(i);
                let type_: MachineType = (*descriptor).GetParameterType(i);
                SignatureBuilder_8166::AddParam(&raw mut locations, regloc(reg, type_));
            } else {
                // The rest of the parameters go on the stack.
                let stack_slot: i32 = i.wrapping_sub(register_parameter_count).wrapping_sub(stack_parameter_count);
                SignatureBuilder_8166::AddParam(
                    &raw mut locations,
                    LinkageLocation::ForCallerFrameSlot(stack_slot, MachineType::AnyTagged()),
                );
            }
        }
        // The target for interpreter dispatches is a code entry address.
        let mut target_type = MachineType::Pointer();
        let mut target_loc = LinkageLocation::ForAnyRegister(target_type);
        let kFlags = base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kFixedTargetRegister);
        Zone::New_CallDescriptor_c3e2(
            zone,
            &mut CallDescriptor::kCallAddress,
            &mut kBytecodeHandlerEntrypointTag,
            &raw mut target_type,
            &raw mut target_loc,
            &mut SignatureBuilder_8166::Get(&raw const locations),
            &raw mut stack_parameter_count,
            &mut Operator::kNoProperties,
            kNoCalleeSaved_.p(),
            kNoCalleeSavedFp_.p(),
            &raw const kFlags,
            &mut CallInterfaceDescriptor::DebugName(descriptor),
        )
    }

    pub unsafe fn GetOsrValueLocation(this: *const Self, index: i32) -> LinkageLocation {
        rt::check!(CallDescriptor::IsJSFunctionCall((*this).incoming_), V8_Fatal, c"incoming_->IsJSFunctionCall()");
        let parameter_count_with_receiver = CallDescriptor::JSParameterCount((*this).incoming_) as i32;
        let first_stack_slot = OsrHelper::FirstStackSlotIndex(parameter_count_with_receiver.wrapping_sub(1));
        if index == Self::kOsrContextSpillSlotIndex {
            let context_index = Self::GetJSCallContextParamIndex(parameter_count_with_receiver);
            Self::GetParameterLocation(this, context_index)
        } else if index >= first_stack_slot {
            // Local variable stored in this (callee) stack.
            let spill_index: i32 =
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

// TODO(titzer): these constants are necessary due to offset/slot# mismatch
pub const Linkage_GetParameterSecondaryLocation_kJSContextSlot: i32 = 2 + CommonFrameConstants::kCPSlotCount;

pub const Linkage_GetParameterSecondaryLocation_kJSFunctionSlot: i32 = 3 + CommonFrameConstants::kCPSlotCount;

pub const Linkage_GetParameterSecondaryLocation_kWasmInstanceDataSlot: i32 = 3 + CommonFrameConstants::kCPSlotCount;

pub const kNoCalleeSaved: RegListBase_Register = RegListBase_Register { regs_: 0 };

pub static kNoCalleeSaved_: rt::Const<RegListBase_Register> = rt::Const::new(kNoCalleeSaved);

pub const kNoCalleeSavedFp: RegListBase_XMMRegister = RegListBase_XMMRegister { regs_: 0 };

pub static kNoCalleeSavedFp_: rt::Const<RegListBase_XMMRegister> = rt::Const::new(kNoCalleeSavedFp);

// Describes a call to various parts of the compiler. Every call has the notion
// of a "target", which is the first input to the call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallDescriptor {
    pub kind_: CallDescriptor_Kind,
    pub tag_: CodeEntrypointTag,
    pub target_type_: MachineType,
    pub target_loc_: LinkageLocation,
    pub location_sig_: *const LocationSignature,
    pub param_slot_count_: usize,
    pub return_slot_count_: usize,
    pub expected_parameter_count_: u16,
    pub properties_: Flags_Property_u8,
    pub callee_saved_registers_: RegListBase_Register,
    pub callee_saved_fp_registers_: RegListBase_XMMRegister,
    // Non-zero value means restricting the set of allocatable registers for
    // register allocator to use.
    pub allocatable_registers_: RegListBase_Register,
    pub flags_: base_Flags_Flag_u32_e813d,
    pub debug_name_: *const i8,
    pub signature_hash_: usize,
    // If this is a descriptor for a call to a runtime function,
    // {runtime_function_id_} will contain the corresponding ID.
    pub runtime_function_id_: optional_FunctionId,
    pub gp_param_count_: optional_usize,
    pub fp_param_count_: optional_usize,
}

// Describes the kind of this call, which determines the target.
pub type CallDescriptor_Kind = u32;
impl CallDescriptor {
    pub const kCallCodeObject: CallDescriptor_Kind = 0;
    pub const kCallJSFunction: CallDescriptor_Kind = 1;
    pub const kCallAddress: CallDescriptor_Kind = 2;
    pub const kCallWasmCapiFunction: CallDescriptor_Kind = 3;
    pub const kCallWasmFunction: CallDescriptor_Kind = 4;
    pub const kCallWasmFunctionIndirect: CallDescriptor_Kind = 5;
    pub const kCallWasmImportWrapper: CallDescriptor_Kind = 6;
    pub const kResumeWasmContinuation: CallDescriptor_Kind = 7;
    pub const kCallBuiltinPointer: CallDescriptor_Kind = 8;
}

pub type CallDescriptor_Flag = u32;
impl CallDescriptor {
    pub const kNoFlags: CallDescriptor_Flag = 0;
    pub const kNeedsFrameState: CallDescriptor_Flag = 1 << 0;
    pub const kHasExceptionHandler: CallDescriptor_Flag = 1 << 1;
    pub const kInitializeRootRegister: CallDescriptor_Flag = 1 << 2;
    pub const kNoAllocate: CallDescriptor_Flag = 1 << 3;
    pub const kHasEffectHandler: CallDescriptor_Flag = CallDescriptor::kNoAllocate;
    pub const kFixedTargetRegister: CallDescriptor_Flag = 1 << 4;
    pub const kCallerSavedRegisters: CallDescriptor_Flag = 1 << 5;
    pub const kCallerSavedFPRegisters: CallDescriptor_Flag = 1 << 6;
    pub const kIsTailCallForTierUp: CallDescriptor_Flag = 1 << 7;
    pub const kNoFunctionDescriptor: CallDescriptor_Flag = 1 << 8;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: CallDescriptor_Kind,
        tag: CodeEntrypointTag,
        target_type: MachineType,
        target_loc: LinkageLocation,
        location_sig: *mut LocationSignature,
        param_slot_count: usize,
        properties: Flags_Property_u8,
        callee_saved_registers: RegListBase_Register,
        callee_saved_fp_registers: RegListBase_XMMRegister,
        flags: base_Flags_Flag_u32_e813d,
        debug_name: *const i8,
        allocatable_registers: RegListBase_Register,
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
        (*this).runtime_function_id_ = optional_FunctionId::new();
        (*this).gp_param_count_ = optional_usize::new();
        (*this).fp_param_count_ = optional_usize::new();
        if kind as i32 == Self::kCallWasmFunctionIndirect as i32 {
            let _cmp = CmpNEImpl_usize_usize(signature_hash, kInvalidWasmSignatureHash);
            rt::check!(_cmp, V8_Fatal, c"signature_hash != kInvalidWasmSignatureHash");
        }
    }

    // Returns the kind of this call.
    #[inline]
    pub unsafe fn kind(this: *const Self) -> CallDescriptor_Kind { (*this).kind_ }

    // Returns the entrypoint tag for this call.
    #[inline]
    pub unsafe fn tag(this: *const Self) -> CodeEntrypointTag { (*this).tag_ }

    // Returns the entrypoint tag for this call, shifted to the right by
    // kCodeEntrypointTagShift so that it fits into a 32-bit immediate.
    #[inline]
    pub unsafe fn shifted_tag(this: *const Self) -> u32 {
        (*this).tag_.wrapping_shr(kCodeEntrypointTagShift as u32) as u32
    }

    // Returns {true} if this descriptor is a call to a Code object.
    #[inline]
    pub unsafe fn IsCodeObjectCall(this: *const Self) -> bool { (*this).kind_ as i32 == Self::kCallCodeObject as i32 }

    // Returns {true} if this descriptor is a call to a C function.
    #[inline]
    pub unsafe fn IsCFunctionCall(this: *const Self) -> bool { (*this).kind_ as i32 == Self::kCallAddress as i32 }

    // Returns {true} if this descriptor is a call to a JSFunction.
    #[inline]
    pub unsafe fn IsJSFunctionCall(this: *const Self) -> bool { (*this).kind_ as i32 == Self::kCallJSFunction as i32 }

    // Returns {true} if this descriptor is a direct call to a WebAssembly
    // function.
    #[inline]
    pub unsafe fn IsDirectWasmFunctionCall(this: *const Self) -> bool {
        (*this).kind_ as i32 == Self::kCallWasmFunction as i32
    }

    // Returns {true} if this descriptor is a indirect call to a WebAssembly
    // function.
    #[inline]
    pub unsafe fn IsIndirectWasmFunctionCall(this: *const Self) -> bool {
        (*this).kind_ as i32 == Self::kCallWasmFunctionIndirect as i32
    }

    // Returns {true} if this descriptor is either a direct or an indirect call to
    // a WebAssembly function.
    #[inline]
    pub unsafe fn IsAnyWasmFunctionCall(this: *const Self) -> bool {
        Self::IsDirectWasmFunctionCall(this) || Self::IsIndirectWasmFunctionCall(this)
    }

    // Returns {true} if this descriptor is a call to a WebAssembly function.
    #[inline]
    pub unsafe fn IsWasmImportWrapper(this: *const Self) -> bool {
        (*this).kind_ as i32 == Self::kCallWasmImportWrapper as i32
    }

    // Returns {true} if this descriptor is a call to a Wasm C API function.
    #[inline]
    pub unsafe fn IsWasmCapiFunction(this: *const Self) -> bool {
        (*this).kind_ as i32 == Self::kCallWasmCapiFunction as i32
    }

    #[inline]
    pub unsafe fn IsBuiltinPointerCall(this: *const Self) -> bool {
        (*this).kind_ as i32 == Self::kCallBuiltinPointer as i32
    }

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

    // The number of return values from this call.
    #[inline]
    pub unsafe fn ReturnCount(this: *const Self) -> usize { LocationSignature::return_count((*this).location_sig_) }

    // The number of C parameters to this call. The following invariant
    // should hold true:
    // ParameterCount() == GPParameterCount() + FPParameterCount()
    #[inline]
    pub unsafe fn ParameterCount(this: *const Self) -> usize {
        LocationSignature::parameter_count((*this).location_sig_)
    }

    // The number of general purpose C parameters to this call.
    #[inline]
    pub unsafe fn GPParameterCount(this: *const Self) -> usize {
        if !(*(this as *mut Self)).gp_param_count_.__Cr_to_bool_const_8ddb6() {
            Self::ComputeParamCounts(this);
        }
        *optional_usize::value(&raw mut (*(this as *mut Self)).gp_param_count_)
    }

    // The number of floating point C parameters to this call.
    #[inline]
    pub unsafe fn FPParameterCount(this: *const Self) -> usize {
        if !(*(this as *mut Self)).fp_param_count_.__Cr_to_bool_const_8ddb6() {
            Self::ComputeParamCounts(this);
        }
        *optional_usize::value(&raw mut (*(this as *mut Self)).fp_param_count_)
    }

    // The number of stack parameter slots to the call.
    #[inline]
    pub unsafe fn ParameterSlotCount(this: *const Self) -> usize { (*this).param_slot_count_ }

    // The number of stack return value slots from the call.
    #[inline]
    pub unsafe fn ReturnSlotCount(this: *const Self) -> usize { (*this).return_slot_count_ }

    // The expected formal parameter count of the target JSFunction. It's used
    // for ensuring that potentially adapted number of arguments pushed on the
    // stack matches the target function's parameter count read from the dispatch
    // table entry (V8 sandbox only).
    #[inline]
    pub unsafe fn expected_parameter_count(this: *const Self) -> u16 { (*this).expected_parameter_count_ }

    // The number of parameters to the JS function call.
    #[inline]
    pub unsafe fn JSParameterCount(this: *const Self) -> usize { (*this).param_slot_count_ }

    // The total number of inputs to this call, which includes the target,
    // receiver, context, etc.
    // TODO(titzer): this should input the framestate input too.
    #[inline]
    pub unsafe fn InputCount(this: *const Self) -> usize {
        1usize.wrapping_add(LocationSignature::parameter_count((*this).location_sig_))
    }

    #[inline]
    pub unsafe fn FrameStateCount(this: *const Self) -> usize {
        (if Self::NeedsFrameState(this) { 1i32 } else { 0i32 }) as usize
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> base_Flags_Flag_u32_e813d { (*this).flags_ }

    #[inline]
    pub unsafe fn NeedsFrameState(this: *const Self) -> bool {
        base_op_and_Flags_Flag_u32_ref_Flag_5cbf9(Self::flags(this), Self::kNeedsFrameState).to_u32() != 0
    }

    #[inline]
    pub unsafe fn InitializeRootRegister(this: *const Self) -> bool {
        base_op_and_Flags_Flag_u32_ref_Flag_5cbf9(Self::flags(this), Self::kInitializeRootRegister).to_u32() != 0
    }

    #[inline]
    pub unsafe fn NeedsCallerSavedRegisters(this: *const Self) -> bool {
        base_op_and_Flags_Flag_u32_ref_Flag_5cbf9(Self::flags(this), Self::kCallerSavedRegisters).to_u32() != 0
    }

    #[inline]
    pub unsafe fn NeedsCallerSavedFPRegisters(this: *const Self) -> bool {
        base_op_and_Flags_Flag_u32_ref_Flag_5cbf9(Self::flags(this), Self::kCallerSavedFPRegisters).to_u32() != 0
    }

    #[inline]
    pub unsafe fn IsTailCallForTierUp(this: *const Self) -> bool {
        base_op_and_Flags_Flag_u32_ref_Flag_5cbf9(Self::flags(this), Self::kIsTailCallForTierUp).to_u32() != 0
    }

    #[inline]
    pub unsafe fn GetReturnLocation(this: *const Self, index: usize) -> LinkageLocation {
        LocationSignature::GetReturn((*this).location_sig_, index)
    }

    #[inline]
    pub unsafe fn GetInputLocation(this: *const Self, index: usize) -> LinkageLocation {
        if index == 0 {
            return (*this).target_loc_;
        }
        LocationSignature::GetParam((*this).location_sig_, index.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn GetReturnType(this: *const Self, index: usize) -> MachineType {
        LocationSignature::GetReturn((*this).location_sig_, index).GetType()
    }

    #[inline]
    pub unsafe fn GetInputType(this: *const Self, index: usize) -> MachineType {
        if index == 0 {
            return (*this).target_type_;
        }
        LocationSignature::GetParam((*this).location_sig_, index.wrapping_sub(1)).GetType()
    }

    #[inline]
    pub unsafe fn GetParameterType(this: *const Self, index: usize) -> MachineType {
        LocationSignature::GetParam((*this).location_sig_, index).GetType()
    }

    // Operator properties describe how this call can be optimized, if at all.
    #[inline]
    pub unsafe fn properties(this: *const Self) -> Flags_Property_u8 { (*this).properties_ }

    // Get the callee-saved registers, if any, across this call.
    #[inline]
    pub unsafe fn CalleeSavedRegisters(this: *const Self) -> RegListBase_Register { (*this).callee_saved_registers_ }

    // Get the callee-saved FP registers, if any, across this call.
    #[inline]
    pub unsafe fn CalleeSavedFPRegisters(this: *const Self) -> RegListBase_XMMRegister {
        (*this).callee_saved_fp_registers_
    }

    #[inline]
    pub unsafe fn debug_name(this: *const Self) -> *const i8 { (*this).debug_name_ }

    #[inline]
    pub unsafe fn AllocatableRegisters(this: *const Self) -> RegListBase_Register { (*this).allocatable_registers_ }

    #[inline]
    pub unsafe fn HasRestrictedAllocatableRegisters(this: *const Self) -> bool {
        !(*this).allocatable_registers_.is_empty()
    }

    #[inline]
    pub unsafe fn runtime_function_id(this: *const Self) -> optional_FunctionId { (*this).runtime_function_id_ }
}

#[inline]
pub unsafe fn op_not(val: CallDescriptor_Flag) -> base_Flags_Flag_u32_e813d {
    base_Flags_Flag_u32_e813d::new_Flag(val).op_not()
}

// Defines the linkage for a compilation, including the calling conventions
// for incoming parameters and return value(s) as well as the outgoing calling
// convention for any kind of call. Linkage is generally architecture-specific.
//
// Can be used to translate {arg_index} (i.e. index of the call node input) as
// well as {param_index} (i.e. as stored in parameter nodes) into an operator
// representing the architecture-specific location. The following call node
// layouts are supported (where {n} is the number of value inputs):
//
//                        #0          #1     #2     [...]             #n
// Call[CodeStub]         code,       arg 1, arg 2, [...],            context
// Call[JSFunction]       function,   rcvr,  arg 1, [...], new, #arg, context
// Call[Runtime]          CEntry,     arg 1, arg 2, [...], fun, #arg, context
// Call[BytecodeDispatch] address,    arg 1, arg 2, [...]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Linkage {
    pub incoming_: *mut CallDescriptor,
}

impl Linkage {
    #[inline]
    pub unsafe fn new(incoming: *mut CallDescriptor) -> Self { Self { incoming_: incoming } }

    // The call descriptor for this compilation unit describes the locations
    // of incoming parameters and the outgoing return value(s).
    #[inline]
    pub unsafe fn GetIncomingDescriptor(this: *const Self) -> *mut CallDescriptor { (*this).incoming_ }

    #[inline]
    pub unsafe fn GetJSCallDescriptor(
        zone: *mut Zone,
        is_osr: bool,
        js_parameter_count: i32,
        flags: base_Flags_Flag_u32_e813d,
        properties: Flags_Property_u8,
    ) -> *mut CallDescriptor {
        Self::GetJSCallDescriptor_u16(zone, is_osr, js_parameter_count, js_parameter_count as u16, flags, properties)
    }

    // Get the location of an (incoming) parameter to this function.
    #[inline]
    pub unsafe fn GetParameterLocation(this: *const Self, index: i32) -> LinkageLocation {
        CallDescriptor::GetInputLocation((*this).incoming_, index.wrapping_add(1) as usize)
    }

    // Get the machine type of an (incoming) parameter to this function.
    #[inline]
    pub unsafe fn GetParameterType(this: *const Self, index: i32) -> MachineType {
        CallDescriptor::GetInputType((*this).incoming_, index.wrapping_add(1) as usize)
    }

    // Get the location where this function should place its return value.
    #[inline]
    pub unsafe fn GetReturnLocation(this: *const Self, index: usize) -> LinkageLocation {
        CallDescriptor::GetReturnLocation((*this).incoming_, index)
    }

    // Get the machine type of this function's return value.
    #[inline]
    pub unsafe fn GetReturnType(this: *const Self, index: usize) -> MachineType {
        CallDescriptor::GetReturnType((*this).incoming_, index)
    }

    // A special {Parameter} index for JSCalls that represents the new target.
    #[inline]
    pub unsafe fn GetJSCallNewTargetParamIndex(parameter_count: i32) -> i32 { parameter_count }

    // A special {Parameter} index for JSCalls that represents the argument count.
    #[inline]
    pub unsafe fn GetJSCallArgCountParamIndex(parameter_count: i32) -> i32 {
        Self::GetJSCallNewTargetParamIndex(parameter_count).wrapping_add(1)
    }

    // A special {Parameter} index for JSCalls that represents the dispatch
    // handle.
    #[inline]
    pub unsafe fn GetJSCallDispatchHandleParamIndex(parameter_count: i32) -> i32 {
        Self::GetJSCallArgCountParamIndex(parameter_count).wrapping_add(1)
    }

    // A special {Parameter} index for JSCalls that represents the context.
    #[inline]
    pub unsafe fn GetJSCallContextParamIndex(parameter_count: i32) -> i32 {
        Self::GetJSCallDispatchHandleParamIndex(parameter_count).wrapping_add(1)
    }

    // A special {Parameter} index for JSCalls that represents the closure.
    pub const kJSCallClosureParamIndex: i32 = kJSCallClosureParameterIndex;

    // A special {OsrValue} index to indicate the context spill slot.
    pub const kOsrContextSpillSlotIndex: i32 = -1;

    // A special {OsrValue} index to indicate the accumulator register.
    pub const kOsrAccumulatorRegisterIndex: i32 = -1;
}
