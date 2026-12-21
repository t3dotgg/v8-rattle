// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/deopt-data.h

use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::CreateArgumentsType;
use crate::src::compiler::frame_states::{FrameStateInfo, eq_frame_state_info};
use crate::src::compiler::turboshaft::index::{AnyFrameState, OpIndex, V};
use crate::src::compiler::turboshaft::operations::EqWithLhs;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateData {
    pub frame_state_info: Ptr<FrameStateInfo>,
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
    pub unsafe fn add_parent_frame_state(&self, parent: V<AnyFrameState>) {
        // DCHECK(inputs.empty());
        self.m().inlined = true;
        self.inputs.push_back(parent.base);
    }

    #[inline]
    pub unsafe fn add_input(&self, type_: MachineType, input: OpIndex) {
        self.instructions.push_back(FrameStateDataInstr::Input);
        self.machine_types.push_back(type_);
        self.inputs.push_back(input);
    }

    #[inline]
    pub unsafe fn add_unused_register(&self) { self.instructions.push_back(FrameStateDataInstr::UnusedRegister); }

    #[inline]
    pub unsafe fn add_dematerialized_object_reference(&self, id: u32) {
        self.instructions.push_back(FrameStateDataInstr::DematerializedObjectReference);
        self.int_operands.push_back(id);
    }

    #[inline]
    pub unsafe fn add_dematerialized_object(&self, id: u32, field_count: u32) {
        self.instructions.push_back(FrameStateDataInstr::DematerializedObject);
        self.int_operands.push_back(id);
        self.int_operands.push_back(field_count);
    }

    #[inline]
    pub unsafe fn add_dematerialized_string_concat(&self, id: u32) {
        self.instructions.push_back(FrameStateDataInstr::DematerializedStringConcat);
        self.int_operands.push_back(id);
    }

    #[inline]
    pub unsafe fn add_dematerialized_string_concat_reference(&self, id: u32) {
        self.instructions.push_back(FrameStateDataInstr::DematerializedStringConcatReference);
        self.int_operands.push_back(id);
    }

    #[inline]
    pub unsafe fn add_arguments_elements(&self, type_: CreateArgumentsType) {
        self.instructions.push_back(FrameStateDataInstr::ArgumentsElements);
        self.int_operands.push_back(type_ as u32);
    }

    #[inline]
    pub unsafe fn add_arguments_length(&self) { self.instructions.push_back(FrameStateDataInstr::ArgumentsLength); }

    #[inline]
    pub unsafe fn add_rest_length(&self) { self.instructions.push_back(FrameStateDataInstr::RestLength); }

    #[inline]
    pub unsafe fn allocate_frame_state_data(&self, info: Ptr<FrameStateInfo>, zone: Ptr<Zone>) -> Ptr<FrameStateData> {
        zone.make(FrameStateData {
            frame_state_info: info,
            instructions: zone.clone_vector(vector_of::<_, FrameStateDataInstr, SmallVector<FrameStateDataInstr, 32>>(
                self.instructions.p(),
            )),
            machine_types: zone
                .clone_vector(vector_of::<_, MachineType, SmallVector<MachineType, 32>>(self.machine_types.p())),
            int_operands: zone.clone_vector(vector_of::<_, u32, SmallVector<u32, 16>>(self.int_operands.p())),
        })
    }

    #[inline]
    pub unsafe fn inputs(&self) -> Vector<OpIndex> {
        vector_of::<_, OpIndex, SmallVector<OpIndex, 32>>(self.inputs.p()).to_vector()
    }

    #[inline]
    pub unsafe fn inlined(&self) -> bool { self.inlined }
}

impl rt::Destroy for FrameStateDataBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut FrameStateDataBuilder) { FrameStateDataBuilder::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateDataIterator {
    pub instructions: Vector<FrameStateDataInstr>,
    pub machine_types: Vector<MachineType>,
    pub int_operands: Vector<u32>,
    pub inputs: Vector<OpIndex>,
}

impl FrameStateDataIterator {
    #[inline]
    // DCHECK_IMPLIES(instructions.empty(), machine_types.empty());
    // DCHECK_IMPLIES(instructions.empty(), int_operands.empty());
    // DCHECK_IMPLIES(instructions.empty(), inputs.empty());
    pub unsafe fn has_more(&self) -> bool { !self.instructions.empty() }

