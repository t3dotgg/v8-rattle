// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/deopt-data.h

use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{ConstVector, Vector, vector_of};
use crate::src::codegen::external_reference::Eq;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::CreateArgumentsType;
use crate::src::compiler::frame_states::{FrameStateInfo, eq_frame_state_info};
use crate::src::compiler::turboshaft::index::{OpIndex, VAnyFrameState};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateData {
    pub frame_state_info: *const FrameStateInfo,
    pub instructions: Vector<FrameStateDataInstr>,
    pub machine_types: Vector<MachineType>,
    pub int_operands: Vector<u32>,
}

/// The data is encoded as a pre-traversal of a tree.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FrameStateDataInstr {
    /// 1 Operand: input machine type
    Input,
    UnusedRegister,
    /// 2 Operands: id, field_count
    DematerializedObject,
    /// 1 Operand: id
    DematerializedObjectReference,
    /// 1 Operand: type
    ArgumentsElements,
    ArgumentsLength,
    RestLength,
    /// 1 Operand: id
    DematerializedStringConcat,
    /// TODO(dmercadier): do escape analysis for objects and string-concat in a
    /// single pass, and always use DematerializedObjectReference rather than
    /// DematerializedStringConcatReference (and thus remove
    /// DematerializedStringConcatReference).
    /// 1 Operand: id
    DematerializedStringConcatReference,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateDataBuilder {
    pub instructions: SmallVector<FrameStateDataInstr, 32>,
    pub machine_types: SmallVector<MachineType, 32>,
    pub int_operands: SmallVector<u32, 16>,
    pub inputs: SmallVector<OpIndex, 32>,
    pub inlined: bool,
}

impl FrameStateDataBuilder {
    #[inline]
    pub unsafe fn add_parent_frame_state(this: *mut Self, parent: VAnyFrameState) {
        (*this).inlined = true;
        <SmallVector<OpIndex, 32>>::push_back(&raw mut (*this).inputs, parent.base);
    }

    #[inline]
    pub unsafe fn add_input(this: *mut Self, type_: MachineType, input: OpIndex) {
        <SmallVector<FrameStateDataInstr, 32>>::push_back_2(&raw mut (*this).instructions, FrameStateDataInstr::Input);
        <SmallVector<MachineType, 32>>::push_back(&raw mut (*this).machine_types, type_);
        <SmallVector<OpIndex, 32>>::push_back(&raw mut (*this).inputs, input);
    }

    #[inline]
    pub unsafe fn add_unused_register(this: *mut Self) {
        <SmallVector<FrameStateDataInstr, 32>>::push_back_2(
            &raw mut (*this).instructions,
            FrameStateDataInstr::UnusedRegister,
        );
    }

    #[inline]
    pub unsafe fn add_dematerialized_object_reference(this: *mut Self, id: u32) {
        <SmallVector<FrameStateDataInstr, 32>>::push_back_2(
            &raw mut (*this).instructions,
            FrameStateDataInstr::DematerializedObjectReference,
        );
        <SmallVector<u32, 16>>::push_back(&raw mut (*this).int_operands, id);
    }

    #[inline]
    pub unsafe fn add_dematerialized_object(this: *mut Self, id: u32, field_count: u32) {
        <SmallVector<FrameStateDataInstr, 32>>::push_back_2(
            &raw mut (*this).instructions,
            FrameStateDataInstr::DematerializedObject,
        );
        <SmallVector<u32, 16>>::push_back(&raw mut (*this).int_operands, id);
        <SmallVector<u32, 16>>::push_back(&raw mut (*this).int_operands, field_count);
    }

    #[inline]
    pub unsafe fn add_dematerialized_string_concat(this: *mut Self, id: u32) {
        <SmallVector<FrameStateDataInstr, 32>>::push_back_2(
            &raw mut (*this).instructions,
            FrameStateDataInstr::DematerializedStringConcat,
        );
        <SmallVector<u32, 16>>::push_back(&raw mut (*this).int_operands, id);
    }

