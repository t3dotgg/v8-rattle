// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/code-generator-impl.h

use std::ptr;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::label::Label;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, YMMRegister};
use crate::src::common::globals::{DeoptimizeKind, MAX_INT16};
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::{
    Constant, ConstantOperand, ImmediateOperand, Instruction, InstructionOperand, LocationOperand, RpoNumber,
};
use crate::src::compiler::frame::{Frame, FrameAccessState};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::code::Code;
use crate::src::sandbox::code_entrypoint_tag::{CODE_ENTRYPOINT_TAG_SHIFT, CodeEntrypointTag};
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::ZoneObject;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

/// Converts InstructionOperands from a given instruction to
/// architecture-specific
/// registers and operands after they have been assigned by the register
/// allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionOperandConverter {
    pub gen_: Ptr<CodeGenerator>,
    pub instr: Ptr<Instruction>,
}

impl InstructionOperandConverter {
    #[inline]
    pub unsafe fn new(gen_: Ptr<CodeGenerator>, instr: Ptr<Instruction>) -> Self { Self { gen_, instr } }

    // -- Instruction operand accesses with conversions --------------------------

    #[inline]
    pub unsafe fn input_register(self, index: usize) -> Register { self.to_register(self.instr.input_at_mut(index)) }

    #[inline]
    pub unsafe fn input_float_register(&self, index: usize) -> XMMRegister {
        self.to_float_register(self.instr.input_at_mut(index))
    }

    #[inline]
    pub unsafe fn input_double_register(&self, index: usize) -> XMMRegister {
        self.to_double_register(self.instr.input_at_mut(index))
    }

    #[inline]
    pub unsafe fn input_simd128_register(&self, index: usize) -> XMMRegister {
        self.to_simd128_register(self.instr.input_at_mut(index))
    }

    #[inline]
    pub unsafe fn input_int32(&self, index: usize) -> i32 {
        self.to_constant(self.instr.input_at_mut(index)).to_int32()
    }

    #[inline]
    pub unsafe fn input_uint32(&self, index: usize) -> u32 { bit_cast(Ptr::to(&mut self.input_int32(index))) }

    #[inline]
    pub unsafe fn input_int64(&self, index: usize) -> isize {
        self.to_constant(self.instr.input_at_mut(index)).to_int64()
    }

    #[inline]
    pub unsafe fn input_int8(&self, index: usize) -> i8 { self.input_int32(index) as i8 }

    #[inline]
    pub unsafe fn input_uint8(&self, index: usize) -> u8 { bit_cast(Ptr::to(&mut self.input_int8(index))) }

    #[inline]
    pub unsafe fn input_int16(&self, index: usize) -> i16 { self.input_int32(index) as i16 }

    #[inline]
    pub unsafe fn input_int3(&self, index: usize) -> u8 { (self.input_int32(index) & 7) as u8 }

    #[inline]
    pub unsafe fn input_int4(&self, index: usize) -> u8 { (self.input_int32(index) & 0xF) as u8 }

    #[inline]
    pub unsafe fn input_int5(&self, index: usize) -> u8 { (self.input_int32(index) & 0x1F) as u8 }

    #[inline]
    pub unsafe fn input_int6(&self, index: usize) -> u8 { (self.input_int32(index) & 0x3F) as u8 }

    #[inline]
    pub unsafe fn input_code_entrypoint_tag(&self, index: usize) -> CodeEntrypointTag {
        // Tags are stored shifted to the right so they fit into 32-bits.
        let shifted_tag = self.input_uint32(index) as usize;
        shifted_tag << CODE_ENTRYPOINT_TAG_SHIFT
    }

    #[inline]
    pub unsafe fn input_external_reference(&self, index: usize) -> ExternalReference {
        self.to_external_reference(self.instr.input_at_mut(index))
    }

    #[inline]
    pub unsafe fn input_code(&self, index: usize) -> Handle_2<Code> { self.to_code(self.instr.input_at_mut(index)) }

    #[inline]
    pub unsafe fn input_rpo(&self, index: usize) -> RpoNumber { self.to_rpo_number(self.instr.input_at_mut(index)) }

    #[inline]
    pub unsafe fn output_register(self, index: usize) -> Register { self.to_register(self.instr.output_at_mut(index)) }

    #[inline]
    pub unsafe fn temp_register(&self, index: usize) -> Register { self.to_register(self.instr.temp_at_mut(index)) }

    #[inline]
    pub unsafe fn output_float_register(&self, index: usize) -> XMMRegister {
        self.to_float_register(self.instr.output_at_mut(index))
    }

    #[inline]
    pub unsafe fn output_double_register(&self, index: usize) -> XMMRegister {
        self.to_double_register(self.instr.output_at_mut(index))
    }

    #[inline]
    pub unsafe fn temp_double_register(&self, index: usize) -> XMMRegister {
        self.to_double_register(self.instr.temp_at_mut(index))
    }

    #[inline]
    pub unsafe fn output_simd128_register(&self) -> XMMRegister { self.to_simd128_register(self.instr.output_mut()) }

    #[inline]
    pub unsafe fn temp_simd128_register(&self, index: usize) -> XMMRegister {
        self.to_simd128_register(self.instr.temp_at_mut(index))
    }

    #[inline]
    pub unsafe fn input_simd256_register(&self, index: usize) -> YMMRegister {
        self.to_simd256_register(self.instr.input_at_mut(index))
    }

    #[inline]
    pub unsafe fn output_simd256_register(&self) -> YMMRegister { self.to_simd256_register(self.instr.output_mut()) }

