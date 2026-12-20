// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/code-generator-impl.h

use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::label::Label;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, YMMRegister};
use crate::src::common::globals::{DeoptimizeKind, kMaxInt16};
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::{
    Constant, ConstantOperand, ImmediateOperand, Instruction, InstructionOperand, InstructionSequence, LocationOperand,
    RpoNumber,
};
use crate::src::compiler::frame::{Frame, FrameAccessState};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;
use crate::src::sandbox::code_entrypoint_tag::{CodeEntrypointTag, kCodeEntrypointTagShift};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::ZoneObject;
use crate::src::zone::zone_containers::ZoneVector;

/// Converts InstructionOperands from a given instruction to
/// architecture-specific
/// registers and operands after they have been assigned by the register
/// allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionOperandConverter {
    pub gen_: *mut CodeGenerator,
    pub instr_: *mut Instruction,
}

impl InstructionOperandConverter {
    #[inline]
    pub unsafe fn new(gen_: *mut CodeGenerator, instr: *mut Instruction) -> Self { Self { gen_, instr_: instr } }

    // -- Instruction operand accesses with conversions --------------------------

    #[inline]
    pub unsafe fn InputRegister(self, index: usize) -> Register {
        self.ToRegister(Instruction::InputAt(self.instr_, index))
    }