    #[inline]
    pub unsafe fn add_dematerialized_string_concat_reference(this: *mut Self, id: u32) {
        <SmallVector<FrameStateDataInstr, 32>>::push_back_2(
            &raw mut (*this).instructions,
            FrameStateDataInstr::DematerializedStringConcatReference,
        );
        <SmallVector<u32, 16>>::push_back(&raw mut (*this).int_operands, id);
    }

    #[inline]
    pub unsafe fn add_arguments_elements(this: *mut Self, type_: CreateArgumentsType) {
        <SmallVector<FrameStateDataInstr, 32>>::push_back_2(
            &raw mut (*this).instructions,
            FrameStateDataInstr::ArgumentsElements,
        );
        <SmallVector<u32, 16>>::push_back(&raw mut (*this).int_operands, type_ as u32);
    }

    #[inline]
    pub unsafe fn add_arguments_length(this: *mut Self) {
        <SmallVector<FrameStateDataInstr, 32>>::push_back_2(
            &raw mut (*this).instructions,
            FrameStateDataInstr::ArgumentsLength,
        );
    }

    #[inline]
    pub unsafe fn add_rest_length(this: *mut Self) {
        <SmallVector<FrameStateDataInstr, 32>>::push_back_2(
            &raw mut (*this).instructions,
            FrameStateDataInstr::RestLength,
        );
    }

    #[inline]
    pub unsafe fn allocate_frame_state_data(
        this: *mut Self,
        info: *const FrameStateInfo,
        zone: *mut Zone,
    ) -> *const FrameStateData {
        Zone::make::<FrameStateData>(
            zone,
            FrameStateData {
                frame_state_info: info,
                instructions: Zone::clone_vector_frame_state_data_instr(
                    zone,
                    vector_of::<SmallVector<FrameStateDataInstr, 32>, FrameStateDataInstr>(
                        &raw mut (*this).instructions,
                    ),
                ),
                machine_types: Zone::clone_vector::<MachineType>(
                    zone,
                    vector_of::<SmallVector<MachineType, 32>, MachineType>(&raw mut (*this).machine_types),
                ),
                int_operands: Zone::clone_vector::<u32>(
                    zone,
                    vector_of::<SmallVector<u32, 16>, u32>(&raw mut (*this).int_operands),
                ),
            },
        )
    }

    #[inline]
    pub unsafe fn inputs(this: *mut Self) -> ConstVector<OpIndex> {
        vector_of::<SmallVector<OpIndex, 32>, OpIndex>(&raw mut (*this).inputs).to_op_index_vector()
    }

    #[inline]
    pub unsafe fn inlined(this: *const Self) -> bool { (*this).inlined }
}

impl rt::Destroy for FrameStateDataBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameStateDataBuilder) { FrameStateDataBuilder::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateDataIterator {
    pub instructions: ConstVector<FrameStateDataInstr>,
    pub machine_types: ConstVector<MachineType>,
    pub int_operands: ConstVector<u32>,
    pub inputs: ConstVector<OpIndex>,
}

impl FrameStateDataIterator {
    #[inline]
    pub unsafe fn has_more(this: *const Self) -> bool { !(*this).instructions.empty() }

    #[inline]
    pub unsafe fn current_instr(this: *mut Self) -> FrameStateDataInstr { *(*this).instructions.index(0) }

    #[inline]
    pub unsafe fn consume_input(this: *mut Self, machine_type: *mut MachineType, input: *mut OpIndex) {
        ConstVector::<FrameStateDataInstr>::add_assign(&raw mut (*this).instructions, 1);
        *machine_type = *(*this).machine_types.index(0);
        ConstVector::<MachineType>::add_assign(&raw mut (*this).machine_types, 1);
        *input = *(*this).inputs.index(0);
        ConstVector::<OpIndex>::add_assign(&raw mut (*this).inputs, 1);
    }

    #[inline]
    pub unsafe fn consume_unused_register(this: *mut Self) {
        ConstVector::<FrameStateDataInstr>::add_assign(&raw mut (*this).instructions, 1);
    }