    #[inline]
    pub unsafe fn temp_simd256_register(&self, index: usize) -> YMMRegister {
        self.to_simd256_register(self.instr.temp_at_mut(index))
    }

    #[inline]
    pub unsafe fn to_rpo_number(&self, op: Ptr<InstructionOperand>) -> RpoNumber {
        self.to_constant(op).to_rpo_number()
    }

    #[inline]
    pub unsafe fn to_register(self, op: Ptr<InstructionOperand>) -> Register {
        LocationOperand::cast_mut(op).get_register()
    }

    #[inline]
    pub unsafe fn to_float_register(&self, op: Ptr<InstructionOperand>) -> XMMRegister {
        LocationOperand::cast_mut(op).get_float_register()
    }

    #[inline]
    pub unsafe fn to_double_register(&self, op: Ptr<InstructionOperand>) -> XMMRegister {
        LocationOperand::cast_mut(op).get_double_register()
    }

    #[inline]
    pub unsafe fn to_simd128_register(&self, op: Ptr<InstructionOperand>) -> XMMRegister {
        let loc_op = LocationOperand::cast_mut(op);
        if loc_op.is_simd256_register() {
            return loc_op.get_simd256_register_as_simd128();
        }
        loc_op.get_simd128_register()
    }

    #[inline]
    pub unsafe fn to_simd256_register(&self, op: Ptr<InstructionOperand>) -> YMMRegister {
        LocationOperand::cast_mut(op).get_simd256_register()
    }

    #[inline]
    pub unsafe fn to_constant(self, op: Ptr<InstructionOperand>) -> Constant {
        if op.is_immediate() {
            return self.gen_.instructions().get_immediate(ImmediateOperand::cast_mut(op));
        }
        self.gen_.instructions().get_constant(ConstantOperand::cast_mut(op).virtual_register())
    }

    #[inline]
    pub unsafe fn to_external_reference(&self, op: Ptr<InstructionOperand>) -> ExternalReference {
        self.to_constant(op).to_external_reference()
    }

    #[inline]
    pub unsafe fn to_code(&self, op: Ptr<InstructionOperand>) -> Handle_2<Code> { self.to_constant(op).to_code() }

    #[inline]
    pub unsafe fn frame_access_state(self) -> Ptr<FrameAccessState> { self.gen_.frame_access_state() }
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
    pub immediate_args: Ptr<ZoneVector<Ptr<ImmediateOperand>>>,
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
            immediate_args: Ptr::null(),
            emitted: false,
        }
    }

    #[inline]
    // DCHECK(has_deoptimization_id());
    pub unsafe fn deoptimization_id(&self) -> i32 { self.deoptimization_id }

    #[inline]
    pub unsafe fn set_deoptimization_id(&self, deoptimization_id: i32) {
        self.m().deoptimization_id = deoptimization_id;
    }

    #[inline]
    pub unsafe fn pos(&self) -> SourcePosition { self.pos }

    /// The label for the deoptimization call.
    #[inline]
    pub unsafe fn label(&self) -> Ptr<Label> { self.label.p() }

    /// The label after the deoptimization check, which will resume execution.
    #[inline]
    pub unsafe fn continue_label(&self) -> Ptr<Label> { self.continue_label.p() }

    #[inline]
    pub unsafe fn bailout_id(&self) -> BytecodeOffset { self.bailout_id }

    #[inline]
    pub unsafe fn translation_id(&self) -> i32 { self.translation_id }

    #[inline]
    pub unsafe fn pc_offset(&self) -> i32 { self.pc_offset }

    #[inline]
    pub unsafe fn kind(&self) -> DeoptimizeKind { self.kind }

    #[inline]
    pub unsafe fn reason(&self) -> DeoptimizeReason { self.reason }

    #[inline]
    pub unsafe fn node_id(&self) -> u32 { self.node_id }

    #[inline]
    pub unsafe fn set_immediate_args(&self, immediate_args: Ptr<ZoneVector<Ptr<ImmediateOperand>>>) {
        self.m().immediate_args = immediate_args;
    }

    /// Returns whether the deopt exit has already been emitted. Most deopt exits
    /// are emitted contiguously at the end of the code, but unconditional deopt
    /// exits (ArchDeoptimize) may be inlined where they are encountered.
    #[inline]
    pub unsafe fn emitted(&self) -> bool { self.emitted }

    #[inline]
    pub unsafe fn set_emitted(&self) { self.m().emitted = true; }

    pub const NO_DEOPT_INDEX: i32 = MAX_INT16 + 1;
}

/// Generator for out-of-line code that is emitted after the main code is done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineCode {
    pub vptr: Ptr<rt::Table>,
    pub entry: Label,
    pub exit: Label,
    pub frame: Ptr<Frame>,
    pub masm: Ptr<MacroAssembler>,
    pub next: Ptr<OutOfLineCode>,
}

impl OutOfLineCode {
    #[inline(always)]
    pub unsafe fn generate(&self) { ((*self.p().cast::<Ptr<OutOfLineCodeVtable>>()).generate)(self.p().raw()) }

    #[inline]
    pub unsafe fn entry(&self) -> Ptr<Label> { self.entry.p() }

    #[inline]
    pub unsafe fn exit(&self) -> Ptr<Label> { self.exit.p() }

    #[inline]
    pub unsafe fn frame(&self) -> Ptr<Frame> { self.frame }

    #[inline]
    pub unsafe fn masm(&self) -> Ptr<MacroAssembler> { self.masm }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Self> { self.next }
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
    type_info: ptr::null(),
    slots: OutOfLineCodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<OutOfLineCode>());
        },
        generate: |p0| rt::pure_virtual(),
    },
},));

rt::derives!(OutOfLineCode as ZoneObject);