    #[inline]
    pub unsafe fn current_instr(&self) -> FrameStateDataInstr { *self.instructions.index(0) }

    #[inline]
    pub unsafe fn consume_input(&self, machine_type: Ptr<MachineType>, input: Ptr<OpIndex>) {
        // DCHECK_EQ(instructions[0], Instr::Input);
        self.instructions.add_assign(1);
        *machine_type.m() = *self.machine_types.index(0);
        self.machine_types.add_assign(1);
        *input.m() = *self.inputs.index(0);
        self.inputs.add_assign(1);
    }

    #[inline]
    pub unsafe fn consume_unused_register(&self) {
        // DCHECK_EQ(instructions[0], Instr::UnusedRegister);
        self.instructions.add_assign(1);
    }

    #[inline]
    pub unsafe fn consume_dematerialized_object(&self, id: Ptr<u32>, field_count: Ptr<u32>) {
        // DCHECK_EQ(instructions[0], Instr::DematerializedObject);
        self.instructions.add_assign(1);
        *id.m() = *self.int_operands.index(0);
        *field_count.m() = *self.int_operands.index(1);
        self.int_operands.add_assign(2);
    }

    #[inline]
    pub unsafe fn consume_dematerialized_object_reference(&self, id: Ptr<u32>) {
        // DCHECK_EQ(instructions[0], Instr::DematerializedObjectReference);
        self.instructions.add_assign(1);
        *id.m() = *self.int_operands.index(0);
        self.int_operands.add_assign(1);
    }

    #[inline]
    pub unsafe fn consume_dematerialized_string_concat(&self, id: Ptr<u32>) {
        // DCHECK_EQ(instructions[0], Instr::DematerializedStringConcat);
        self.instructions.add_assign(1);
        *id.m() = *self.int_operands.index(0);
        self.int_operands.add_assign(1);
    }

    #[inline]
    pub unsafe fn consume_dematerialized_string_concat_reference(&self, id: Ptr<u32>) {
        // DCHECK_EQ(instructions[0], Instr::DematerializedStringConcatReference);
        self.instructions.add_assign(1);
        *id.m() = *self.int_operands.index(0);
        self.int_operands.add_assign(1);
    }

    #[inline]
    pub unsafe fn consume_arguments_elements(&self, type_: Ptr<CreateArgumentsType>) {
        // DCHECK_EQ(instructions[0], Instr::ArgumentsElements);
        self.instructions.add_assign(1);
        *type_.m() = CreateArgumentsType::from_raw(*self.int_operands.index(0) as u8);
        self.int_operands.add_assign(1);
    }

    #[inline]
    pub unsafe fn consume_arguments_length(&self) {
        // DCHECK_EQ(instructions[0], Instr::ArgumentsLength);
        self.instructions.add_assign(1);
    }

    #[inline]
    pub unsafe fn consume_rest_length(&self) {
        // DCHECK_EQ(instructions[0], Instr::RestLength);
        self.instructions.add_assign(1);
    }
}

impl FrameStateDataBuilder {
    #[inline]
    pub unsafe fn construct(&self) {
        self.instructions.construct();
        self.machine_types.construct();
        self.int_operands.construct();
        self.inputs.construct();
        self.m().inlined = false;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inputs.destroy();
        self.int_operands.destroy();
        self.machine_types.destroy();
        self.instructions.destroy();
    }
}

impl FrameStateData {
    #[inline]
    pub unsafe fn iterator(&self, state_values: Vector<OpIndex>) -> FrameStateDataIterator {
        FrameStateDataIterator {
            instructions: self.instructions.to_vector(),
            machine_types: self.machine_types.to_vector(),
            int_operands: self.int_operands.to_vector(),
            inputs: state_values,
        }
    }
}

#[inline]
pub unsafe fn eq(lhs: Ptr<FrameStateData>, rhs: Ptr<FrameStateData>) -> bool {
    eq_frame_state_info(lhs.frame_state_info, rhs.frame_state_info)
        && lhs.instructions.eq_vector(rhs.instructions)
        && lhs.machine_types.eq(rhs.machine_types)
        && lhs.int_operands.eq_vector(rhs.int_operands)
}

rt::forward!(Ptr<FrameStateData> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq);