    #[inline]
    pub unsafe fn consume_dematerialized_object(this: *mut Self, id: *mut u32, field_count: *mut u32) {
        ConstVector::<FrameStateDataInstr>::add_assign(&raw mut (*this).instructions, 1);
        *id = *(*this).int_operands.index(0);
        *field_count = *(*this).int_operands.index(1);
        ConstVector::<u32>::add_assign(&raw mut (*this).int_operands, 2);
    }

    #[inline]
    pub unsafe fn consume_dematerialized_object_reference(this: *mut Self, id: *mut u32) {
        ConstVector::<FrameStateDataInstr>::add_assign(&raw mut (*this).instructions, 1);
        *id = *(*this).int_operands.index(0);
        ConstVector::<u32>::add_assign(&raw mut (*this).int_operands, 1);
    }

    #[inline]
    pub unsafe fn consume_dematerialized_string_concat(this: *mut Self, id: *mut u32) {
        ConstVector::<FrameStateDataInstr>::add_assign(&raw mut (*this).instructions, 1);
        *id = *(*this).int_operands.index(0);
        ConstVector::<u32>::add_assign(&raw mut (*this).int_operands, 1);
    }

    #[inline]
    pub unsafe fn consume_dematerialized_string_concat_reference(this: *mut Self, id: *mut u32) {
        ConstVector::<FrameStateDataInstr>::add_assign(&raw mut (*this).instructions, 1);
        *id = *(*this).int_operands.index(0);
        ConstVector::<u32>::add_assign(&raw mut (*this).int_operands, 1);
    }

    #[inline]
    pub unsafe fn consume_arguments_elements(this: *mut Self, type_: *mut CreateArgumentsType) {
        ConstVector::<FrameStateDataInstr>::add_assign(&raw mut (*this).instructions, 1);
        *type_ = CreateArgumentsType::create_arguments_type(*(*this).int_operands.index(0) as u8);
        ConstVector::<u32>::add_assign(&raw mut (*this).int_operands, 1);
    }

    #[inline]
    pub unsafe fn consume_arguments_length(this: *mut Self) {
        ConstVector::<FrameStateDataInstr>::add_assign(&raw mut (*this).instructions, 1);
    }

    #[inline]
    pub unsafe fn consume_rest_length(this: *mut Self) {
        ConstVector::<FrameStateDataInstr>::add_assign(&raw mut (*this).instructions, 1);
    }
}

impl FrameStateDataBuilder {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <SmallVector<FrameStateDataInstr, 32>>::construct_6(&raw mut (*this).instructions);
        <SmallVector<MachineType, 32>>::construct_6(&raw mut (*this).machine_types);
        <SmallVector<u32, 16>>::construct(&raw mut (*this).int_operands);
        <SmallVector<OpIndex, 32>>::construct_6(&raw mut (*this).inputs);
        (*this).inlined = false;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <SmallVector<OpIndex, 32>>::destroy(&raw mut (*this).inputs);
        <SmallVector<u32, 16>>::destroy(&raw mut (*this).int_operands);
        <SmallVector<MachineType, 32>>::destroy(&raw mut (*this).machine_types);
        <SmallVector<FrameStateDataInstr, 32>>::destroy(&raw mut (*this).instructions);
    }
}

impl FrameStateData {
    #[inline]
    pub unsafe fn iterator(this: *const Self, state_values: ConstVector<OpIndex>) -> FrameStateDataIterator {
        FrameStateDataIterator {
            instructions: (*this).instructions.to_frame_state_data_instr_vector(),
            machine_types: (*this).machine_types.to_machine_type_vector(),
            int_operands: (*this).int_operands.to_u32_vector(),
            inputs: state_values,
        }
    }
}

#[inline]
pub unsafe fn eq(lhs: *const FrameStateData, rhs: *const FrameStateData) -> bool {
    eq_frame_state_info((*lhs).frame_state_info, (*rhs).frame_state_info)
        && (*lhs).instructions.eq((*rhs).instructions)
        && (*lhs).machine_types.eq_machine_type((*rhs).machine_types)
        && (*lhs).int_operands.eq((*rhs).int_operands)
}

impl Eq for *const FrameStateData {
    #[inline(always)]
    unsafe fn eq(lhs: Self, rhs: Self) -> bool { eq(lhs, rhs) }
}