    #[inline]
    pub unsafe fn InputFloatRegister(this: *mut Self, index: usize) -> XMMRegister {
        Self::ToFloatRegister(this, Instruction::InputAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn InputDoubleRegister(this: *mut Self, index: usize) -> XMMRegister {
        Self::ToDoubleRegister(this, Instruction::InputAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn InputSimd128Register(this: *mut Self, index: usize) -> XMMRegister {
        Self::ToSimd128Register(this, Instruction::InputAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn InputInt32(this: *mut Self, index: usize) -> i32 {
        (*this).ToConstant(Instruction::InputAt((*this).instr_, index)).ToInt32()
    }

    #[inline]
    pub unsafe fn InputUint32(this: *mut Self, index: usize) -> u32 {
        base_bit_cast_T_144_2b5b3::<i32, u32>(&Self::InputInt32(this, index))
    }

    #[inline]
    pub unsafe fn InputInt64(this: *mut Self, index: usize) -> isize {
        (*this).ToConstant(Instruction::InputAt((*this).instr_, index)).ToInt64()
    }

    #[inline]
    pub unsafe fn InputInt8(this: *mut Self, index: usize) -> i8 { Self::InputInt32(this, index) as i8 }

    #[inline]
    pub unsafe fn InputUint8(this: *mut Self, index: usize) -> u8 {
        base_bit_cast_T_144_2b5b3::<i8, u8>(&Self::InputInt8(this, index))
    }

    #[inline]
    pub unsafe fn InputInt16(this: *mut Self, index: usize) -> i16 { Self::InputInt32(this, index) as i16 }

    #[inline]
    pub unsafe fn InputInt3(this: *mut Self, index: usize) -> u8 { (Self::InputInt32(this, index) & 7) as u8 }

    #[inline]
    pub unsafe fn InputInt4(this: *mut Self, index: usize) -> u8 { (Self::InputInt32(this, index) & 0xF) as u8 }

    #[inline]
    pub unsafe fn InputInt5(this: *mut Self, index: usize) -> u8 { (Self::InputInt32(this, index) & 0x1F) as u8 }

    #[inline]
    pub unsafe fn InputInt6(this: *mut Self, index: usize) -> u8 { (Self::InputInt32(this, index) & 0x3F) as u8 }

    #[inline]
    pub unsafe fn InputCodeEntrypointTag(this: *mut Self, index: usize) -> CodeEntrypointTag {
        // Tags are stored shifted to the right so they fit into 32-bits.
        let shifted_tag = Self::InputUint32(this, index) as usize;
        shifted_tag.wrapping_shl(kCodeEntrypointTagShift as u32)
    }

    #[inline]
    pub unsafe fn InputExternalReference(this: *mut Self, index: usize) -> ExternalReference {
        Self::ToExternalReference(this, Instruction::InputAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn InputCode(this: *mut Self, index: usize) -> Handle<Code> {
        Self::ToCode(this, Instruction::InputAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn InputRpo(this: *mut Self, index: usize) -> RpoNumber {
        Self::ToRpoNumber(this, Instruction::InputAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn OutputRegister(self, index: usize) -> Register {
        self.ToRegister(Instruction::OutputAt(self.instr_, index))
    }

    #[inline]
    pub unsafe fn TempRegister(this: *mut Self, index: usize) -> Register {
        (*this).ToRegister(Instruction::TempAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn OutputFloatRegister(this: *mut Self, index: usize) -> XMMRegister {
        Self::ToFloatRegister(this, Instruction::OutputAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn OutputDoubleRegister(this: *mut Self, index: usize) -> XMMRegister {
        Self::ToDoubleRegister(this, Instruction::OutputAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn TempDoubleRegister(this: *mut Self, index: usize) -> XMMRegister {
        Self::ToDoubleRegister(this, Instruction::TempAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn OutputSimd128Register(this: *mut Self) -> XMMRegister {
        Self::ToSimd128Register(this, Instruction::Output((*this).instr_))
    }

    #[inline]
    pub unsafe fn TempSimd128Register(this: *mut Self, index: usize) -> XMMRegister {
        Self::ToSimd128Register(this, Instruction::TempAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn InputSimd256Register(this: *mut Self, index: usize) -> YMMRegister {
        Self::ToSimd256Register(this, Instruction::InputAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn OutputSimd256Register(this: *mut Self) -> YMMRegister {
        Self::ToSimd256Register(this, Instruction::Output((*this).instr_))
    }

    #[inline]
    pub unsafe fn TempSimd256Register(this: *mut Self, index: usize) -> YMMRegister {
        Self::ToSimd256Register(this, Instruction::TempAt((*this).instr_, index))
    }

    #[inline]
    pub unsafe fn ToRpoNumber(this: *mut Self, op: *mut InstructionOperand) -> RpoNumber {
        (*this).ToConstant(op).ToRpoNumber()
    }

    #[inline]
    pub unsafe fn ToRegister(self, op: *mut InstructionOperand) -> Register {
        (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).GetRegister()
    }

    #[inline]
    pub unsafe fn ToFloatRegister(this: *mut Self, op: *mut InstructionOperand) -> XMMRegister {
        (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).GetFloatRegister()
    }

    #[inline]
    pub unsafe fn ToDoubleRegister(this: *mut Self, op: *mut InstructionOperand) -> XMMRegister {
        (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).GetDoubleRegister()
    }

    #[inline]
    pub unsafe fn ToSimd128Register(this: *mut Self, op: *mut InstructionOperand) -> XMMRegister {
        let loc_op = LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op);
        if InstructionOperand::IsSimd256Register(loc_op as *const InstructionOperand) {
            return (*loc_op).GetSimd256RegisterAsSimd128();
        }
        (*loc_op).GetSimd128Register()
    }

    #[inline]
    pub unsafe fn ToSimd256Register(this: *mut Self, op: *mut InstructionOperand) -> YMMRegister {
        (*LocationOperand::compiler_cast_InstructionOperand_ptr_5f266(op)).GetSimd256Register()
    }

    #[inline]
    pub unsafe fn ToConstant(self, op: *mut InstructionOperand) -> Constant {
        if (*op).IsImmediate() {
            return InstructionSequence::GetImmediate(
                CodeGenerator::instructions(self.gen_),
                ImmediateOperand::compiler_cast_InstructionOperand_ptr_f8844(op),
            );
        }
        InstructionSequence::GetConstant(
            CodeGenerator::instructions(self.gen_),
            (*ConstantOperand::compiler_cast_InstructionOperand_ptr_50454(op)).virtual_register(),
        )
    }

    #[inline]
    pub unsafe fn ToExternalReference(this: *mut Self, op: *mut InstructionOperand) -> ExternalReference {
        (*this).ToConstant(op).ToExternalReference()
    }

    #[inline]
    pub unsafe fn ToCode(this: *mut Self, op: *mut InstructionOperand) -> Handle<Code> {
        Constant::ToCode(&(*this).ToConstant(op))
    }

    #[inline]
    pub unsafe fn frame_access_state(self) -> *mut FrameAccessState { CodeGenerator::frame_access_state(self.gen_) }
}

/// Deoptimization exit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationExit {
    pub deoptimization_id_: i32,
    pub pos_: SourcePosition,
    pub label_: Label,
    pub continue_label_: Label,
    pub bailout_id_: BytecodeOffset,
    pub translation_id_: i32,
    pub pc_offset_: i32,
    pub kind_: DeoptimizeKind,
    pub reason_: DeoptimizeReason,
    pub node_id_: u32,
    pub immediate_args_: *mut ZoneVector<*mut ImmediateOperand>,
    pub emitted_: bool,
}

impl DeoptimizationExit {
    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        bailout_id: BytecodeOffset,
        translation_id: i32,
        pc_offset: i32,
        kind: DeoptimizeKind,
        reason: DeoptimizeReason,
        node_id: u32,
    ) -> Self {
        Self {
            deoptimization_id_: Self::kNoDeoptIndex,
            pos_: pos,
            label_: Label::new(),
            continue_label_: Label::new(),
            bailout_id_: bailout_id,
            translation_id_: translation_id,
            pc_offset_: pc_offset,
            kind_: kind,
            reason_: reason,
            node_id_: node_id,
            immediate_args_: std::ptr::null_mut::<ZoneVector<*mut ImmediateOperand>>(),
            emitted_: false,
        }
    }

    #[inline]
    pub unsafe fn deoptimization_id(this: *const Self) -> i32 { (*this).deoptimization_id_ }

    #[inline]
    pub unsafe fn set_deoptimization_id(this: *mut Self, deoptimization_id: i32) {
        (*this).deoptimization_id_ = deoptimization_id;
    }

    #[inline]
    pub unsafe fn pos(this: *const Self) -> SourcePosition { (*this).pos_ }

    /// The label for the deoptimization call.
    #[inline]
    pub unsafe fn label(this: *mut Self) -> *mut Label { &raw mut (*this).label_ }

    /// The label after the deoptimization check, which will resume execution.
    #[inline]
    pub unsafe fn continue_label(this: *mut Self) -> *mut Label { &raw mut (*this).continue_label_ }

    #[inline]
    pub unsafe fn bailout_id(this: *const Self) -> BytecodeOffset { (*this).bailout_id_ }

    #[inline]
    pub unsafe fn translation_id(this: *const Self) -> i32 { (*this).translation_id_ }

    #[inline]
    pub unsafe fn pc_offset(this: *const Self) -> i32 { (*this).pc_offset_ }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> DeoptimizeKind { (*this).kind_ }

    #[inline]
    pub unsafe fn reason(this: *const Self) -> DeoptimizeReason { (*this).reason_ }

    #[inline]
    pub unsafe fn node_id(this: *const Self) -> u32 { (*this).node_id_ }

    #[inline]
    pub unsafe fn set_immediate_args(this: *mut Self, immediate_args: *mut ZoneVector<*mut ImmediateOperand>) {
        (*this).immediate_args_ = immediate_args;
    }

    /// Returns whether the deopt exit has already been emitted. Most deopt exits
    /// are emitted contiguously at the end of the code, but unconditional deopt
    /// exits (kArchDeoptimize) may be inlined where they are encountered.
    #[inline]
    pub unsafe fn emitted(this: *const Self) -> bool { (*this).emitted_ }

    #[inline]
    pub unsafe fn set_emitted(this: *mut Self) { (*this).emitted_ = true; }

    pub const kNoDeoptIndex: i32 = kMaxInt16 + 1;
}

/// Generator for out-of-line code that is emitted after the main code is done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineCode_vtable {
    pub destroy: unsafe fn(*mut OutOfLineCode),
    pub delete: unsafe fn(*mut OutOfLineCode),
    pub Generate: unsafe fn(*mut OutOfLineCode),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineCode {
    pub vptr: *const rt::Table,
    pub entry_: Label,
    pub exit_: Label,
    pub frame_: *const Frame,
    pub masm_: *mut MacroAssembler,
    pub next_: *mut OutOfLineCode,
}

pub static OutOfLineCode_VTABLE: rt::Const<(rt::VTable<OutOfLineCode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OutOfLineCode_vtable {
        destroy: OutOfLineCode::dtor,
        delete: |p0| unsafe {
            OutOfLineCode::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<OutOfLineCode>());
        },
        Generate: |p0| rt::pure_virtual(),
    },
},));

impl OutOfLineCode {
    #[inline]
    pub unsafe fn entry(this: *mut Self) -> *mut Label { &raw mut (*this).entry_ }

    #[inline]
    pub unsafe fn exit(this: *mut Self) -> *mut Label { &raw mut (*this).exit_ }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *const Frame { (*this).frame_ }

    #[inline]
    pub unsafe fn masm(this: *mut Self) -> *mut MacroAssembler { (*this).masm_ }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next_ }
}
