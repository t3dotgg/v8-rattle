// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/deopt-data.h

use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ac348, base_kInlineSize_d7631};
use crate::src::base::vector::{base_VectorOf_T_256_5c07f, base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::CreateArgumentsType;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::turboshaft::index::{OpIndex, V_AnyFrameState};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateData {
    pub frame_state_info: *const FrameStateInfo,
    pub instructions: base_Vector_02473<u8>,
    pub machine_types: base_Vector_02473<MachineType>,
    pub int_operands: base_Vector_02473<u32>,
}

/// The data is encoded as a pre-traversal of a tree.
pub type FrameStateData_Instr = u8;
pub mod frame_state_data_instr {
    /// 1 Operand: input machine type
    pub const kInput: u8 = 0;
    pub const kUnusedRegister: u8 = 1;
    /// 2 Operands: id, field_count
    pub const kDematerializedObject: u8 = 2;
    /// 1 Operand: id
    pub const kDematerializedObjectReference: u8 = 3;
    /// 1 Operand: type
    pub const kArgumentsElements: u8 = 4;
    pub const kArgumentsLength: u8 = 5;
    pub const kRestLength: u8 = 6;
    /// 1 Operand: id
    pub const kDematerializedStringConcat: u8 = 7;
    /// TODO(dmercadier): do escape analysis for objects and string-concat in a
    /// single pass, and always use kDematerializedObjectReference rather than
    /// kDematerializedStringConcatReference (and thus remove
    /// kDematerializedStringConcatReference).
    /// 1 Operand: id
    pub const kDematerializedStringConcatReference: u8 = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateData_Builder {
    pub instructions_: base_SmallVector_fb147<u8, 32>,
    pub machine_types_: base_SmallVector_fb147<MachineType, 32>,
    pub int_operands_: base_SmallVector_fb147<u32, 16>,
    pub inputs_: base_SmallVector_fb147<OpIndex, 32>,
    pub inlined_: bool,
}

impl rt::Destroy for FrameStateData_Builder {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameStateData_Builder) { FrameStateData_Builder::dtor(this) }
}

impl FrameStateData_Builder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <base_SmallVector_fb147<u8, 32>>::ctor::<{ base_kInlineSize_ac348 }>(&raw mut (*this).instructions_);
        <base_SmallVector_fb147<MachineType, 32>>::ctor::<{ base_kInlineSize_ac348 }>(&raw mut (*this).machine_types_);
        <base_SmallVector_fb147<u32, 16>>::ctor::<{ base_kInlineSize_d7631 }>(&raw mut (*this).int_operands_);
        <base_SmallVector_fb147<OpIndex, 32>>::ctor::<{ base_kInlineSize_ac348 }>(&raw mut (*this).inputs_);
        (*this).inlined_ = false;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<OpIndex, 32>>::base_dtor_3888b(&raw mut (*this).inputs_);
        <base_SmallVector_fb147<u32, 16>>::base_dtor_3888b(&raw mut (*this).int_operands_);
        <base_SmallVector_fb147<MachineType, 32>>::base_dtor_3888b(&raw mut (*this).machine_types_);
        <base_SmallVector_fb147<u8, 32>>::base_dtor_3888b(&raw mut (*this).instructions_);
    }

    #[inline]
    pub unsafe fn AddParentFrameState(this: *mut Self, parent: V_AnyFrameState) {
        (*this).inlined_ = true;
        <base_SmallVector_fb147<OpIndex, 32>>::base_push_back_T_935c9(&raw mut (*this).inputs_, parent.base);
    }

    #[inline]
    pub unsafe fn AddInput(this: *mut Self, type_: MachineType, input: OpIndex) {
        <base_SmallVector_fb147<u8, 32>>::base_push_back_T_aa061(
            &raw mut (*this).instructions_,
            frame_state_data_instr::kInput,
        );
        <base_SmallVector_fb147<MachineType, 32>>::base_push_back_T_935c9(&raw mut (*this).machine_types_, type_);
        <base_SmallVector_fb147<OpIndex, 32>>::base_push_back_T_935c9(&raw mut (*this).inputs_, input);
    }

    #[inline]
    pub unsafe fn AddUnusedRegister(this: *mut Self) {
        <base_SmallVector_fb147<u8, 32>>::base_push_back_T_aa061(
            &raw mut (*this).instructions_,
            frame_state_data_instr::kUnusedRegister,
        );
    }

    #[inline]
    pub unsafe fn AddDematerializedObjectReference(this: *mut Self, id: u32) {
        <base_SmallVector_fb147<u8, 32>>::base_push_back_T_aa061(
            &raw mut (*this).instructions_,
            frame_state_data_instr::kDematerializedObjectReference,
        );
        <base_SmallVector_fb147<u32, 16>>::base_push_back_T_935c9(&raw mut (*this).int_operands_, id);
    }

    #[inline]
    pub unsafe fn AddDematerializedObject(this: *mut Self, id: u32, field_count: u32) {
        <base_SmallVector_fb147<u8, 32>>::base_push_back_T_aa061(
            &raw mut (*this).instructions_,
            frame_state_data_instr::kDematerializedObject,
        );
        <base_SmallVector_fb147<u32, 16>>::base_push_back_T_935c9(&raw mut (*this).int_operands_, id);
        <base_SmallVector_fb147<u32, 16>>::base_push_back_T_935c9(&raw mut (*this).int_operands_, field_count);
    }

    #[inline]
    pub unsafe fn AddDematerializedStringConcat(this: *mut Self, id: u32) {
        <base_SmallVector_fb147<u8, 32>>::base_push_back_T_aa061(
            &raw mut (*this).instructions_,
            frame_state_data_instr::kDematerializedStringConcat,
        );
        <base_SmallVector_fb147<u32, 16>>::base_push_back_T_935c9(&raw mut (*this).int_operands_, id);
    }

    #[inline]
    pub unsafe fn AddDematerializedStringConcatReference(this: *mut Self, id: u32) {
        <base_SmallVector_fb147<u8, 32>>::base_push_back_T_aa061(
            &raw mut (*this).instructions_,
            frame_state_data_instr::kDematerializedStringConcatReference,
        );
        <base_SmallVector_fb147<u32, 16>>::base_push_back_T_935c9(&raw mut (*this).int_operands_, id);
    }

    #[inline]
    pub unsafe fn AddArgumentsElements(this: *mut Self, type_: CreateArgumentsType) {
        <base_SmallVector_fb147<u8, 32>>::base_push_back_T_aa061(
            &raw mut (*this).instructions_,
            frame_state_data_instr::kArgumentsElements,
        );
        <base_SmallVector_fb147<u32, 16>>::base_push_back_T_935c9(&raw mut (*this).int_operands_, type_ as u32);
    }

    #[inline]
    pub unsafe fn AddArgumentsLength(this: *mut Self) {
        <base_SmallVector_fb147<u8, 32>>::base_push_back_T_aa061(
            &raw mut (*this).instructions_,
            frame_state_data_instr::kArgumentsLength,
        );
    }

    #[inline]
    pub unsafe fn AddRestLength(this: *mut Self) {
        <base_SmallVector_fb147<u8, 32>>::base_push_back_T_aa061(
            &raw mut (*this).instructions_,
            frame_state_data_instr::kRestLength,
        );
    }

    #[inline]
    pub unsafe fn AllocateFrameStateData(
        this: *mut Self,
        info: *const FrameStateInfo,
        zone: *mut Zone,
    ) -> *const FrameStateData {
        Zone::internal_New_T_102_41a51::<FrameStateData>(
            zone,
            FrameStateData {
                frame_state_info: info,
                instructions: Zone::CloneVector_Instr_Instr_array(
                    zone,
                    base_VectorOf_T_256_5c07f::<FrameStateData_Instr, 32>(&raw mut (*this).instructions_),
                ),
                machine_types: Zone::internal_CloneVector_T_149_dd0fb::<MachineType>(
                    zone,
                    base_VectorOf_T_256_5c07f::<MachineType, 32>(&raw mut (*this).machine_types_),
                ),
                int_operands: Zone::internal_CloneVector_T_149_dd0fb::<u32>(
                    zone,
                    base_VectorOf_T_256_5c07f::<u32, 16>(&raw mut (*this).int_operands_),
                ),
            },
        )
    }

    #[inline]
    pub unsafe fn Inputs(this: *mut Self) -> base_Vector_d161b<OpIndex> {
        base_VectorOf_T_256_5c07f::<OpIndex, 32>(&raw mut (*this).inputs_).to_Vector_const_OpIndex_OpIndex()
    }

    #[inline]
    pub unsafe fn inlined(this: *const Self) -> bool { (*this).inlined_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateData_Iterator_ {
    pub instructions: base_Vector_d161b<u8>,
    pub machine_types: base_Vector_d161b<MachineType>,
    pub int_operands: base_Vector_d161b<u32>,
    pub inputs: base_Vector_d161b<OpIndex>,
}

impl FrameStateData_Iterator_ {
    #[inline]
    pub unsafe fn has_more(this: *const Self) -> bool { !(*this).instructions.empty() }

    #[inline]
    pub unsafe fn current_instr(this: *mut Self) -> FrameStateData_Instr { *(*this).instructions.op_index(0) }

    #[inline]
    pub unsafe fn ConsumeInput(this: *mut Self, machine_type: *mut MachineType, input: *mut OpIndex) {
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).instructions, 1);
        *machine_type = *(*this).machine_types.op_index(0);
        base_Vector_d161b::<MachineType>::op_add_assign(&raw mut (*this).machine_types, 1);
        *input = *(*this).inputs.op_index(0);
        base_Vector_d161b::<OpIndex>::op_add_assign(&raw mut (*this).inputs, 1);
    }

    #[inline]
    pub unsafe fn ConsumeUnusedRegister(this: *mut Self) {
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).instructions, 1);
    }

    #[inline]
    pub unsafe fn ConsumeDematerializedObject(this: *mut Self, id: *mut u32, field_count: *mut u32) {
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).instructions, 1);
        *id = *(*this).int_operands.op_index(0);
        *field_count = *(*this).int_operands.op_index(1);
        base_Vector_d161b::<u32>::op_add_assign(&raw mut (*this).int_operands, 2);
    }

    #[inline]
    pub unsafe fn ConsumeDematerializedObjectReference(this: *mut Self, id: *mut u32) {
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).instructions, 1);
        *id = *(*this).int_operands.op_index(0);
        base_Vector_d161b::<u32>::op_add_assign(&raw mut (*this).int_operands, 1);
    }

    #[inline]
    pub unsafe fn ConsumeDematerializedStringConcat(this: *mut Self, id: *mut u32) {
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).instructions, 1);
        *id = *(*this).int_operands.op_index(0);
        base_Vector_d161b::<u32>::op_add_assign(&raw mut (*this).int_operands, 1);
    }

    #[inline]
    pub unsafe fn ConsumeDematerializedStringConcatReference(this: *mut Self, id: *mut u32) {
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).instructions, 1);
        *id = *(*this).int_operands.op_index(0);
        base_Vector_d161b::<u32>::op_add_assign(&raw mut (*this).int_operands, 1);
    }

    #[inline]
    pub unsafe fn ConsumeArgumentsElements(this: *mut Self, type_: *mut CreateArgumentsType) {
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).instructions, 1);
        *type_ = *(*this).int_operands.op_index(0) as CreateArgumentsType;
        base_Vector_d161b::<u32>::op_add_assign(&raw mut (*this).int_operands, 1);
    }

    #[inline]
    pub unsafe fn ConsumeArgumentsLength(this: *mut Self) {
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).instructions, 1);
    }

    #[inline]
    pub unsafe fn ConsumeRestLength(this: *mut Self) {
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).instructions, 1);
    }
}

impl FrameStateData {
    #[inline]
    pub unsafe fn iterator(this: *const Self, state_values: base_Vector_d161b<OpIndex>) -> FrameStateData_Iterator_ {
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
        && (*lhs).instructions.base_op_eq_T_const_6c55f((*rhs).instructions)
        && (*lhs).machine_types.op_eq_Vector_MachineType_ref((*rhs).machine_types)
        && (*lhs).int_operands.base_op_eq_T_const_c8ab9((*rhs).int_operands)
}
