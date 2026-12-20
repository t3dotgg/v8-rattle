// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/deopt-data.h

use crate::src::base::small_vector::{
    SmallVector_Instr_32, SmallVector_MachineType_32, SmallVector_OpIndex_32, SmallVector_u32_16,
};
use crate::src::base::vector::{
    VectorOf_SmallVector_Instr_32_ref, VectorOf_SmallVector_MachineType_32_ref, VectorOf_SmallVector_OpIndex_32_ref,
    Vector_Instr, Vector_MachineType, Vector_const_Instr, Vector_const_MachineType, Vector_const_OpIndex,
    Vector_const_u32, Vector_u32, base_VectorOf_SmallVector_u32_16_ref_SmallVector_u32_16_ref_256_6127c,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::CreateArgumentsType;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::turboshaft::index::{OpIndex, V_AnyFrameState};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateData {
    pub frame_state_info: *const FrameStateInfo,
    pub instructions: Vector_Instr,
    pub machine_types: Vector_MachineType,
    pub int_operands: Vector_u32,
}

// The data is encoded as a pre-traversal of a tree.
pub type FrameStateData_Instr = u8;
pub mod frame_state_data_instr {
    pub const kInput: u8 = 0;
    pub const kUnusedRegister: u8 = 1;
    pub const kDematerializedObject: u8 = 2;
    pub const kDematerializedObjectReference: u8 = 3;
    pub const kArgumentsElements: u8 = 4;
    pub const kArgumentsLength: u8 = 5;
    pub const kRestLength: u8 = 6;
    pub const kDematerializedStringConcat: u8 = 7;
    pub const kDematerializedStringConcatReference: u8 = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateData_Builder {
    pub instructions_: SmallVector_Instr_32,
    pub machine_types_: SmallVector_MachineType_32,
    pub int_operands_: SmallVector_u32_16,
    pub inputs_: SmallVector_OpIndex_32,
    pub inlined_: bool,
}

impl rt::Destroy for FrameStateData_Builder {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameStateData_Builder) { FrameStateData_Builder::dtor(this) }
}

impl FrameStateData_Builder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SmallVector_Instr_32::ctor(&raw mut (*this).instructions_);
        SmallVector_MachineType_32::ctor(&raw mut (*this).machine_types_);
        SmallVector_u32_16::ctor(&raw mut (*this).int_operands_);
        SmallVector_OpIndex_32::ctor(&raw mut (*this).inputs_);
        (*this).inlined_ = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_OpIndex_32::dtor(&raw mut (*this).inputs_);
        SmallVector_u32_16::dtor(&raw mut (*this).int_operands_);
        SmallVector_MachineType_32::dtor(&raw mut (*this).machine_types_);
        SmallVector_Instr_32::dtor(&raw mut (*this).instructions_);
    }

    #[inline]
    pub unsafe fn AddParentFrameState(this: *mut Self, parent: V_AnyFrameState) {
        (*this).inlined_ = true;
        SmallVector_OpIndex_32::push_back(&raw mut (*this).inputs_, parent.base);
    }

    #[inline]
    pub unsafe fn AddInput(this: *mut Self, type_: MachineType, input: OpIndex) {
        SmallVector_Instr_32::push_back(&raw mut (*this).instructions_, frame_state_data_instr::kInput);
        SmallVector_MachineType_32::push_back(&raw mut (*this).machine_types_, type_);
        SmallVector_OpIndex_32::push_back(&raw mut (*this).inputs_, input);
    }

    #[inline]
    pub unsafe fn AddUnusedRegister(this: *mut Self) {
        SmallVector_Instr_32::push_back(&raw mut (*this).instructions_, frame_state_data_instr::kUnusedRegister);
    }

    #[inline]
    pub unsafe fn AddDematerializedObjectReference(this: *mut Self, id: u32) {
        SmallVector_Instr_32::push_back(
            &raw mut (*this).instructions_,
            frame_state_data_instr::kDematerializedObjectReference,
        );
        SmallVector_u32_16::push_back(&raw mut (*this).int_operands_, id);
    }

    #[inline]
    pub unsafe fn AddDematerializedObject(this: *mut Self, id: u32, field_count: u32) {
        SmallVector_Instr_32::push_back(&raw mut (*this).instructions_, frame_state_data_instr::kDematerializedObject);
        SmallVector_u32_16::push_back(&raw mut (*this).int_operands_, id);
        SmallVector_u32_16::push_back(&raw mut (*this).int_operands_, field_count);
    }

    #[inline]
    pub unsafe fn AddDematerializedStringConcat(this: *mut Self, id: u32) {
        SmallVector_Instr_32::push_back(
            &raw mut (*this).instructions_,
            frame_state_data_instr::kDematerializedStringConcat,
        );
        SmallVector_u32_16::push_back(&raw mut (*this).int_operands_, id);
    }

    #[inline]
    pub unsafe fn AddDematerializedStringConcatReference(this: *mut Self, id: u32) {
        SmallVector_Instr_32::push_back(
            &raw mut (*this).instructions_,
            frame_state_data_instr::kDematerializedStringConcatReference,
        );
        SmallVector_u32_16::push_back(&raw mut (*this).int_operands_, id);
    }

    #[inline]
    pub unsafe fn AddArgumentsElements(this: *mut Self, type_: CreateArgumentsType) {
        SmallVector_Instr_32::push_back(&raw mut (*this).instructions_, frame_state_data_instr::kArgumentsElements);
        SmallVector_u32_16::push_back(&raw mut (*this).int_operands_, type_ as u32);
    }

    #[inline]
    pub unsafe fn AddArgumentsLength(this: *mut Self) {
        SmallVector_Instr_32::push_back(&raw mut (*this).instructions_, frame_state_data_instr::kArgumentsLength);
    }

    #[inline]
    pub unsafe fn AddRestLength(this: *mut Self) {
        SmallVector_Instr_32::push_back(&raw mut (*this).instructions_, frame_state_data_instr::kRestLength);
    }

    #[inline]
    pub unsafe fn AllocateFrameStateData(
        this: *mut Self,
        info: *const FrameStateInfo,
        zone: *mut Zone,
    ) -> *const FrameStateData {
        Zone::New_FrameStateData_FrameStateData(
            zone,
            &mut FrameStateData {
                frame_state_info: info,
                instructions: Zone::CloneVector_Instr_Instr_array(
                    zone,
                    VectorOf_SmallVector_Instr_32_ref(&raw mut (*this).instructions_),
                ),
                machine_types: Zone::CloneVector_MachineType_MachineType_array(
                    zone,
                    VectorOf_SmallVector_MachineType_32_ref(&raw mut (*this).machine_types_),
                ),
                int_operands: Zone::CloneVector_u32_u32_array(
                    zone,
                    base_VectorOf_SmallVector_u32_16_ref_SmallVector_u32_16_ref_256_6127c(
                        &raw mut (*this).int_operands_,
                    ),
                ),
            },
        )
    }

    #[inline]
    pub unsafe fn Inputs(this: *mut Self) -> Vector_const_OpIndex {
        VectorOf_SmallVector_OpIndex_32_ref(&raw mut (*this).inputs_).to_Vector_const_OpIndex_OpIndex()
    }

    #[inline]
    pub unsafe fn inlined(this: *const Self) -> bool { (*this).inlined_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateData_Iterator_ {
    pub instructions: Vector_const_Instr,
    pub machine_types: Vector_const_MachineType,
    pub int_operands: Vector_const_u32,
    pub inputs: Vector_const_OpIndex,
}

impl FrameStateData_Iterator_ {
    #[inline]
    pub unsafe fn has_more(this: *const Self) -> bool { !(*this).instructions.empty() }

    #[inline]
    pub unsafe fn current_instr(this: *mut Self) -> FrameStateData_Instr { *(*this).instructions.op_index(0) }

    #[inline]
    pub unsafe fn ConsumeInput(this: *mut Self, machine_type: *mut MachineType, input: *mut OpIndex) {
        Vector_const_Instr::op_add_assign(&raw mut (*this).instructions, 1);
        *machine_type = *(*this).machine_types.op_index(0);
        Vector_const_MachineType::op_add_assign(&raw mut (*this).machine_types, 1);
        *input = *(*this).inputs.op_index(0);
        Vector_const_OpIndex::op_add_assign(&raw mut (*this).inputs, 1);
    }

    #[inline]
    pub unsafe fn ConsumeUnusedRegister(this: *mut Self) {
        Vector_const_Instr::op_add_assign(&raw mut (*this).instructions, 1);
    }

    #[inline]
    pub unsafe fn ConsumeDematerializedObject(this: *mut Self, id: *mut u32, field_count: *mut u32) {
        Vector_const_Instr::op_add_assign(&raw mut (*this).instructions, 1);
        *id = *(*this).int_operands.op_index(0);
        *field_count = *(*this).int_operands.op_index(1);
        Vector_const_u32::op_add_assign(&raw mut (*this).int_operands, 2);
    }

    #[inline]
    pub unsafe fn ConsumeDematerializedObjectReference(this: *mut Self, id: *mut u32) {
        Vector_const_Instr::op_add_assign(&raw mut (*this).instructions, 1);
        *id = *(*this).int_operands.op_index(0);
        Vector_const_u32::op_add_assign(&raw mut (*this).int_operands, 1);
    }

    #[inline]
    pub unsafe fn ConsumeDematerializedStringConcat(this: *mut Self, id: *mut u32) {
        Vector_const_Instr::op_add_assign(&raw mut (*this).instructions, 1);
        *id = *(*this).int_operands.op_index(0);
        Vector_const_u32::op_add_assign(&raw mut (*this).int_operands, 1);
    }

    #[inline]
    pub unsafe fn ConsumeDematerializedStringConcatReference(this: *mut Self, id: *mut u32) {
        Vector_const_Instr::op_add_assign(&raw mut (*this).instructions, 1);
        *id = *(*this).int_operands.op_index(0);
        Vector_const_u32::op_add_assign(&raw mut (*this).int_operands, 1);
    }

    #[inline]
    pub unsafe fn ConsumeArgumentsElements(this: *mut Self, type_: *mut CreateArgumentsType) {
        Vector_const_Instr::op_add_assign(&raw mut (*this).instructions, 1);
        *type_ = *(*this).int_operands.op_index(0) as CreateArgumentsType;
        Vector_const_u32::op_add_assign(&raw mut (*this).int_operands, 1);
    }

    #[inline]
    pub unsafe fn ConsumeArgumentsLength(this: *mut Self) {
        Vector_const_Instr::op_add_assign(&raw mut (*this).instructions, 1);
    }

    #[inline]
    pub unsafe fn ConsumeRestLength(this: *mut Self) {
        Vector_const_Instr::op_add_assign(&raw mut (*this).instructions, 1);
    }
}

impl FrameStateData {
    #[inline]
    pub unsafe fn iterator(this: *const Self, state_values: Vector_const_OpIndex) -> FrameStateData_Iterator_ {
        FrameStateData_Iterator_ {
            instructions: (*this).instructions.to_Vector_const_Instr_Instr(),
            machine_types: (*this).machine_types.to_Vector_const_MachineType_MachineType(),
            int_operands: (*this).int_operands.to_Vector_const_u32_u32(),
            inputs: state_values,
        }
    }
}

#[inline]
pub unsafe fn op_eq(lhs: *const FrameStateData, rhs: *const FrameStateData) -> bool {
    crate::src::compiler::frame_states::op_eq((*lhs).frame_state_info, (*rhs).frame_state_info)
        && (*lhs).instructions.op_eq((*rhs).instructions)
        && (*lhs).machine_types.op_eq((*rhs).machine_types)
        && (*lhs).int_operands.op_eq((*rhs).int_operands)
}
