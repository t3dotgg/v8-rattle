// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/code-generator-impl.h

use crate::src::base::macros::bit_cast;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::label::Label;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, YMMRegister};
use crate::src::common::globals::{DeoptimizeKind, MAX_INT16};
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::{
    Constant, ConstantOperand, ImmediateOperand, Instruction, InstructionOperand, InstructionSequence, LocationOperand,
    RpoNumber,
};
use crate::src::compiler::frame::{Frame, FrameAccessState};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;
use crate::src::sandbox::code_entrypoint_tag::{CODE_ENTRYPOINT_TAG_SHIFT, CodeEntrypointTag};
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
    pub instr: *mut Instruction,
}

impl InstructionOperandConverter {
    #[inline]
    pub unsafe fn new(gen_: *mut CodeGenerator, instr: *mut Instruction) -> Self { Self { gen_, instr } }

    // -- Instruction operand accesses with conversions --------------------------

    #[inline]
    pub unsafe fn input_register(self, index: usize) -> Register {
        self.to_register(Instruction::input_at_mut(self.instr, index))
    }

    #[inline]
    pub unsafe fn input_float_register(this: *mut Self, index: usize) -> XMMRegister {
        Self::to_float_register(this, Instruction::input_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn input_double_register(this: *mut Self, index: usize) -> XMMRegister {
        Self::to_double_register(this, Instruction::input_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn input_simd128_register(this: *mut Self, index: usize) -> XMMRegister {
        Self::to_simd128_register(this, Instruction::input_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn input_int32(this: *mut Self, index: usize) -> i32 {
        (*this).to_constant(Instruction::input_at_mut((*this).instr, index)).to_int32()
    }

    #[inline]
    pub unsafe fn input_uint32(this: *mut Self, index: usize) -> u32 {
        bit_cast::<i32, u32>(&Self::input_int32(this, index))
    }

    #[inline]
    pub unsafe fn input_int64(this: *mut Self, index: usize) -> isize {
        (*this).to_constant(Instruction::input_at_mut((*this).instr, index)).to_int64()
    }

    #[inline]
    pub unsafe fn input_int8(this: *mut Self, index: usize) -> i8 { Self::input_int32(this, index) as i8 }

    #[inline]
    pub unsafe fn input_uint8(this: *mut Self, index: usize) -> u8 {
        bit_cast::<i8, u8>(&Self::input_int8(this, index))
    }

    #[inline]
    pub unsafe fn input_int16(this: *mut Self, index: usize) -> i16 { Self::input_int32(this, index) as i16 }

    #[inline]
    pub unsafe fn input_int3(this: *mut Self, index: usize) -> u8 { (Self::input_int32(this, index) & 7) as u8 }

    #[inline]
    pub unsafe fn input_int4(this: *mut Self, index: usize) -> u8 { (Self::input_int32(this, index) & 0xF) as u8 }

    #[inline]
    pub unsafe fn input_int5(this: *mut Self, index: usize) -> u8 { (Self::input_int32(this, index) & 0x1F) as u8 }

    #[inline]
    pub unsafe fn input_int6(this: *mut Self, index: usize) -> u8 { (Self::input_int32(this, index) & 0x3F) as u8 }

    #[inline]
    pub unsafe fn input_code_entrypoint_tag(this: *mut Self, index: usize) -> CodeEntrypointTag {
        // Tags are stored shifted to the right so they fit into 32-bits.
        let shifted_tag = Self::input_uint32(this, index) as usize;
        shifted_tag << CODE_ENTRYPOINT_TAG_SHIFT
    }

    #[inline]
    pub unsafe fn input_external_reference(this: *mut Self, index: usize) -> ExternalReference {
        Self::to_external_reference(this, Instruction::input_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn input_code(this: *mut Self, index: usize) -> Handle<Code> {
        Self::to_code(this, Instruction::input_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn input_rpo(this: *mut Self, index: usize) -> RpoNumber {
        Self::to_rpo_number(this, Instruction::input_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn output_register(self, index: usize) -> Register {
        self.to_register(Instruction::output_at_mut(self.instr, index))
    }

    #[inline]
    pub unsafe fn temp_register(this: *mut Self, index: usize) -> Register {
        (*this).to_register(Instruction::temp_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn output_float_register(this: *mut Self, index: usize) -> XMMRegister {
        Self::to_float_register(this, Instruction::output_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn output_double_register(this: *mut Self, index: usize) -> XMMRegister {
        Self::to_double_register(this, Instruction::output_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn temp_double_register(this: *mut Self, index: usize) -> XMMRegister {
        Self::to_double_register(this, Instruction::temp_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn output_simd128_register(this: *mut Self) -> XMMRegister {
        Self::to_simd128_register(this, Instruction::output_mut((*this).instr))
    }

    #[inline]
    pub unsafe fn temp_simd128_register(this: *mut Self, index: usize) -> XMMRegister {
        Self::to_simd128_register(this, Instruction::temp_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn input_simd256_register(this: *mut Self, index: usize) -> YMMRegister {
        Self::to_simd256_register(this, Instruction::input_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn output_simd256_register(this: *mut Self) -> YMMRegister {
        Self::to_simd256_register(this, Instruction::output_mut((*this).instr))
    }

    #[inline]
    pub unsafe fn temp_simd256_register(this: *mut Self, index: usize) -> YMMRegister {
        Self::to_simd256_register(this, Instruction::temp_at_mut((*this).instr, index))
    }

    #[inline]
    pub unsafe fn to_rpo_number(this: *mut Self, op: *mut InstructionOperand) -> RpoNumber {
        (*this).to_constant(op).to_rpo_number()
    }

    #[inline]
    pub unsafe fn to_register(self, op: *mut InstructionOperand) -> Register {
        (*LocationOperand::cast_mut(op)).get_register()
    }

    #[inline]
    pub unsafe fn to_float_register(this: *mut Self, op: *mut InstructionOperand) -> XMMRegister {
        (*LocationOperand::cast_mut(op)).get_float_register()
    }

    #[inline]
    pub unsafe fn to_double_register(this: *mut Self, op: *mut InstructionOperand) -> XMMRegister {
        (*LocationOperand::cast_mut(op)).get_double_register()
    }

    #[inline]
    pub unsafe fn to_simd128_register(this: *mut Self, op: *mut InstructionOperand) -> XMMRegister {
        let loc_op = LocationOperand::cast_mut(op);
        if InstructionOperand::is_simd256_register(loc_op as *const InstructionOperand) {
            return (*loc_op).get_simd256_register_as_simd128();
        }
        (*loc_op).get_simd128_register()
    }

    #[inline]
    pub unsafe fn to_simd256_register(this: *mut Self, op: *mut InstructionOperand) -> YMMRegister {
        (*LocationOperand::cast_mut(op)).get_simd256_register()
    }

    #[inline]
    pub unsafe fn to_constant(self, op: *mut InstructionOperand) -> Constant {
        if (*op).is_immediate() {
            return InstructionSequence::get_immediate(
                CodeGenerator::instructions(self.gen_),
                ImmediateOperand::cast_mut(op),
            );
        }
        InstructionSequence::get_constant(
            CodeGenerator::instructions(self.gen_),
            (*ConstantOperand::cast_mut(op)).virtual_register(),
        )
    }

    #[inline]
    pub unsafe fn to_external_reference(this: *mut Self, op: *mut InstructionOperand) -> ExternalReference {
        (*this).to_constant(op).to_external_reference()
    }

    #[inline]
    pub unsafe fn to_code(this: *mut Self, op: *mut InstructionOperand) -> Handle<Code> {
        Constant::to_code(&(*this).to_constant(op))
    }

    #[inline]
    pub unsafe fn frame_access_state(self) -> *mut FrameAccessState { CodeGenerator::frame_access_state(self.gen_) }
}

/// Deoptimization exit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationExit {
    pub deoptimization_id: i32,
    pub pos: SourcePosition,
    pub label: Label,
    pub continue_label: Label,
    pub bailout_id: BytecodeOffset,
    pub translation_id: i32,
    pub pc_offset: i32,
    pub kind: DeoptimizeKind,
    pub reason: DeoptimizeReason,
    pub node_id: u32,
    pub immediate_args: *mut ZoneVector<*mut ImmediateOperand>,
    pub emitted: bool,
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
            deoptimization_id: Self::NO_DEOPT_INDEX,
            pos,
            label: Label::new(),
            continue_label: Label::new(),
            bailout_id,
            translation_id,
            pc_offset,
            kind,
            reason,
            node_id,
            immediate_args: std::ptr::null_mut::<ZoneVector<*mut ImmediateOperand>>(),
            emitted: false,
        }
    }

    #[inline]
    pub unsafe fn deoptimization_id(this: *const Self) -> i32 { (*this).deoptimization_id }

    #[inline]
    pub unsafe fn set_deoptimization_id(this: *mut Self, deoptimization_id: i32) {
        (*this).deoptimization_id = deoptimization_id;
    }

    #[inline]
    pub unsafe fn pos(this: *const Self) -> SourcePosition { (*this).pos }

    /// The label for the deoptimization call.
    #[inline]
    pub unsafe fn label(this: *mut Self) -> *mut Label { &raw mut (*this).label }

    /// The label after the deoptimization check, which will resume execution.
    #[inline]
    pub unsafe fn continue_label(this: *mut Self) -> *mut Label { &raw mut (*this).continue_label }

    #[inline]
    pub unsafe fn bailout_id(this: *const Self) -> BytecodeOffset { (*this).bailout_id }

    #[inline]
    pub unsafe fn translation_id(this: *const Self) -> i32 { (*this).translation_id }

    #[inline]
    pub unsafe fn pc_offset(this: *const Self) -> i32 { (*this).pc_offset }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> DeoptimizeKind { (*this).kind }

    #[inline]
    pub unsafe fn reason(this: *const Self) -> DeoptimizeReason { (*this).reason }

    #[inline]
    pub unsafe fn node_id(this: *const Self) -> u32 { (*this).node_id }

    #[inline]
    pub unsafe fn set_immediate_args(this: *mut Self, immediate_args: *mut ZoneVector<*mut ImmediateOperand>) {
        (*this).immediate_args = immediate_args;
    }

    /// Returns whether the deopt exit has already been emitted. Most deopt exits
    /// are emitted contiguously at the end of the code, but unconditional deopt
    /// exits (ArchDeoptimize) may be inlined where they are encountered.
    #[inline]
    pub unsafe fn emitted(this: *const Self) -> bool { (*this).emitted }

    #[inline]
    pub unsafe fn set_emitted(this: *mut Self) { (*this).emitted = true; }

    pub const NO_DEOPT_INDEX: i32 = MAX_INT16 + 1;
}

/// Generator for out-of-line code that is emitted after the main code is done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineCode {
    pub vptr: *const rt::Table,
    pub entry: Label,
    pub exit: Label,
    pub frame: *const Frame,
    pub masm: *mut MacroAssembler,
    pub next: *mut OutOfLineCode,
}

impl OutOfLineCode {
    #[inline(always)]
    pub unsafe fn generate(this: *mut Self) { ((**(this as *const *const OutOfLineCodeVtable)).generate)(this) }

    #[inline]
    pub unsafe fn entry(this: *mut Self) -> *mut Label { &raw mut (*this).entry }

    #[inline]
    pub unsafe fn exit(this: *mut Self) -> *mut Label { &raw mut (*this).exit }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *const Frame { (*this).frame }

    #[inline]
    pub unsafe fn masm(this: *mut Self) -> *mut MacroAssembler { (*this).masm }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineCodeVtable {
    pub destroy: unsafe fn(*mut OutOfLineCode),
    pub delete: unsafe fn(*mut OutOfLineCode),
    pub generate: unsafe fn(*mut OutOfLineCode),
}

pub static OUT_OF_LINE_CODE_VTABLE: rt::Const<(rt::VTable<OutOfLineCodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OutOfLineCodeVtable {
        destroy: OutOfLineCode::destroy,
        delete: |p0| unsafe {
            OutOfLineCode::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<OutOfLineCode>());
        },
        generate: |p0| rt::pure_virtual(),
    },
},));
