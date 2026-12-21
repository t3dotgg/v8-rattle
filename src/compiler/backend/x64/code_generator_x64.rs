// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/x64/code-generator-x64.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::copies::src::base::overflowing_math::negate_with_wraparound;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, KB, TRUSTED_POINTER_HANDLE_SHIFT, TRUSTED_POINTER_TABLE_ENTRY_SIZE_LOG2,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::array;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, memory_order_};
use crate::lib::map::{MapLabelArray, ne};
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_739_VALUE, SOURCE_LOCATION_IMPL_871_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::VectorI32PairLabel;
use crate::src::base::bit_field::{
    AddressingModeField, ArchOpcodeField, AtomicWidthField, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_25,
    BIT_FIELD_SHIFT_27, BIT_FIELD_SHIFT_5, BitField, FlagsConditionField, FlagsModeField, LaneSizeField,
    RecordWriteModeField, VectorLengthField,
};
use crate::src::base::build_config::RETURN_ADDRESS_STACK_SLOT_COUNT;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_le, unimplemented, unreachable, v8_fatal};
use crate::src::base::macros::{bit_cast, make_uint64};
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::WasmHandleStackOverflowDescriptor;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::machine_type::{
    MachineRepresentation, element_size_in_bytes, element_size_in_pointers, is_floating_point,
};
use crate::src::codegen::macro_assembler::{FrameScope, SetIsolateDataSlots};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register::add_argument_padding_slots;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::reglist::ALLOCATABLE_DOUBLE_REGISTERS;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode};
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    STACK_SAVED_SAVED_FP_SIZE, SharedMacroAssembler,
};
use crate::src::codegen::x64::assembler_x64;
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, Immediate, Immediate64, Operand, RoundingMode, ScaleFactor, use_apx_setzucc, use_avx10_1,
};
use crate::src::codegen::x64::macro_assembler_x64::{
    MacroAssembler, MoveCycleState, SharedBaseTsanArgument, StackLimitKind, field_operand,
};
use crate::src::codegen::x64::register_x64::{
    JAVA_SCRIPT_CALL_CODE_START_REGISTER, JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER, JAVA_SCRIPT_CALL_TARGET_REGISTER,
    NO_REG, PTR_COMPR_CAGE_BASE_REGISTER, R10, RAX, RBP, RBX, RCX, RDX, RETURN_REGISTER0, ROOT_REGISTER, RSI, RSP,
    Register, SCRATCH_DOUBLE_REG, SCRATCH_REGISTER, SCRATCH_SIMD256_REG, WASM_IMPLICIT_ARG_REGISTER, XMMRegister,
    YMMRegister,
};
use crate::src::common::globals::{
    CLEARED_WEAK_HEAP_OBJECT_LOWER32, CODE_ALIGNMENT, CallJumpMode, DOUBLE_SIZE, INT32_SIZE, INT64_SIZE, SIMD128_SIZE,
    SIMD256_SIZE, SYSTEM_POINTER_SIZE, SaveFPRegsMode, StubCallMode, TAGGED_SIZE,
};
use crate::src::compiler::backend::code_generator::{
    BranchInfo, CodeGenResult, CodeGenerator, CodeGeneratorHandlerInfo, MoveType, MoveTypeType,
};
use crate::src::compiler::backend::code_generator_impl::{DeoptimizationExit, InstructionOperandConverter, OutOfLineCode};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, ConstantType, ImmediateOperand, Instruction, InstructionOperand, LocationKind,
    LocationOperand, MoveOperands, RpoNumber, is32_bit_operand_ptr,
};
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, AtomicWidth, FlagsCondition, FlagsMode, LaneSize, MemoryAccessMode, RecordWriteMode,
    VectorLength,
};
use crate::src::compiler::backend::simd_shuffle::ARCH_SHUFFLES128;
use crate::src::compiler::backend::x64::unwinding_info_writer_x64::UnwindingInfoWriter;
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::frame::{Frame, FrameAccessState};
use crate::src::compiler::frame_states::OutputFrameStateCombine;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::copies::base::logging::cmp_ne_impl_register;
use crate::src::execution::frame_constants::{
    CommonFrameConstants, StandardFrameConstants, WasmExitFrameConstants, frame_slot_to_fp_offset,
};
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle_2;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::casting::try_cast_heap_object_handle;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::CastTraitsJSFunction;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::sbxcheck_eq;
use crate::src::sandbox::code_sandboxing_mode::CodeSandboxingMode;
use crate::src::sandbox::trusted_pointer_tag::{
    TRUSTED_POINTER_NULL_TAG, TRUSTED_POINTER_TABLE_PAYLOAD_MASK, TRUSTED_POINTER_TABLE_TAG_SHIFT, TrustedPointerTag,
    compute_untagging_mask_for_fast_trusted_pointer_tag, is_fast_trusted_pointer_tag_range,
    is_valid_trusted_pointer_tag,
};
use crate::src::utils::utils::is_int8;
use crate::src::wasm::wasm_linkage::{FP_PARAM_REGISTERS, GP_PARAM_REGISTERS};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneDeque, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::codegen::register::are_aliased, src::copies::base::macros::is_aligned_i32_i32};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FirstMacroFusionInstKind {
    /// TEST
    Test,
    /// CMP
    Cmp,
    /// AND
    And,
    /// ADD, SUB
    AddSub,
    /// INC, DEC
    IncDec,
    /// Not valid as a first macro fusion instruction.
    Invalid,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SecondMacroFusionInstKind {
    /// JA, JB and variants.
    AB,
    /// JE, JL, JG and variants.
    ELG,
    /// Not a fusible jump.
    Invalid,
}

pub unsafe fn is_macro_fused(first_kind: FirstMacroFusionInstKind, second_kind: SecondMacroFusionInstKind) -> bool {
    match first_kind {
        FirstMacroFusionInstKind::Test | FirstMacroFusionInstKind::And => true,
        FirstMacroFusionInstKind::Cmp | FirstMacroFusionInstKind::AddSub => {
            matches!(second_kind, SecondMacroFusionInstKind::AB | SecondMacroFusionInstKind::ELG)
        }
        FirstMacroFusionInstKind::IncDec => matches!(second_kind, SecondMacroFusionInstKind::ELG),
        FirstMacroFusionInstKind::Invalid => false,
    }
}

pub unsafe fn get_second_macro_fusion_inst_kind(condition: FlagsCondition) -> SecondMacroFusionInstKind {
    match condition {
        // JE,JZ
        // JNE,JNZ
        // JL,JNGE
        // JLE,JNG
        // JG,JNLE
        // JGE,JNL
        FlagsCondition::Equal
        | FlagsCondition::NotEqual
        | FlagsCondition::SignedLessThan
        | FlagsCondition::SignedLessThanOrEqual
        | FlagsCondition::SignedGreaterThan
        | FlagsCondition::SignedGreaterThanOrEqual => SecondMacroFusionInstKind::ELG,
        // JB,JC
        // JNA,JBE
        // JA,JNBE
        // JAE,JNC,JNB
        FlagsCondition::UnsignedLessThan
        | FlagsCondition::UnsignedLessThanOrEqual
        | FlagsCondition::UnsignedGreaterThan
        | FlagsCondition::UnsignedGreaterThanOrEqual => SecondMacroFusionInstKind::AB,
        _ => SecondMacroFusionInstKind::Invalid,
    }
}

pub unsafe fn should_align_for_jcc_erratum(instr: Ptr<Instruction>, first_kind: FirstMacroFusionInstKind) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION) {
        return false;
    }
    let mode = FlagsModeField::decode(instr.opcode());
    if matches!(mode, FlagsMode::Flags_branch | FlagsMode::Flags_deoptimize) {
        let condition = FlagsConditionField::decode(instr.opcode());
        if is_macro_fused(first_kind, get_second_macro_fusion_inst_kind(condition)) {
            return true;
        }
    }
    false
}

/// Adds X64 specific methods for decoding operands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct X64OperandConverter {
    pub base: InstructionOperandConverter,
}

rt::derives!(X64OperandConverter, base: InstructionOperandConverter);

impl X64OperandConverter {
    #[inline]
    pub unsafe fn new(gen_: Ptr<CodeGenerator>, instr: Ptr<Instruction>) -> Self {
        Self { base: InstructionOperandConverter::new(gen_, instr) }
    }

    #[inline]
    pub unsafe fn input_immediate(&self, index: usize) -> Immediate {
        self.to_immediate(self.instr.input_at_mut(index))
    }

    #[inline]
    pub unsafe fn input_operand(&self, index: usize, extra: i32) -> Operand {
        self.to_operand(self.instr.input_at_mut(index), extra)
    }

    #[inline]
    pub unsafe fn output_operand(&self) -> Operand { self.to_operand(self.instr.output_mut(), 0) }

    #[inline]
    pub unsafe fn to_immediate(&self, operand: Ptr<InstructionOperand>) -> Immediate {
        let constant = self.to_constant(operand);
        if matches!(constant.type_(), ConstantType::CompressedHeapObject) {
            check!(true, c"COMPRESS_POINTERS_BOOL");
            check!(true, c"V8_STATIC_ROOTS_BOOL || !gen_->isolate()->bootstrapper()");
            let object = constant.to_heap_object();
            let mut root_index = RootIndex::UndefinedValue;
            if self.gen_.isolate().roots_table().is_root_handle(object, root_index.p()) {
                check!(RootsTable::is_read_only(root_index), c"RootsTable::IsReadOnly(root_index)");
                return Immediate::new(MacroAssemblerBase::read_only_root_ptr_with_isolate(
                    root_index,
                    self.gen_.isolate(),
                ) as i32);
            }
            return self.gen_.masm().compressed_object_immediate(object);
        }
        if matches!(constant.type_(), ConstantType::Float64) {
            rt::dcheck!(0 == constant.to_float64().as_uint64());
            return Immediate::new(0);
        }
        Immediate::with_rmode(constant.to_int32(), constant.rmode())
    }

    #[inline]
    // DCHECK(op->is_stack_slot() || op->is_fp_stack_slot());
    pub unsafe fn to_operand(&self, op: Ptr<InstructionOperand>, extra: i32) -> Operand {
        self.slot_to_operand(AllocatedOperand::cast_mut(op).index(), extra)
    }

    #[inline]
    pub unsafe fn slot_to_operand(&self, slot_index: i32, extra: i32) -> Operand {
        let offset = self.frame_access_state().get_frame_offset(slot_index);
        rt::local!(
            v = Operand::construct(
                if offset.from_stack_pointer() { RSP } else { RBP },
                offset.offset().wrapping_add(extra)
            )
        );
        *v
    }

    #[inline]
    pub unsafe fn next_offset(offset: Ptr<usize>) -> usize {
        let i = *offset;
        *offset.m() = (*offset).wrapping_add(1);
        i
    }

    #[inline]
    pub unsafe fn scale_for(one: AddressingMode, mode: AddressingMode) -> ScaleFactor {
        const { assert!(0 == ScaleFactor::Times1 as i32) };
        const { assert!(1 == ScaleFactor::Times2 as i32) };
        const { assert!(2 == ScaleFactor::Times4 as i32) };
        const { assert!(3 == ScaleFactor::Times8 as i32) };
        let scale = mode as i32 - one as i32;
        rt::dcheck!(scale >= 0 && scale < 4);
        ScaleFactor::from_raw(scale as i8)
    }

    #[inline]
    pub unsafe fn memory_operand_addressing_mode(&self, mode: AddressingMode, offset: Ptr<usize>) -> Operand {
        match mode {
            AddressingMode::Mode_MR => {
                let a = Self::next_offset(offset);
                let base = self.input_register(a);
                let disp: i32 = 0;
                rt::local!(v = Operand::construct(base, disp));
                *v
            }
            AddressingMode::Mode_MRI => {
                let a = Self::next_offset(offset);
                let base = self.input_register(a);
                let disp = self.input_int32(Self::next_offset(offset));
                rt::local!(v = Operand::construct(base, disp));
                *v
            }
            AddressingMode::Mode_MR1
            | AddressingMode::Mode_MR2
            | AddressingMode::Mode_MR4
            | AddressingMode::Mode_MR8 => {
                let a = Self::next_offset(offset);
                let base = self.input_register(a);
                let a_2 = Self::next_offset(offset);
                let index = self.input_register(a_2);
                let scale = Self::scale_for(AddressingMode::Mode_MR1, mode);
                let disp: i32 = 0;
                rt::local!(v = Operand::construct_with_index(base, index, scale, disp));
                *v
            }
            AddressingMode::Mode_MR1I
            | AddressingMode::Mode_MR2I
            | AddressingMode::Mode_MR4I
            | AddressingMode::Mode_MR8I => {
                let a = Self::next_offset(offset);
                let base = self.input_register(a);
                let a_2 = Self::next_offset(offset);
                let index = self.input_register(a_2);
                let scale = Self::scale_for(AddressingMode::Mode_MR1I, mode);
                let disp = self.input_int32(Self::next_offset(offset));
                rt::local!(v = Operand::construct_with_index(base, index, scale, disp));
                *v
            }
            AddressingMode::Mode_M1 => {
                let a = Self::next_offset(offset);
                let base = self.input_register(a);
                let disp: i32 = 0;
                rt::local!(v = Operand::construct(base, disp));
                *v
            }
            AddressingMode::Mode_M2 => {
                // Should use kModeMR with more compact encoding instead
                unreachable!()
            }
            AddressingMode::Mode_M4 | AddressingMode::Mode_M8 => {
                let a = Self::next_offset(offset);
                let index = self.input_register(a);
                let scale = Self::scale_for(AddressingMode::Mode_M1, mode);
                let disp: i32 = 0;
                rt::local!(v = Operand::construct_with_scale(index, scale, disp));
                *v
            }
            AddressingMode::Mode_M1I
            | AddressingMode::Mode_M2I
            | AddressingMode::Mode_M4I
            | AddressingMode::Mode_M8I => {
                let a = Self::next_offset(offset);
                let index = self.input_register(a);
                let scale = Self::scale_for(AddressingMode::Mode_M1I, mode);
                let disp = self.input_int32(Self::next_offset(offset));
                rt::local!(v = Operand::construct_with_scale(index, scale, disp));
                *v
            }
            AddressingMode::Mode_Root => {
                let base = ROOT_REGISTER;
                let disp = self.input_int32(Self::next_offset(offset));
                rt::local!(v = Operand::construct(base, disp));
                *v
            }
            AddressingMode::Mode_MCR => {
                let base = PTR_COMPR_CAGE_BASE_REGISTER;
                let a = Self::next_offset(offset);
                let index = self.input_register(a);
                let scale = ScaleFactor::Times1;
                let disp: i32 = 0;
                rt::local!(v = Operand::construct_with_index(base, index, scale, disp));
                *v
            }
            AddressingMode::Mode_MCRI => {
                let base = PTR_COMPR_CAGE_BASE_REGISTER;
                let a = Self::next_offset(offset);
                let index = self.input_register(a);
                let scale = ScaleFactor::Times1;
                let disp = self.input_int32(Self::next_offset(offset));
                rt::local!(v = Operand::construct_with_index(base, index, scale, disp));
                *v
            }
            AddressingMode::Mode_None => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn memory_operand(&self, offset: Ptr<usize>) -> Operand {
        self.memory_operand_addressing_mode(AddressingModeField::decode(self.instr.opcode()), offset)
    }

    #[inline]
    pub unsafe fn memory_operand_usize(&self, mut first_input: usize) -> Operand {
        self.memory_operand(first_input.p())
    }
}

pub unsafe fn has_addressing_mode(instr: Ptr<Instruction>) -> bool {
    !matches!(instr.addressing_mode(), AddressingMode::Mode_None)
}

pub unsafe fn has_immediate_input(instr: Ptr<Instruction>, index: usize) -> bool {
    instr.input_at_mut(index).is_immediate()
}

pub unsafe fn has_register_input(instr: Ptr<Instruction>, index: usize) -> bool {
    instr.input_at_mut(index).is_register()
}

/// Returns the number of padding slots (0 or 1) that must be reserved in
/// addition to {extra_slots} slots that the caller is about to push, so that
/// rsp is correctly aligned at the call. Must be called while assembling the
/// instruction that triggers the call, since it inspects the current
/// {FrameAccessState}:
///
///  When V8_X64_16BYTE_STACK_ALIGNMENT_BOOL is true:
///  - With a frame, the total frame size is even after Frame::align_frame, so
///    rsp is aligned in the body of the function.
///  - Without a frame, only the return address has been pushed since the
///    (aligned) call into this code, so rsp is misaligned by 8.
///  - {sp_delta} counts the slots pushed since then.
///
/// Always returns 0 when the flag is off.
pub unsafe fn call_alignment_padding_slots(state: Ptr<FrameAccessState>, extra_slots: i32) -> i32 { 0 }

/// If {needs_padding} is true, emits code to reserve a stack padding slot on
/// construction and reclaim it on destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignStackForOutOfLineCallScope {
    pub masm: Ptr<MacroAssembler>,
    pub needs_padding: bool,
}

impl AlignStackForOutOfLineCallScope {
    #[inline]
    pub unsafe fn new(masm: Ptr<MacroAssembler>, needs_padding: bool) -> Self {
        let this = Self { masm, needs_padding };
        rt::dcheck!(!this.needs_padding);
        if this.needs_padding {
            this.masm.allocate_stack_space_i32(SYSTEM_POINTER_SIZE);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.needs_padding {
            self.masm.addq::<Register, Immediate>(RSP, Immediate::new(SYSTEM_POINTER_SIZE));
        }
    }
}

impl rt::Destroy for AlignStackForOutOfLineCallScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AlignStackForOutOfLineCallScope) { AlignStackForOutOfLineCallScope::destroy(&*this) }
}

/// The stubs for write barriers save the FP registers, but only 128 bits of
/// each, and the C++ code that they call may change the other half. So functions
/// with 256-bit values save their registers themselves.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveSimd256RegistersScope {
    pub masm: Ptr<MacroAssembler>,
    pub uses_simd256: bool,
}

impl SaveSimd256RegistersScope {
    #[inline]
    pub unsafe fn new(masm: Ptr<MacroAssembler>, uses_simd256: bool) -> Self {
        let this = Self { masm, uses_simd256 };
        if this.uses_simd256 {
            this.masm.push_all_xmm_register(ALLOCATABLE_DOUBLE_REGISTERS, SIMD256_SIZE);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.uses_simd256 {
            self.masm.pop_all_xmm_register(ALLOCATABLE_DOUBLE_REGISTERS, SIMD256_SIZE);
        }
    }
}

impl rt::Destroy for SaveSimd256RegistersScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveSimd256RegistersScope) { SaveSimd256RegistersScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineLoadFloat32NaN {
    pub base: OutOfLineCode,
    pub result: XMMRegister,
}

rt::derives!(OutOfLineLoadFloat32NaN, base: OutOfLineCode);

impl OutOfLineLoadFloat32NaN {
    #[inline]
    pub unsafe fn destroy(&self) { OutOfLineCode::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, gen_: Ptr<CodeGenerator>, result: XMMRegister) {
        OutOfLineCode::construct(self, gen_);
        self.m().vptr = Ptr::new(rt::table!(OUT_OF_LINE_LOAD_FLOAT32_NAN_VTABLE));
        self.m().result = result;
    }

    #[inline]
    pub unsafe fn generate(&self) {
        self.masm().xorps(self.result, self.result);
        self.masm().divss(self.result, self.result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineLoadFloat32NaNVtable {
    pub destroy: unsafe fn(*mut OutOfLineLoadFloat32NaN),
    pub delete: unsafe fn(*mut OutOfLineLoadFloat32NaN),
    pub generate: unsafe fn(*mut OutOfLineLoadFloat32NaN),
}

pub static OUT_OF_LINE_LOAD_FLOAT32_NAN_VTABLE: rt::Const<(rt::VTable<OutOfLineLoadFloat32NaNVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OutOfLineLoadFloat32NaNVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<OutOfLineLoadFloat32NaN>());
            },
            generate: |p0| unsafe { (*p0).generate() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineLoadFloat64NaN {
    pub base: OutOfLineCode,
    pub result: XMMRegister,
}

rt::derives!(OutOfLineLoadFloat64NaN, base: OutOfLineCode);

impl OutOfLineLoadFloat64NaN {
    #[inline]
    pub unsafe fn destroy(&self) { OutOfLineCode::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, gen_: Ptr<CodeGenerator>, result: XMMRegister) {
        OutOfLineCode::construct(self, gen_);
        self.m().vptr = Ptr::new(rt::table!(OUT_OF_LINE_LOAD_FLOAT64_NAN_VTABLE));
        self.m().result = result;
    }

    #[inline]
    pub unsafe fn generate(&self) {
        self.masm().xorpd(self.result, self.result);
        self.masm().divsd(self.result, self.result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineLoadFloat64NaNVtable {
    pub destroy: unsafe fn(*mut OutOfLineLoadFloat64NaN),
    pub delete: unsafe fn(*mut OutOfLineLoadFloat64NaN),
    pub generate: unsafe fn(*mut OutOfLineLoadFloat64NaN),
}

pub static OUT_OF_LINE_LOAD_FLOAT64_NAN_VTABLE: rt::Const<(rt::VTable<OutOfLineLoadFloat64NaNVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OutOfLineLoadFloat64NaNVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<OutOfLineLoadFloat64NaN>());
            },
            generate: |p0| unsafe { (*p0).generate() },
        },
    },));

/// Undoes an addition or a subtraction that has overflowed, before a
/// deoptimization: the frame state needs the first input, which the output has
/// overwritten.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineRestoreInput {
    pub base: OutOfLineCode,
    pub gen_: Ptr<CodeGenerator>,
    pub instr: Ptr<Instruction>,
    pub deopt_exit: Ptr<Label>,
}

rt::derives!(OutOfLineRestoreInput, base: OutOfLineCode);

impl OutOfLineRestoreInput {
    #[inline]
    pub unsafe fn destroy(&self) { OutOfLineCode::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, gen_: Ptr<CodeGenerator>, instr: Ptr<Instruction>, deopt_exit: Ptr<Label>) {
        OutOfLineCode::construct(self, gen_);
        self.m().vptr = Ptr::new(rt::table!(OUT_OF_LINE_RESTORE_INPUT_VTABLE));
        self.m().gen_ = gen_;
        self.m().instr = instr;
        self.m().deopt_exit = deopt_exit;
        rt::dcheck!(Self::is_needed(instr));
    }

    #[inline]
    pub unsafe fn is_needed(instr: Ptr<Instruction>) -> bool {
        match instr.arch_opcode() {
            ArchOpcode::X64Add32 | ArchOpcode::X64Sub32 | ArchOpcode::X64Add | ArchOpcode::X64Sub => {}
            _ => return false,
        }
        // What the frame state needs after the instruction is never in the place of
        // the output, so this can only be the overwritten input.
        let mut i = <BitField<i32, 25, 7>>::decode::<{ <BitField<i32, 25, 7>>::MASK_I32 }, { BIT_FIELD_SHIFT_25 }>(
            instr.opcode(),
        ) as usize;
        while i < instr.input_count() {
            if instr.input_at_mut(i).equals_canonicalized(instr.output_mut()) {
                return true;
            }
            i += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn generate(&self) {
        let i = X64OperandConverter::new(self.gen_, self.instr);
        match self.instr.arch_opcode() {
            ArchOpcode::X64Add32 => {
                if has_immediate_input(self.instr, 1) {
                    self.masm().subl::<Register, Immediate>(i.output_register(0), i.input_immediate(1));
                } else if has_register_input(self.instr, 1) {
                    self.masm().subl::<Register, Register>(i.output_register(0), i.input_register(1));
                } else {
                    self.masm().subl_register(i.output_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Sub32 => {
                if has_immediate_input(self.instr, 1) {
                    self.masm().addl::<Register, Immediate>(i.output_register(0), i.input_immediate(1));
                } else if has_register_input(self.instr, 1) {
                    self.masm().addl::<Register, Register>(i.output_register(0), i.input_register(1));
                } else {
                    self.masm().addl_register(i.output_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Add => {
                if has_immediate_input(self.instr, 1) {
                    self.masm().subq_ps::<Register, Immediate>(i.output_register(0), i.input_immediate(1));
                } else if has_register_input(self.instr, 1) {
                    self.masm().subq_ps::<Register, Register>(i.output_register(0), i.input_register(1));
                } else {
                    self.masm().subq_ps::<Register, Operand>(i.output_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Sub => {
                if has_immediate_input(self.instr, 1) {
                    self.masm().addq::<Register, Immediate>(i.output_register(0), i.input_immediate(1));
                } else if has_register_input(self.instr, 1) {
                    self.masm().addq::<Register, Register>(i.output_register(0), i.input_register(1));
                } else {
                    self.masm().addq::<Register, Operand>(i.output_register(0), i.input_operand(1, 0));
                }
            }
            _ => {
                unreachable!();
            }
        }
        self.masm().jmp(self.deopt_exit, LabelDistance::Far);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineRestoreInputVtable {
    pub destroy: unsafe fn(*mut OutOfLineRestoreInput),
    pub delete: unsafe fn(*mut OutOfLineRestoreInput),
    pub generate: unsafe fn(*mut OutOfLineRestoreInput),
}

pub static OUT_OF_LINE_RESTORE_INPUT_VTABLE: rt::Const<(rt::VTable<OutOfLineRestoreInputVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OutOfLineRestoreInputVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<OutOfLineRestoreInput>());
            },
            generate: |p0| unsafe { (*p0).generate() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineTruncateDoubleToI {
    pub base: OutOfLineCode,
    pub result: Register,
    pub input: XMMRegister,
    pub stub_mode: StubCallMode,
    pub unwinding_info_writer: Ptr<UnwindingInfoWriter>,
    pub isolate: Ptr<Isolate>,
    pub zone: Ptr<Zone>,
    /// Bytes reserved below rsp around the call (input slot + optional padding).
    pub stack_space: i32,
}

rt::derives!(OutOfLineTruncateDoubleToI, base: OutOfLineCode);

impl OutOfLineTruncateDoubleToI {
    #[inline]
    pub unsafe fn destroy(&self) { OutOfLineCode::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        gen_: Ptr<CodeGenerator>,
        result: Register,
        input: XMMRegister,
        stub_mode: StubCallMode,
        unwinding_info_writer: Ptr<UnwindingInfoWriter>,
    ) {
        OutOfLineCode::construct(self, gen_);
        self.m().vptr = Ptr::new(rt::table!(OUT_OF_LINE_TRUNCATE_DOUBLE_TO_I_VTABLE));
        self.m().result = result;
        self.m().input = input;
        self.m().stub_mode = stub_mode;
        self.m().unwinding_info_writer = unwinding_info_writer;
        self.m().isolate = gen_.isolate();
        self.m().zone = gen_.zone();
        self.m().stack_space = DOUBLE_SIZE
            .wrapping_add(call_alignment_padding_slots(gen_.frame_access_state(), 1).wrapping_mul(SYSTEM_POINTER_SIZE));
    }

    #[inline]
    pub unsafe fn generate(&self) {
        // Stack layout at the call to DoubleToI:
        //
        //   [padding]          <- only with 16-byte stack alignment, if needed
        //   input double       <- rsp (16-byte aligned with the flag on)
        //   (return address)   <- pushed by the call
        //
        // The double has to be at [rsp] (the builtin reads it at a fixed offset
        // above its return address), so the padding goes above it, at the
        // highest address, like argument padding elsewhere.
        self.masm().allocate_stack_space_i32(self.stack_space);
        self.unwinding_info_writer.maybe_increase_base_offset_at(self.masm().pc_offset(), self.stack_space);
        self.masm().movsd::<Operand, XMMRegister>(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            self.input,
        );
        if matches!(self.stub_mode, StubCallMode::CallWasmRuntimeStub) {
            // A direct call to a builtin. Just encode the builtin index. This will be
            // patched when the code is added to the native module and copied into
            // wasm code space.
            self.masm().near_call(builtin::DoubleToI as isize, RelocInfoMode::WASM_STUB_CALL);
        } else {
            // With embedded builtins we do not need the isolate here. This allows
            // the call to be generated asynchronously.
            self.masm().call_builtin(builtin::DoubleToI);
        }
        self.masm().movl::<Register, Operand>(self.result, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        self.masm().addq::<Register, Immediate>(RSP, Immediate::new(self.stack_space));
        self.unwinding_info_writer
            .maybe_increase_base_offset_at(self.masm().pc_offset(), self.stack_space.wrapping_neg());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineTruncateDoubleToIVtable {
    pub destroy: unsafe fn(*mut OutOfLineTruncateDoubleToI),
    pub delete: unsafe fn(*mut OutOfLineTruncateDoubleToI),
    pub generate: unsafe fn(*mut OutOfLineTruncateDoubleToI),
}

pub static OUT_OF_LINE_TRUNCATE_DOUBLE_TO_I_VTABLE: rt::Const<(rt::VTable<OutOfLineTruncateDoubleToIVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OutOfLineTruncateDoubleToIVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<OutOfLineTruncateDoubleToI>());
            },
            generate: |p0| unsafe { (*p0).generate() },
        },
    },));

/// Computes a remainder with x87 instructions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineFloat64Mod {
    pub base: OutOfLineCode,
    pub result: XMMRegister,
    pub lhs: XMMRegister,
    pub rhs: XMMRegister,
    pub unwinding_info_writer: Ptr<UnwindingInfoWriter>,
}

rt::derives!(OutOfLineFloat64Mod, base: OutOfLineCode);

impl OutOfLineFloat64Mod {
    #[inline]
    pub unsafe fn destroy(&self) { OutOfLineCode::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        gen_: Ptr<CodeGenerator>,
        result: XMMRegister,
        lhs: XMMRegister,
        rhs: XMMRegister,
        unwinding_info_writer: Ptr<UnwindingInfoWriter>,
    ) {
        OutOfLineCode::construct(self, gen_);
        self.m().vptr = Ptr::new(rt::table!(OUT_OF_LINE_FLOAT64_MOD_VTABLE));
        self.m().result = result;
        self.m().lhs = lhs;
        self.m().rhs = rhs;
        self.m().unwinding_info_writer = unwinding_info_writer;
    }

    #[inline]
    pub unsafe fn generate(&self) {
        self.masm().allocate_stack_space_i32(DOUBLE_SIZE);
        self.unwinding_info_writer.maybe_increase_base_offset_at(self.masm().pc_offset(), DOUBLE_SIZE);
        // Move values to st(0) and st(1).
        self.masm().movsd::<Operand, XMMRegister>(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            self.rhs,
        );
        self.masm().fld_d({
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        self.masm().movsd::<Operand, XMMRegister>(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            self.lhs,
        );
        self.masm().fld_d({
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        // Loop while fprem isn't done.
        let mut mod_loop = Label::new();
        self.masm().bind(mod_loop.p());
        // This instructions traps on all kinds inputs, but we are assuming the
        // floating point control word is set to ignore them all.
        self.masm().fprem();
        // The following 2 instruction implicitly use rax.
        self.masm().fnstsw_ax();
        if CpuFeatures::is_supported(CpuFeature::SAHF) {
            self.masm().sahf();
        } else {
            self.masm().shrl_register(RAX, Immediate::new(8));
            self.masm().andl_register::<Immediate>(RAX, Immediate::new(0xFF));
            self.masm().pushq(RAX);
            self.unwinding_info_writer.maybe_increase_base_offset_at(self.masm().pc_offset(), SYSTEM_POINTER_SIZE);
            self.masm().popfq();
            self.unwinding_info_writer.maybe_increase_base_offset_at(self.masm().pc_offset(), -SYSTEM_POINTER_SIZE);
        }
        self.masm().j(Condition::ParityEven, mod_loop.p(), LabelDistance::Far);
        // Move output to stack and clean up.
        self.masm().fstp(1);
        self.masm().fstp_d({
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        self.masm().movsd::<XMMRegister, Operand>(self.result, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        self.masm().addq::<Register, Immediate>(RSP, Immediate::new(DOUBLE_SIZE));
        self.unwinding_info_writer.maybe_increase_base_offset_at(self.masm().pc_offset(), -DOUBLE_SIZE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineFloat64ModVtable {
    pub destroy: unsafe fn(*mut OutOfLineFloat64Mod),
    pub delete: unsafe fn(*mut OutOfLineFloat64Mod),
    pub generate: unsafe fn(*mut OutOfLineFloat64Mod),
}

pub static OUT_OF_LINE_FLOAT64_MOD_VTABLE: rt::Const<(rt::VTable<OutOfLineFloat64ModVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OutOfLineFloat64ModVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<OutOfLineFloat64Mod>());
            },
            generate: |p0| unsafe { (*p0).generate() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineRecordWrite {
    pub base: OutOfLineCode,
    pub object: Register,
    pub operand: Operand,
    pub value: Register,
    pub scratch0: Register,
    pub scratch1: Register,
    pub mode: RecordWriteMode,
    pub stub_mode: StubCallMode,
    pub zone: Ptr<Zone>,
    pub trusted_pointer_tag: TrustedPointerTag,
    pub needs_stack_padding: bool,
    pub uses_simd256: bool,
}

rt::derives!(OutOfLineRecordWrite, base: OutOfLineCode);

impl OutOfLineRecordWrite {
    #[inline]
    pub unsafe fn destroy(&self) { OutOfLineCode::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        gen_: Ptr<CodeGenerator>,
        object: Register,
        operand: Operand,
        value: Register,
        scratch0: Register,
        scratch1: Register,
        mode: RecordWriteMode,
        stub_mode: StubCallMode,
        trusted_pointer_tag: TrustedPointerTag,
    ) {
        OutOfLineCode::construct(self, gen_);
        self.m().vptr = Ptr::new(rt::table!(OUT_OF_LINE_RECORD_WRITE_VTABLE));
        self.m().object = object;
        self.m().operand = operand;
        self.m().value = value;
        self.m().scratch0 = scratch0;
        self.m().scratch1 = scratch1;
        self.m().mode = mode;
        self.m().stub_mode = stub_mode;
        self.m().zone = gen_.zone();
        self.m().trusted_pointer_tag = trusted_pointer_tag;
        self.m().needs_stack_padding = call_alignment_padding_slots(gen_.frame_access_state(), 0) != 0;
        self.m().uses_simd256 = gen_.instructions().has_simd256_virtual_registers();
        rt::dcheck!(!are_aliased(object, scratch0, scratch1));
        rt::dcheck!(!are_aliased(value, scratch0, scratch1));
    }

    #[inline]
    pub unsafe fn generate(&self) {
        // No need to check value page flags with the indirect pointer write barrier
        // because the value is always an ExposedTrustedObject.
        if !matches!(self.mode, RecordWriteMode::ValueIsTrustedPointer) {
            // Don't decompress {value} in place: it can be the base of a later load
            // that decompresses it with its addressing mode.
            let value = SCRATCH_REGISTER;
            self.masm().decompress_tagged_register(value, self.value);
            self.masm().check_page_flag(
                value,
                self.scratch0,
                MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
                Condition::ZERO,
                self.exit(),
                LabelDistance::Far,
            );
        }
        self.masm().leaq(self.scratch1, self.operand);
        let save_fp_mode: SaveFPRegsMode =
            if self.frame().did_allocate_double_registers() { SaveFPRegsMode::Save } else { SaveFPRegsMode::Ignore };
        let _save_registers = rt::scoped(SaveSimd256RegistersScope::new(self.masm(), self.uses_simd256));
        // Keep rsp 16-byte aligned at the stub call (16-byte stack alignment
        // only). Note that {operand} was already materialized into {scratch1}
        // above, so moving rsp here is safe even if it is rsp-relative.
        let _align_stack = rt::scoped(AlignStackForOutOfLineCallScope::new(self.masm(), self.needs_stack_padding));
        if matches!(self.mode, RecordWriteMode::ValueIsEphemeronKey) {
            self.masm().call_ephemeron_key_barrier(self.object, self.scratch1, save_fp_mode);
        } else if matches!(self.mode, RecordWriteMode::ValueIsTrustedPointer) {
            // We must have a valid trusted pointer tag here. Otherwise, we risk not
            // invoking the correct write barrier, which may lead to subtle issues.
            check!(
                is_valid_trusted_pointer_tag(self.trusted_pointer_tag),
                c"IsValidTrustedPointerTag(trusted_pointer_tag_)"
            );
            self.masm().call_trusted_pointer_barrier(
                self.object,
                self.scratch1,
                save_fp_mode,
                self.trusted_pointer_tag,
            );
        } else if matches!(self.stub_mode, StubCallMode::CallWasmRuntimeStub) {
            // A direct call to a wasm runtime stub defined in this module.
            // Just encode the stub index. This will be patched when the code
            // is added to the native module and copied into wasm code space.
            self.masm().call_record_write_stub_save_registers(
                self.object,
                self.scratch1,
                save_fp_mode,
                StubCallMode::CallWasmRuntimeStub,
            );
        } else {
            self.masm().call_record_write_stub_save_registers(
                self.object,
                self.scratch1,
                save_fp_mode,
                StubCallMode::CallBuiltinPointer,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineRecordWriteVtable {
    pub destroy: unsafe fn(*mut OutOfLineRecordWrite),
    pub delete: unsafe fn(*mut OutOfLineRecordWrite),
    pub generate: unsafe fn(*mut OutOfLineRecordWrite),
}

pub static OUT_OF_LINE_RECORD_WRITE_VTABLE: rt::Const<(rt::VTable<OutOfLineRecordWriteVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OutOfLineRecordWriteVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<OutOfLineRecordWrite>());
            },
            generate: |p0| unsafe { (*p0).generate() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineVerifySkippedWriteBarrier {
    pub base: OutOfLineCode,
    pub object: Register,
    pub value: Register,
    pub scratch: Register,
    pub zone: Ptr<Zone>,
    pub needs_stack_padding: bool,
    pub uses_simd256: bool,
}

rt::derives!(OutOfLineVerifySkippedWriteBarrier, base: OutOfLineCode);

impl OutOfLineVerifySkippedWriteBarrier {
    #[inline]
    pub unsafe fn destroy(&self) { OutOfLineCode::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, gen_: Ptr<CodeGenerator>, object: Register, value: Register, scratch: Register) {
        OutOfLineCode::construct(self, gen_);
        self.m().vptr = Ptr::new(rt::table!(OUT_OF_LINE_VERIFY_SKIPPED_WRITE_BARRIER_VTABLE));
        self.m().object = object;
        self.m().value = value;
        self.m().scratch = scratch;
        self.m().zone = gen_.zone();
        self.m().needs_stack_padding = call_alignment_padding_slots(gen_.frame_access_state(), 0) != 0;
        self.m().uses_simd256 = gen_.instructions().has_simd256_virtual_registers();
    }

    #[inline]
    pub unsafe fn generate(&self) {
        // Like in OutOfLineRecordWrite, {value} must not change.
        let value = SCRATCH_REGISTER;
        self.masm().decompress_tagged_register(value, self.value);
        self.masm().pre_check_skipped_write_barrier(self.object, value, self.scratch, self.exit());
        let save_fp_mode: SaveFPRegsMode =
            if self.frame().did_allocate_double_registers() { SaveFPRegsMode::Save } else { SaveFPRegsMode::Ignore };
        let _save_registers = rt::scoped(SaveSimd256RegistersScope::new(self.masm(), self.uses_simd256));
        let _align_stack = rt::scoped(AlignStackForOutOfLineCallScope::new(self.masm(), self.needs_stack_padding));
        self.masm().call_verify_skipped_write_barrier_stub_save_registers(self.object, value, save_fp_mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineVerifySkippedWriteBarrierVtable {
    pub destroy: unsafe fn(*mut OutOfLineVerifySkippedWriteBarrier),
    pub delete: unsafe fn(*mut OutOfLineVerifySkippedWriteBarrier),
    pub generate: unsafe fn(*mut OutOfLineVerifySkippedWriteBarrier),
}

pub static OUT_OF_LINE_VERIFY_SKIPPED_WRITE_BARRIER_VTABLE: rt::Const<(
    rt::VTable<OutOfLineVerifySkippedWriteBarrierVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OutOfLineVerifySkippedWriteBarrierVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<OutOfLineVerifySkippedWriteBarrier>(),
            );
        },
        generate: |p0| unsafe { (*p0).generate() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineVerifySkippedTrustedWriteBarrier {
    pub base: OutOfLineCode,
    pub object: Register,
    pub value: Register,
    pub zone: Ptr<Zone>,
    pub needs_stack_padding: bool,
    pub uses_simd256: bool,
}

rt::derives!(OutOfLineVerifySkippedTrustedWriteBarrier, base: OutOfLineCode);

impl OutOfLineVerifySkippedTrustedWriteBarrier {
    #[inline]
    pub unsafe fn destroy(&self) { OutOfLineCode::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, gen_: Ptr<CodeGenerator>, object: Register, value: Register) {
        OutOfLineCode::construct(self, gen_);
        self.m().vptr = Ptr::new(rt::table!(OUT_OF_LINE_VERIFY_SKIPPED_TRUSTED_WRITE_BARRIER_VTABLE));
        self.m().object = object;
        self.m().value = value;
        self.m().zone = gen_.zone();
        self.m().needs_stack_padding = call_alignment_padding_slots(gen_.frame_access_state(), 0) != 0;
        self.m().uses_simd256 = gen_.instructions().has_simd256_virtual_registers();
    }

    #[inline]
    pub unsafe fn generate(&self) {
        let save_fp_mode: SaveFPRegsMode =
            if self.frame().did_allocate_double_registers() { SaveFPRegsMode::Save } else { SaveFPRegsMode::Ignore };
        let _save_registers = rt::scoped(SaveSimd256RegistersScope::new(self.masm(), self.uses_simd256));
        let _align_stack = rt::scoped(AlignStackForOutOfLineCallScope::new(self.masm(), self.needs_stack_padding));
        self.masm().call_verify_skipped_trusted_write_barrier_stub_save_registers(
            self.object,
            self.value,
            save_fp_mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineVerifySkippedTrustedWriteBarrierVtable {
    pub destroy: unsafe fn(*mut OutOfLineVerifySkippedTrustedWriteBarrier),
    pub delete: unsafe fn(*mut OutOfLineVerifySkippedTrustedWriteBarrier),
    pub generate: unsafe fn(*mut OutOfLineVerifySkippedTrustedWriteBarrier),
}

pub static OUT_OF_LINE_VERIFY_SKIPPED_TRUSTED_WRITE_BARRIER_VTABLE: rt::Const<(
    rt::VTable<OutOfLineVerifySkippedTrustedWriteBarrierVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OutOfLineVerifySkippedTrustedWriteBarrierVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<OutOfLineVerifySkippedTrustedWriteBarrier>(),
            );
        },
        generate: |p0| unsafe { (*p0).generate() },
    },
},));

pub unsafe fn emit_store<const ORDER: u32>(
    masm: Ptr<MacroAssembler>,
    operand: Operand,
    value: Register,
    rep: MachineRepresentation,
) -> i32 {
    let mut store_instr_offset: i32 = 0;
    if ORDER == MEMORY_ORDER_RELAXED || ORDER == MEMORY_ORDER_RELEASE {
        store_instr_offset = masm.pc_offset();
        match rep {
            MachineRepresentation::Word8 => {
                masm.movb_operand(operand, value);
            }
            MachineRepresentation::Word16 => {
                masm.movw_operand(operand, value);
            }
            MachineRepresentation::Word32 => {
                masm.movl::<Operand, Register>(operand, value);
            }
            MachineRepresentation::Word64 => {
                Assembler::movq::<Operand, Register>(&*masm, operand, value);
            }
            MachineRepresentation::Tagged => {
                masm.store_tagged_field_register(operand, value);
            }
            MachineRepresentation::SandboxedPointer => {
                masm.store_sandboxed_pointer_field(operand, value);
            }
            MachineRepresentation::TrustedPointer => {
                masm.store_trusted_pointer_field(operand, value);
            }
            _ => {
                unreachable!();
            }
        }
        return store_instr_offset;
    }
    // DCHECK_EQ(order, std::memory_order_seq_cst);
    match rep {
        MachineRepresentation::Word8 => {
            Assembler::movq::<Register, Register>(&*masm, SCRATCH_REGISTER, value);
            store_instr_offset = masm.pc_offset();
            masm.xchgb(SCRATCH_REGISTER, operand);
        }
        MachineRepresentation::Word16 => {
            Assembler::movq::<Register, Register>(&*masm, SCRATCH_REGISTER, value);
            store_instr_offset = masm.pc_offset();
            masm.xchgw(SCRATCH_REGISTER, operand);
        }
        MachineRepresentation::Word32 => {
            Assembler::movq::<Register, Register>(&*masm, SCRATCH_REGISTER, value);
            store_instr_offset = masm.pc_offset();
            masm.xchgl(SCRATCH_REGISTER, operand);
        }
        MachineRepresentation::Word64 => {
            Assembler::movq::<Register, Register>(&*masm, SCRATCH_REGISTER, value);
            store_instr_offset = masm.pc_offset();
            masm.xchgq::<Operand>(SCRATCH_REGISTER, operand);
        }
        MachineRepresentation::Tagged => {
            masm.movl::<Register, Register>(SCRATCH_REGISTER, value);
            store_instr_offset = masm.pc_offset();
            masm.xchgl(SCRATCH_REGISTER, operand);
        }
        _ => {
            unreachable!();
        }
    }
    store_instr_offset
}

impl<const ORDER: u32> EmitStore<Register, ORDER> for Ptr<MacroAssembler> {
    #[inline(always)]
    unsafe fn emit_store(masm: Self, operand: Operand, value: Register, rep: MachineRepresentation) -> i32 {
        emit_store::<ORDER>(masm, operand, value, rep)
    }
}

pub unsafe fn emit_store_immediate(
    masm: Ptr<MacroAssembler>,
    operand: Operand,
    value: Immediate,
    rep: MachineRepresentation,
) -> i32 {
    let store_instr_offset = masm.pc_offset();
    match rep {
        MachineRepresentation::Word8 => {
            masm.movb_operand_immediate(operand, value);
        }
        MachineRepresentation::Word16 => {
            masm.movw_operand_immediate(operand, value);
        }
        MachineRepresentation::Word32 => {
            masm.movl::<Operand, Immediate>(operand, value);
        }
        MachineRepresentation::Word64 => {
            Assembler::movq::<Operand, Immediate>(&*masm, operand, value);
        }
        MachineRepresentation::Tagged => {
            masm.store_tagged_field(operand, value);
        }
        _ => {
            unreachable!();
        }
    }
    store_instr_offset
}

rt::forward!(Ptr<MacroAssembler> as EmitStore<Immediate, { memory_order_::RELAXED }>: emit_store(masm: Self, operand: Operand, value: Immediate, rep: MachineRepresentation) -> i32 = emit_store_immediate);

/// As long as the upper halves of 256-bit registers are in use, instructions
/// with an SSE encoding have to keep them, and so wait for the last value of
/// their output register. That makes code that was compiled for SSE, as most C++
/// code is, up to three times slower. Therefore functions with 256-bit values
/// clear the upper halves before calls and returns. Calls clobber all registers,
/// so none of them holds a value then.
pub unsafe fn clear_upper_halves_if_needed(gen_: Ptr<CodeGenerator>) {
    if !gen_.instructions().has_simd256_virtual_registers() {
        return;
    }
    gen_.masm().vzeroupper();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmOutOfLineTrap {
    pub base: OutOfLineCode,
    pub gen_: Ptr<CodeGenerator>,
    pub instr: Ptr<Instruction>,
}

rt::derives!(WasmOutOfLineTrap, base: OutOfLineCode);

impl WasmOutOfLineTrap {
    #[inline]
    pub unsafe fn destroy(&self) { OutOfLineCode::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, gen_: Ptr<CodeGenerator>, instr: Ptr<Instruction>) {
        OutOfLineCode::construct(self, gen_);
        self.m().vptr = Ptr::new(rt::table!(WASM_OUT_OF_LINE_TRAP_VTABLE));
        self.m().gen_ = gen_;
        self.m().instr = instr;
    }

    #[inline]
    pub unsafe fn generate(&self) {
        let i = X64OperandConverter::new(self.gen_, self.instr);
        let trap_id = i.input_int32(self.instr.input_count().wrapping_sub(1));
        self.generate_with_trap_id(trap_id);
    }

    #[inline]
    pub unsafe fn generate_with_trap_id(&self, trap_id: TrapId) { self.generate_call_to_trap(trap_id); }

    #[inline]
    pub unsafe fn generate_call_to_trap(&self, trap_id: TrapId) {
        self.gen_.assemble_source_position(self.instr);
        clear_upper_halves_if_needed(self.gen_);
        // A direct call to a wasm runtime stub defined in this module.
        // Just encode the stub index. This will be patched when the code
        // is added to the native module and copied into wasm code space.
        self.masm().near_call(trap_id as isize, RelocInfoMode::WASM_STUB_CALL);
        self.gen_.record_safepoint_without_tagged_slots();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmOutOfLineTrapVtable {
    pub destroy: unsafe fn(*mut WasmOutOfLineTrap),
    pub delete: unsafe fn(*mut WasmOutOfLineTrap),
    pub generate: unsafe fn(*mut WasmOutOfLineTrap),
}

pub static WASM_OUT_OF_LINE_TRAP_VTABLE: rt::Const<(rt::VTable<WasmOutOfLineTrapVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmOutOfLineTrapVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<WasmOutOfLineTrap>());
            },
            generate: |p0| unsafe { (*p0).generate() },
        },
    },));

pub unsafe fn record_trap_info_if_needed(
    zone: Ptr<Zone>,
    codegen: Ptr<CodeGenerator>,
    opcode: u32,
    instr: Ptr<Instruction>,
    pc: i32,
) {
    let access_mode = instr.memory_access_mode();
    if matches!(access_mode, MemoryAccessMode::MemoryAccessTrapping) {
        codegen.record_trapping_instruction(pc as u32);
    }
}

pub trait EmitStore<T, const ORDER: u32>: Sized {
    unsafe fn emit_store(masm: Ptr<MacroAssembler>, operand: Operand, value: T, rep: MachineRepresentation) -> i32;
}

pub unsafe fn emit_tsan_aware_store<const ORDER: u32, ValueT: Copy>(
    zone: Ptr<Zone>,
    codegen: Ptr<CodeGenerator>,
    masm: Ptr<MacroAssembler>,
    operand: Operand,
    value: ValueT,
    i: Ptr<X64OperandConverter>,
    stub_call_mode: StubCallMode,
    rep: MachineRepresentation,
    instr: Ptr<Instruction>,
) where
    Ptr<MacroAssembler>: EmitStore<ValueT, ORDER>,
{
    // DCHECK(order == std::memory_order_relaxed || order == std::memory_order_seq_cst || order ==
    //     std::memory_order_release);
    let store_instr_off = <Ptr<MacroAssembler> as EmitStore<ValueT, ORDER>>::emit_store(masm, operand, value, rep);
    if instr.has_memory_access_mode() {
        record_trap_info_if_needed(zone, codegen, instr.opcode(), instr, store_instr_off);
    }
}

pub unsafe fn emit_tsan_aware_store_register(
    zone: Ptr<Zone>,
    codegen: Ptr<CodeGenerator>,
    masm: Ptr<MacroAssembler>,
    operand: Operand,
    value: Register,
    i: Ptr<X64OperandConverter>,
    stub_call_mode: StubCallMode,
    rep: MachineRepresentation,
    instr: Ptr<Instruction>,
    order: optional_2<u8>,
) {
    if !order.has_value() {
        emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
            zone,
            codegen,
            masm,
            operand,
            value,
            i,
            stub_call_mode,
            rep,
            instr,
        );
        return;
    }
    match *order.value_mut() {
        atomic_memory_order::ACQ_REL => {
            emit_tsan_aware_store::<{ memory_order_::RELEASE }, _>(
                zone,
                codegen,
                masm,
                operand,
                value,
                i,
                stub_call_mode,
                rep,
                instr,
            );
        }
        atomic_memory_order::SEQ_CST => {
            emit_tsan_aware_store::<{ memory_order_::SEQ_CST }, _>(
                zone,
                codegen,
                masm,
                operand,
                value,
                i,
                stub_call_mode,
                rep,
                instr,
            );
        }
        _ => {
            unreachable!();
        }
    }
}

pub unsafe fn emit_tsan_relaxed_load_ool_if_needed(
    zone: Ptr<Zone>,
    codegen: Ptr<CodeGenerator>,
    masm: Ptr<MacroAssembler>,
    operand: Operand,
    shared_base: optional_3<SharedBaseTsanArgument>,
    i: Ptr<X64OperandConverter>,
    mode: StubCallMode,
    size: i32,
) {
}

macro_rules! assemble_simd_imm_instr {
    ($this:expr, $dst_operand:expr, $index:expr, $imm:expr, $instr:expr, $i:expr) => {
        if $instr.input_at_mut($index).can_be_simd128_register() {
            $this.masm().pshufd($dst_operand, $i.input_simd128_register($index), $imm);
        } else {
            $this.masm().pshufd_operand($dst_operand, $i.input_operand($index, 0), $imm);
        }
    };
}
pub(crate) use assemble_simd_imm_instr;

macro_rules! assemble_atomic_store {
    ($value:ident, $operand:ident, $order:ident, $this:expr, $rep:expr, $i:expr, $instr:expr) => {
        let $value = $i.input_register(0);
        let $operand = $i.memory_operand_usize(1);
        let $order = <crate::src::base::bit_field::BitField<
            crate::src::codegen::atomic_memory_order::AtomicMemoryOrder,
            27,
            1,
        >>::decode::<
            {
                <crate::src::base::bit_field::BitField<
                    crate::src::codegen::atomic_memory_order::AtomicMemoryOrder,
                    27,
                    1,
                >>::MASK_ATOMIC_MEMORY_ORDER
            },
            { crate::src::base::bit_field::BIT_FIELD_SHIFT_27 },
        >($instr.opcode());
        crate::src::compiler::backend::x64::code_generator_x64::emit_tsan_aware_store_register(
            $this.zone(),
            $this.p(),
            $this.masm(),
            $operand,
            $value,
            $i.p(),
            $this.determine_stub_call_mode(),
            $rep,
            $instr,
            crate::lib::optional::optional_2::from_value_2($order),
        );
    };
}
pub(crate) use assemble_atomic_store;

impl CodeGenerator {
    pub unsafe fn assemble_deconstruct_frame(&self) {
        self.unwinding_info_writer.mark_frame_deconstructed(self.masm().pc_offset());
        Assembler::movq::<Register, Register>(&*self.masm(), RSP, RBP);
        self.masm().popq(RBP);
    }

    /// Generates code to manipulate the stack in preparation for a tail call.
    pub unsafe fn assemble_prepare_tail_call(&self) {
        if self.frame_access_state().has_frame() {
            Assembler::movq::<Register, Operand>(&*self.masm(), RBP, {
                rt::local!(v = Operand::construct(RBP, 0));
                *v
            });
        }
        self.frame_access_state().set_frame_access_to_sp();
    }
}

pub unsafe fn adjust_stack_pointer_for_tail_call(
    instr: Ptr<Instruction>,
    assembler: Ptr<MacroAssembler>,
    linkage: Ptr<Linkage>,
    info: Ptr<OptimizedCompilationInfo>,
    state: Ptr<FrameAccessState>,
    new_slot_above_sp: i32,
    allow_shrinkage: bool,
) {
    let stack_slot_delta: i32 = if instr.has_call_descriptor_flag(CallDescriptorFlag::IsTailCallForTierUp) {
        // For this special tail-call mode, the callee has the same arguments and
        // linkage as the caller, and arguments adapter frames must be preserved.
        // Thus we simply have reset the stack pointer register to its original
        // value before frame construction.
        // See also: assemble_construct_frame.
        rt::dcheck!(!info.is_osr());
        // DCHECK(linkage->get_incoming_descriptor()->CalleeSavedRegisters().is_empty());
        // DCHECK(linkage->get_incoming_descriptor()->callee_saved_fp_registers().is_empty());
        rt::dcheck!(state.frame().get_return_slot_count() == 0);
        state.frame().get_total_frame_slot_count().wrapping_sub(RETURN_ADDRESS_STACK_SLOT_COUNT).wrapping_mul(-1)
    // DCHECK_LE(stack_slot_delta, 0);
    } else {
        let current_sp_offset =
            state.get_sp_to_fp_slot_count().wrapping_add(CommonFrameConstants::FIXED_SLOT_COUNT_ABOVE_FP);
        new_slot_above_sp.wrapping_sub(current_sp_offset)
    };
    if stack_slot_delta > 0 {
        assembler.allocate_stack_space_i32(stack_slot_delta.wrapping_mul(SYSTEM_POINTER_SIZE));
        state.increase_sp_delta(stack_slot_delta);
    } else if allow_shrinkage && stack_slot_delta < 0 {
        assembler.addq::<Register, Immediate>(
            RSP,
            Immediate::new(stack_slot_delta.wrapping_neg().wrapping_mul(SYSTEM_POINTER_SIZE)),
        );
        state.increase_sp_delta(stack_slot_delta);
    }
}

impl CodeGenerator {
    /// Called before a tail call |instr|'s gap moves are assembled and allows
    /// gap-specific pre-processing, e.g. adjustment of the sp for tail calls that
    /// need it before gap moves or conversion of certain gap moves into pushes.
    pub unsafe fn assemble_tail_call_before_gap(&self, instr: Ptr<Instruction>, first_unused_slot_offset: i32) {
        let flags = Flags::<u32, u32, u32>::with_mask(Self::IMMEDIATE_PUSH | Self::SCALAR_PUSH);
        let mut pushes = ZoneVector::<Ptr<MoveOperands>>::new(self.zone());
        Self::get_push_compatible_moves(instr, flags, pushes.p());
        if !pushes.empty()
            && LocationOperand::cast_instruction_operand((*pushes.back_mut()).destination_mut()).index().wrapping_add(1)
                == first_unused_slot_offset
        {
            rt::dcheck!(!instr.has_call_descriptor_flag(CallDescriptorFlag::IsTailCallForTierUp));
            let g = X64OperandConverter::new(self.p(), instr);
            for move_ in rt::values(pushes.begin_mut(), pushes.end_mut()) {
                let destination_location = LocationOperand::cast_instruction_operand(move_.destination_mut());
                let source = *move_.source_mut();
                adjust_stack_pointer_for_tail_call(
                    instr,
                    self.masm(),
                    self.linkage(),
                    self.info(),
                    self.frame_access_state(),
                    destination_location.index(),
                    true,
                );
                if source.is_stack_slot() {
                    let source_location = LocationOperand::cast_instruction_operand(source.p());
                    self.masm().push_operand(g.slot_to_operand(source_location.index(), 0));
                } else if source.is_register() {
                    let source_location = LocationOperand::cast_instruction_operand(source.p());
                    self.masm().push_register(source_location.get_register());
                } else if source.is_immediate() {
                    self.masm().push_immediate(Immediate::new(
                        ImmediateOperand::cast_instruction_operand(source.p()).inline_int32_value(),
                    ));
                } else {
                    // Pushes of non-scalar data types is not supported.
                    unimplemented!();
                }
                self.frame_access_state().increase_sp_delta(1);
                move_.eliminate();
            }
        }
        adjust_stack_pointer_for_tail_call(
            instr,
            self.masm(),
            self.linkage(),
            self.info(),
            self.frame_access_state(),
            first_unused_slot_offset,
            false,
        );
    }

    /// Called after a tail call |instr|'s gap moves are assembled and allows
    /// gap-specific post-processing, e.g. adjustment of the sp for tail calls that
    /// need it after gap moves.
    pub unsafe fn assemble_tail_call_after_gap(&self, instr: Ptr<Instruction>, first_unused_slot_offset: i32) {
        adjust_stack_pointer_for_tail_call(
            instr,
            self.masm(),
            self.linkage(),
            self.info(),
            self.frame_access_state(),
            first_unused_slot_offset,
            true,
        );
    }

    /// Generates code to check whether the {JAVA_SCRIPT_CALL_CODE_START_REGISTER}
    /// contains the expected pointer to the start of the instruction stream.
    /// Check that {JAVA_SCRIPT_CALL_CODE_START_REGISTER} is correct.
    pub unsafe fn assemble_code_start_register_check(&self) {
        self.masm().compute_code_start_address(RBX);
        Assembler::cmpq::<Register, Register>(&*self.masm(), RBX, JAVA_SCRIPT_CALL_CODE_START_REGISTER);
    }

    /// Generates code to check whether the {JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER}
    /// references a valid entry compatible with this code.
    /// Check that {JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER} is correct.
    pub unsafe fn assemble_dispatch_handle_register_check(&self) {
        rt::dcheck!(self.linkage().get_incoming_descriptor().is_js_function_call());
        if !true {
            return;
        }
        // We currently don't check this for JS builtins as those are sometimes
        // called directly (e.g. from other builtins) and not through the dispatch
        // table. This is fine as builtin functions don't use the dispatch handle,
        // but we could enable this check in the future if we make sure to pass the
        // INVALID_DISPATCH_HANDLE whenever we do a direct call to a JS builtin.
        if Builtins::IsBuiltinId(self.info().builtin()) {
            return;
        }
        // For now, we only ensure that the register references a valid dispatch
        // entry with the correct parameter count. In the future, we may also be able
        // to check that the entry points back to this code.
        self.masm().load_parameter_count_from_js_dispatch_table(RBX, JAVA_SCRIPT_CALL_DISPATCH_HANDLE_REGISTER);
        self.masm().cmpl::<Register, Immediate>(RBX, Immediate::new(self.parameter_count as i32));
    }

    pub unsafe fn assert_not_deoptimized(&self) { self.masm().assert_not_deoptimized(RBX); }
}

pub unsafe fn should_clear_output_register_before_instruction(g: Ptr<CodeGenerator>, instr: Ptr<Instruction>) -> bool {
    let i = X64OperandConverter::new(g, instr);
    let mode = FlagsModeField::decode(instr.opcode());
    if matches!(mode, FlagsMode::Flags_set) {
        let condition = FlagsConditionField::decode(instr.opcode());
        if !matches!(condition, FlagsCondition::UnorderedEqual | FlagsCondition::UnorderedNotEqual) {
            let reg = i.output_register(instr.output_count().wrapping_sub(1));
            // Do not clear output register when it is also input register.
            for index in 0..instr.input_count() {
                if has_register_input(instr, index) && reg.eq(i.input_register(index).base) {
                    return false;
                }
            }
            return true;
        }
    }
    false
}

impl CodeGenerator {
    /// Assemble NOP instruction for lazy deoptimization. This place will be
    /// patched later as a jump instruction to deoptimization trampoline.
    pub unsafe fn assemble_place_holder_for_lazy_deopt(&self, instr: Ptr<Instruction>) {
        if self.info().shadow_stack_compliant_lazy_deopt()
            && instr.has_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState)
        {
            self.masm().nop_with_n(Assembler::INTRA_SEGMENT_JMP_INSTR_SIZE);
        }
    }
}

pub unsafe fn make_shared_base_tsan_argument(
    instr: Ptr<Instruction>,
    i: Ptr<X64OperandConverter>,
) -> optional_3<SharedBaseTsanArgument> {
    if !*instr.shared_base().to_ref() {
        return optional_3::new();
    }
    // For those two modes, the cage base is used as a base for the load, and the
    // first register argument (the object) is used as the index. For that reason,
    // the object is kept compressed, so we must uncompress it before passing it
    // to the builtin.
    let must_decompress_pointer = matches!(instr.addressing_mode(), AddressingMode::Mode_MCR)
        || matches!(instr.addressing_mode(), AddressingMode::Mode_MCRI);
    optional_3::from_value(SharedBaseTsanArgument {
        reg: i.input_register(0),
        must_decompress_reg: must_decompress_pointer,
    })
}

impl CodeGenerator {
    // ===========================================================================
    // ============= Architecture-specific code generation methods. ==============
    // ===========================================================================

    /// Assembles an instruction after register allocation, producing machine code.
    /// NOLadability/fn_size)
    pub unsafe fn assemble_arch_instruction(&self, instr: Ptr<Instruction>) -> CodeGenResult {
        let mut i = X64OperandConverter::new(self.p(), instr);
        let opcode = instr.opcode();
        let arch_opcode = ArchOpcodeField::decode(opcode);
        if !use_apx_setzucc() {
            if should_clear_output_register_before_instruction(self.p(), instr) {
                // Transform setcc + movzxbl into xorl + setcc to avoid register stall and
                // encode one byte shorter.
                let reg = i.output_register(instr.output_count().wrapping_sub(1));
                self.masm().xorl_register::<Register>(reg, reg);
            }
        }
        match arch_opcode {
            ArchOpcode::X64TraceInstruction => {
                self.masm().emit_trace_instruction(i.input_immediate(0));
            }
            ArchOpcode::ArchCallCodeObject => {
                clear_upper_halves_if_needed(self.p());
                // We need to manually manage the sandboxing mode here and cannot let
                // CallBuiltin do that since we assume that the last instruction emitted
                // by it is the `call` instruction (so that record_call_position works
                // correctly).
                // TODO(428152530): once we perform the mode switching via a dedicated
                // trampoline, we no longer need this workaround.
                let mut previous_sandboxing_mode = self.masm().sandboxing_mode();
                let tag = i.input_code_entrypoint_tag(instr.code_enrypoint_tag_input_index());
                if has_immediate_input(instr, 0) {
                    let code = i.input_code(0);
                    // TODO(ishell, http://crbug.com/435630464): move this check to
                    // MacroAssembler::Call().
                    sbxcheck_eq!(code.entrypoint_tag(), tag, c"code->entrypoint_tag() == tag");
                    previous_sandboxing_mode =
                        self.masm().switch_sandboxing_mode_before_call_if_needed(code.sandboxing_mode());
                    self.masm().call_code(code, RelocInfoMode::CODE_TARGET);
                } else {
                    let reg = i.input_register(0);
                    // DCHECK_IMPLIES(instr->has_call_descriptor_flag(CallDescriptor::FixedTargetRegister), reg ==
                    //     JAVA_SCRIPT_CALL_CODE_START_REGISTER);
                    self.masm().load_code_instruction_start(reg, reg, tag);
                    Assembler::call_register(&*self.masm(), reg);
                }
                self.record_call_position(instr);
                self.assemble_place_holder_for_lazy_deopt(instr);
                self.frame_access_state().clear_sp_delta();
                self.masm().switch_sandboxing_mode_after_call_if_needed(previous_sandboxing_mode);
            }
            ArchOpcode::ArchCallBuiltinPointer => {
                clear_upper_halves_if_needed(self.p());
                rt::dcheck!(!has_immediate_input(instr, 0));
                let builtin_index = i.input_register(0);
                self.masm().call_builtin_by_index(builtin_index);
                self.record_call_position(instr);
                self.assemble_place_holder_for_lazy_deopt(instr);
                self.frame_access_state().clear_sp_delta();
            }
            ArchOpcode::ArchCallWasmFunction | ArchOpcode::ArchCallWasmFunctionIndirect => {
                clear_upper_halves_if_needed(self.p());
                if matches!(arch_opcode, ArchOpcode::ArchCallWasmFunction) {
                    // This should always use immediate inputs since we don't have a
                    // constant pool on this arch.
                    rt::dcheck!(has_immediate_input(instr, 0));
                    let constant = i.to_constant(instr.input_at_mut(0));
                    let wasm_code = constant.to_int64() as usize;
                    if matches!(self.determine_stub_call_mode(), StubCallMode::CallWasmRuntimeStub) {
                        self.masm().near_call(wasm_code as isize, constant.rmode());
                    } else {
                        self.masm().call_usize(wasm_code, constant.rmode());
                    }
                } else {
                    rt::dcheck!(!has_immediate_input(instr, 0));
                    self.masm().call_wasm_code_pointer(
                        i.input_register(0),
                        i.input_int64(instr.wasm_signature_hash_input_index()) as usize,
                        CallJumpMode::Call,
                    );
                }
                self.record_call_position(instr);
                self.assemble_place_holder_for_lazy_deopt(instr);
                self.frame_access_state().clear_sp_delta();
            }
            ArchOpcode::ArchTailCallWasm | ArchOpcode::ArchTailCallWasmIndirect => {
                clear_upper_halves_if_needed(self.p());
                if matches!(arch_opcode, ArchOpcode::ArchTailCallWasm) {
                    rt::dcheck!(has_immediate_input(instr, 0));
                    let constant = i.to_constant(instr.input_at_mut(0));
                    let wasm_code = constant.to_int64() as usize;
                    if matches!(self.determine_stub_call_mode(), StubCallMode::CallWasmRuntimeStub) {
                        self.masm().near_jmp(wasm_code as isize, constant.rmode());
                    } else {
                        self.masm().move_usize(SCRATCH_REGISTER, wasm_code, constant.rmode());
                        self.masm().jmp_register(SCRATCH_REGISTER, false);
                    }
                } else {
                    rt::dcheck!(!has_immediate_input(instr, 0));
                    self.masm().call_wasm_code_pointer(
                        i.input_register(0),
                        i.input_int64(instr.wasm_signature_hash_input_index()) as usize,
                        CallJumpMode::TailCall,
                    );
                }
                self.unwinding_info_writer.mark_block_will_exit();
                self.frame_access_state().clear_sp_delta();
                self.frame_access_state().set_frame_access_to_default();
            }
            ArchOpcode::ArchTailCallCodeObject => {
                clear_upper_halves_if_needed(self.p());
                let tag = i.input_code_entrypoint_tag(instr.code_enrypoint_tag_input_index());
                if has_immediate_input(instr, 0) {
                    let code = i.input_code(0);
                    // TODO(ishell, http://crbug.com/435630464): move this check to
                    // MacroAssembler::Jump().
                    sbxcheck_eq!(code.entrypoint_tag(), tag, c"code->entrypoint_tag() == tag");
                    self.masm().jump_code(code, RelocInfoMode::CODE_TARGET);
                } else {
                    let reg = i.input_register(0);
                    // DCHECK_IMPLIES(instr->has_call_descriptor_flag(CallDescriptor::FixedTargetRegister), reg ==
                    //     JAVA_SCRIPT_CALL_CODE_START_REGISTER);
                    self.masm().load_code_instruction_start(reg, reg, tag);
                    self.masm().jmp_register(reg, false);
                }
                self.unwinding_info_writer.mark_block_will_exit();
                self.frame_access_state().clear_sp_delta();
                self.frame_access_state().set_frame_access_to_default();
            }
            ArchOpcode::ArchTailCallAddress => {
                check!(!has_immediate_input(instr, 0), c"!HasImmediateInput(instr, 0)");
                let reg = i.input_register(0);
                // DCHECK_IMPLIES(instr->has_call_descriptor_flag(CallDescriptor::FixedTargetRegister), reg ==
                //     JAVA_SCRIPT_CALL_CODE_START_REGISTER);
                self.masm().jmp_register(reg, false);
                self.unwinding_info_writer.mark_block_will_exit();
                self.frame_access_state().clear_sp_delta();
                self.frame_access_state().set_frame_access_to_default();
            }
            ArchOpcode::ArchCallJSFunction => {
                let expected_parameter_count = i.input_uint32(instr.js_call_expected_parameter_count_input_index());
                if has_immediate_input(instr, 0) {
                    let constant = i.to_constant(instr.input_at_mut(0)).to_heap_object();
                    self.masm().move_heap_object(
                        JAVA_SCRIPT_CALL_TARGET_REGISTER,
                        constant,
                        RelocInfoMode::FULL_EMBEDDED_OBJECT,
                    );
                    let mut function = Handle_2::<JSFunction>::new();
                    if try_cast_heap_object_handle::<_, CastTraitsJSFunction>(constant, function.p()) {
                        if function.shared().has_builtin_id() {
                            let builtin = function.shared().builtin_id();
                            // Defer signature mismatch abort to run-time as optimized
                            // unreachable calls can have mismatched signatures.
                            if Builtins::IsCompatibleJSBuiltin(builtin, expected_parameter_count as u16) {
                                self.masm().call_builtin(builtin);
                            } else {
                                self.masm().abort(AbortReason::JSSignatureMismatch);
                            }
                        } else {
                            let dispatch_handle = function.dispatch_handle();
                            let expected = self.isolate().js_dispatch_table().get_parameter_count(dispatch_handle);
                            // Defer signature mismatch abort to run-time as optimized
                            // unreachable calls can have mismatched signatures.
                            if expected_parameter_count == expected as u32 {
                                self.masm().record_js_dispatch_handle(dispatch_handle, expected);
                                self.masm().call_js_dispatch_entry(dispatch_handle, expected);
                            } else {
                                self.masm().abort(AbortReason::JSSignatureMismatch);
                            }
                        }
                    } else {
                        self.masm().call_js_function(JAVA_SCRIPT_CALL_TARGET_REGISTER, expected_parameter_count as u16);
                    }
                } else {
                    let func = i.input_register(0);
                    if FlagValues::DEBUG_CODE.to_value() {
                        // Check the function's context matches the context argument.
                        Assembler::cmp_tagged::<Register, Operand>(
                            &*self.masm(),
                            RSI,
                            field_operand(func, offset_of!(JSFunction, context) as i32),
                        );
                    }
                    self.masm().call_js_function(func, expected_parameter_count as u16);
                }
                self.frame_access_state().clear_sp_delta();
                self.record_call_position(instr);
                self.assemble_place_holder_for_lazy_deopt(instr);
            }
            ArchOpcode::ArchPrepareCallCFunction => {
                // Frame alignment requires using FP-relative frame addressing.
                self.frame_access_state().set_frame_access_to_fp();
                let num_parameters = <BitField<i32, 23, 9>>::decode::<
                    { <BitField<i32, 23, 9>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_23 },
                >(instr.opcode());
                self.masm().prepare_call_c_function(num_parameters);
            }
            ArchOpcode::ArchSaveCallerRegisters => {
                self.m().fp_mode = SaveFPRegsMode::from_raw(<BitField<i32, 23, 9>>::decode::<
                    { <BitField<i32, 23, 9>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_23 },
                >(instr.opcode()));
                rt::dcheck!(matches!(self.fp_mode, SaveFPRegsMode::Ignore | SaveFPRegsMode::Save));
                // RETURN_REGISTER0 should have been saved before entering the stub.
                let bytes = self.masm().push_caller_saved(self.fp_mode, RETURN_REGISTER0);
                rt::dcheck!(is_aligned_i32_i32(bytes, SYSTEM_POINTER_SIZE));
                rt::dcheck!(0 == self.frame_access_state().sp_delta());
                self.frame_access_state().increase_sp_delta(bytes / SYSTEM_POINTER_SIZE);
                rt::dcheck!(!self.caller_registers_saved);
                self.m().caller_registers_saved = true;
            }
            ArchOpcode::ArchRestoreCallerRegisters => {
                // DCHECK(fp_mode == static_cast<SaveFPRegsMode>(MiscField::decode(instr->opcode())));
                rt::dcheck!(matches!(self.fp_mode, SaveFPRegsMode::Ignore | SaveFPRegsMode::Save));
                // Don't overwrite the returned value.
                let bytes = self.masm().pop_caller_saved(self.fp_mode, RETURN_REGISTER0);
                self.frame_access_state().increase_sp_delta(-(bytes / SYSTEM_POINTER_SIZE));
                rt::dcheck!(0 == self.frame_access_state().sp_delta());
                rt::dcheck!(self.caller_registers_saved);
                self.m().caller_registers_saved = false;
            }
            ArchOpcode::ArchPrepareTailCall => {
                self.assemble_prepare_tail_call();
            }
            ArchOpcode::ArchCallCFunction => {
                clear_upper_halves_if_needed(self.p());
                let param_counts = i.input_uint32(instr.input_count().wrapping_sub(1));
                let num_gp_parameters = <BitField<i32, 0, 5>>::decode::<
                    { <BitField<i32, 0, 5>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_0 },
                >(param_counts);
                let num_fp_parameters = <BitField<i32, 5, 5>>::decode::<
                    { <BitField<i32, 5, 5>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_5 },
                >(param_counts);
                let mut return_location = Label::new();
                let mut set_isolate_data_slots = SetIsolateDataSlots::Yes;
                if self.linkage().get_incoming_descriptor().is_wasm_capi_function() {
                    // Put the return address in a stack slot.
                    self.masm().leaq(SCRATCH_REGISTER, Operand::new(return_location.p(), 0));
                    Assembler::movq::<Operand, Register>(
                        &*self.masm(),
                        {
                            rt::local!(v = Operand::construct(RBP, WasmExitFrameConstants::CALLING_PC_OFFSET));
                            *v
                        },
                        SCRATCH_REGISTER,
                    );
                    set_isolate_data_slots = SetIsolateDataSlots::No;
                }
                let pc_offset: i32 = if has_immediate_input(instr, 0) {
                    let ref_ = i.input_external_reference(0);
                    self.masm().call_c_function(
                        ref_,
                        num_gp_parameters.wrapping_add(num_fp_parameters),
                        set_isolate_data_slots,
                        return_location.p(),
                    )
                } else {
                    // When the input is a register, we assume here that the target is
                    // always code that should be run in sandboxed execution mode (for
                    // example because we're calling runtime-generated code). This is
                    // currently for example used for calling compiled regexp code. If this
                    // assumption ever turns out to be wrong, we could for example
                    // introduce dedicated opcodes for calling a register and switching the
                    // sandboxing mode.
                    let func = i.input_register(0);
                    self.masm().call_c_function_register(
                        func,
                        num_gp_parameters.wrapping_add(num_fp_parameters),
                        set_isolate_data_slots,
                        return_location.p(),
                        CodeSandboxingMode::Sandboxed,
                    )
                };
                self.record_safepoint(instr.reference_map(), pc_offset);
                if instr.has_call_descriptor_flag(CallDescriptorFlag::HasExceptionHandler) {
                    self.handlers.push_back(Ptr::to(&mut CodeGeneratorHandlerInfo { handler: Ptr::null(), pc_offset }));
                }
                if instr.has_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState) {
                    self.record_deopt_info(instr, pc_offset);
                }
                self.frame_access_state().set_frame_access_to_default();
                // Ideally, we should decrement SP delta to match the change of stack
                // pointer in call_c_function. However, for certain architectures (e.g.
                // ARM), there may be more strict alignment requirement, causing old SP
                // to be saved on the stack. In those cases, we can not calculate the SP
                // delta statically.
                self.frame_access_state().clear_sp_delta();
                if self.caller_registers_saved {
                    // Need to re-sync SP delta introduced in ArchSaveCallerRegisters.
                    // Here, we assume the sequence to be:
                    //   ArchSaveCallerRegisters;
                    //   ArchCallCFunction;
                    //   ArchRestoreCallerRegisters;
                    let bytes = self.masm().required_stack_size_for_caller_saved(self.fp_mode, RETURN_REGISTER0);
                    self.frame_access_state().increase_sp_delta(bytes / SYSTEM_POINTER_SIZE);
                }
                // TODO(turbofan): Do we need an lfence here?
            }
            ArchOpcode::ArchJmp => {
                self.assemble_arch_jump(i.input_rpo(0));
            }
            ArchOpcode::ArchBinarySearchSwitch => {
                self.assemble_arch_binary_search_switch(instr);
            }
            ArchOpcode::ArchTableSwitch => {
                self.assemble_arch_table_switch(instr);
            }
            ArchOpcode::ArchComment => {
                self.masm().record_comment(
                    string_view::from_value(Ptr::new(i.input_int64(0) as usize as *mut i8)),
                    SourceLocation::new(),
                );
            }
            ArchOpcode::ArchAbortCSADcheck => {
                // DCHECK(i.input_register(0) == rdx);
                {
                    // We don't actually want to generate a pile of code for this, so just
                    // claim there is a stack frame, without generating one.
                    let _scope = rt::scoped(FrameScope::new(self.masm(), StackFrame::NO_FRAME_TYPE));
                    // 16-byte stack alignment: this instruction is not marked as a call,
                    // so it can appear in frameless code where rsp is misaligned by 8.
                    // Re-align it so that the call does not trip the alignment check in
                    // debug code. The call never returns, so the padding is never
                    // dropped.
                    if call_alignment_padding_slots(self.frame_access_state(), 0) != 0 {
                        self.masm().allocate_stack_space_i32(SYSTEM_POINTER_SIZE);
                    }
                    self.masm().call_builtin(builtin::AbortCSADcheck);
                }
                self.masm().int3();
                self.unwinding_info_writer.mark_block_will_exit();
            }
            ArchOpcode::ArchDebugBreak => {
                self.masm().debug_break();
            }
            ArchOpcode::ArchNop => {
                // don't emit code for nops.
                if instr.input_count() != 0 && has_immediate_input(instr, 0) {
                    // See InstructionSelector::visit_retain.
                    self.retain_constant(i.to_constant(instr.input_at_mut(0)).to_heap_object());
                }
            }
            ArchOpcode::ArchPause => {
                self.masm().pause();
            }
            ArchOpcode::ArchDeoptimize => {
                let exit = self.build_translation(instr, -1, 0, 0, OutputFrameStateCombine::ignore());
                self.masm().jmp(exit.label(), LabelDistance::Far);
            }
            ArchOpcode::ArchTrap => {
                self.masm().jmp(self.zone().make_wasm_out_of_line_trap(self.p(), instr).entry(), LabelDistance::Far);
            }
            ArchOpcode::ArchRet => {
                self.assemble_return(instr.input_at_mut(0));
            }
            ArchOpcode::ArchFramePointer => {
                Assembler::movq::<Register, Register>(&*self.masm(), i.output_register(0), RBP);
            }
            ArchOpcode::ArchParentFramePointer => {
                if self.frame_access_state().has_frame() {
                    Assembler::movq::<Register, Operand>(&*self.masm(), i.output_register(0), {
                        rt::local!(v = Operand::construct(RBP, 0));
                        *v
                    });
                } else {
                    Assembler::movq::<Register, Register>(&*self.masm(), i.output_register(0), RBP);
                }
            }
            ArchOpcode::ArchRootPointer => {
                Assembler::movq::<Register, Register>(&*self.masm(), i.output_register(0), ROOT_REGISTER);
            }
            ArchOpcode::ArchStackPointer => {
                Assembler::movq::<Register, Register>(&*self.masm(), i.output_register(0), RSP);
            }
            ArchOpcode::ArchSetStackPointer => {
                if instr.input_at_mut(0).is_register() {
                    Assembler::movq::<Register, Register>(&*self.masm(), RSP, i.input_register(0));
                } else {
                    Assembler::movq::<Register, Operand>(&*self.masm(), RSP, i.input_operand(0, 0));
                }
            }
            ArchOpcode::ArchStackPointerGreaterThan => {
                // Potentially apply an offset to the current stack pointer before the
                // comparison to consider the size difference of an optimized frame versus
                // the contained unoptimized frames.

                let mut lhs_register = RSP;
                let mut offset: u32 = 0;
                if self.should_apply_offset_to_stack_check(instr, offset.p()) {
                    lhs_register = SCRATCH_REGISTER;
                    self.masm().leaq(lhs_register, {
                        rt::local!(v = Operand::construct(RSP, (offset as i32).wrapping_mul(-1)));
                        *v
                    });
                }
                let value_index: usize = 0;
                if has_addressing_mode(instr) {
                    Assembler::cmpq::<Register, Operand>(
                        &*self.masm(),
                        lhs_register,
                        i.memory_operand_usize(value_index),
                    );
                } else {
                    Assembler::cmpq::<Register, Register>(&*self.masm(), lhs_register, i.input_register(value_index));
                }
            }
            ArchOpcode::ArchStackCheckOffset => {
                self.masm().move_smi(i.output_register(0), Smi::from_int(self.get_stack_check_offset() as i32));
            }
            ArchOpcode::ArchTruncateDoubleToI => {
                let result = i.output_register(0);
                let input = i.input_double_register(0);
                let ool = self.zone().make_out_of_line_truncate_double_to_i(
                    self.p(),
                    result,
                    input,
                    self.determine_stub_call_mode(),
                    self.unwinding_info_writer.p(),
                );
                // We use Cvttsd2siq instead of Cvttsd2si due to performance reasons. The
                // use of Cvttsd2siq requires the movl below to avoid sign extension.
                self.masm().cvttsd2siq(result, input);
                Assembler::cmpq::<Register, Immediate>(&*self.masm(), result, Immediate::new(1));
                self.masm().j(Condition::Overflow, ool.entry(), LabelDistance::Far);
                self.masm().bind(ool.exit());
                self.masm().movl::<Register, Register>(result, result);
            }
            // Fall through.
            ArchOpcode::ArchStoreWithWriteBarrier | ArchOpcode::ArchAtomicStoreWithWriteBarrier => {
                // {emit_tsan_aware_store} calls record_trap_info_if_needed. No need to do it
                // here.
                let mode = RecordWriteModeField::decode(instr.opcode());
                // Indirect pointer writes must use a different opcode.
                rt::dcheck!(!matches!(mode, RecordWriteMode::ValueIsTrustedPointer));
                let object = i.input_register(0);
                let mut index: usize = 0;
                let operand = i.memory_operand(index.p());
                let value = i.input_register(index);
                let scratch0 = i.temp_register(0);
                let scratch1 = i.temp_register(1);
                if FlagValues::DEBUG_CODE.to_value() {
                    // Checking that |value| is not a cleared weakref: our write barrier
                    // does not support that for now.
                    self.masm().cmp(value, CLEARED_WEAK_HEAP_OBJECT_LOWER32 as i32);
                    self.masm().check(Condition::NotEqual, AbortReason::OperandIsCleared);
                }
                let ool = self.zone().make_out_of_line_record_write(
                    self.p(),
                    object,
                    operand,
                    value,
                    scratch0,
                    scratch1,
                    mode,
                    self.determine_stub_call_mode(),
                    TRUSTED_POINTER_NULL_TAG,
                );
                if matches!(arch_opcode, ArchOpcode::ArchStoreWithWriteBarrier) {
                    emit_tsan_aware_store_register(
                        self.zone(),
                        self.p(),
                        self.masm(),
                        operand,
                        value,
                        i.p(),
                        self.determine_stub_call_mode(),
                        MachineRepresentation::Tagged,
                        instr,
                        optional_2::from_nullopt_t(NULLOPT),
                    );
                } else {
                    rt::dcheck!(matches!(arch_opcode, ArchOpcode::ArchAtomicStoreWithWriteBarrier));
                    let order = <BitField<AtomicMemoryOrder, 27, 1>>::decode::<
                        { <BitField<AtomicMemoryOrder, 27, 1>>::MASK_ATOMIC_MEMORY_ORDER },
                        { BIT_FIELD_SHIFT_27 },
                    >(instr.opcode());
                    emit_tsan_aware_store_register(
                        self.zone(),
                        self.p(),
                        self.masm(),
                        operand,
                        value,
                        i.p(),
                        self.determine_stub_call_mode(),
                        MachineRepresentation::Tagged,
                        instr,
                        optional_2::from_value_2(order),
                    );
                }
                if mode as i32 > RecordWriteMode::ValueIsPointer as i32 {
                    self.masm().jump_if_smi(value, ool.exit(), LabelDistance::Far);
                }
                self.masm().check_page_flag(
                    object,
                    scratch0,
                    MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
                    Condition::NOT_ZERO,
                    ool.entry(),
                    LabelDistance::Far,
                );
                self.masm().bind(ool.exit());
            }
            // Fall through.
            ArchOpcode::ArchStoreSkippedWriteBarrier | ArchOpcode::ArchAtomicStoreSkippedWriteBarrier => {
                // {emit_tsan_aware_store} calls record_trap_info_if_needed. No need to do it
                // here.
                let object = i.input_register(0);
                let mut index: usize = 0;
                let operand = i.memory_operand(index.p());
                let value = i.input_register(index);
                // DCHECK(v8_flags.verify_write_barriers);
                if <BitField<bool, 29, 1>>::decode::<{ <BitField<bool, 29, 1>>::MASK_BOOL }>(instr.opcode()) {
                    let is_smi = self.masm().check_smi(value);
                    self.masm().check(is_smi, AbortReason::TaggedSignedNotSmi);
                } else {
                    let ool = self.zone().make_out_of_line_verify_skipped_write_barrier(
                        self.p(),
                        object,
                        value,
                        i.temp_register(0),
                    );
                    self.masm().maybe_jump_if_read_only_or_small_smi(value, ool.exit());
                    self.masm().jump_if_not_smi(value, ool.entry(), LabelDistance::Far);
                    self.masm().bind(ool.exit());
                }
                if matches!(arch_opcode, ArchOpcode::ArchStoreSkippedWriteBarrier) {
                    emit_tsan_aware_store_register(
                        self.zone(),
                        self.p(),
                        self.masm(),
                        operand,
                        value,
                        i.p(),
                        self.determine_stub_call_mode(),
                        MachineRepresentation::Tagged,
                        instr,
                        optional_2::from_nullopt_t(NULLOPT),
                    );
                } else {
                    rt::dcheck!(matches!(arch_opcode, ArchOpcode::ArchAtomicStoreSkippedWriteBarrier));
                    let order = <BitField<AtomicMemoryOrder, 27, 1>>::decode::<
                        { <BitField<AtomicMemoryOrder, 27, 1>>::MASK_ATOMIC_MEMORY_ORDER },
                        { BIT_FIELD_SHIFT_27 },
                    >(instr.opcode());
                    emit_tsan_aware_store_register(
                        self.zone(),
                        self.p(),
                        self.masm(),
                        operand,
                        value,
                        i.p(),
                        self.determine_stub_call_mode(),
                        MachineRepresentation::Tagged,
                        instr,
                        optional_2::from_value_2(order),
                    );
                }
            }
            ArchOpcode::ArchStoreTrustedWithWriteBarrier => {
                let mode = RecordWriteModeField::decode(instr.opcode());
                rt::dcheck!(matches!(mode, RecordWriteMode::ValueIsTrustedPointer));
                let object = i.input_register(0);
                let mut index: usize = 0;
                let operand = i.memory_operand(index.p());
                let v = index;
                index = v.wrapping_add(1);
                let value = i.input_register(v);
                let tag = i.input_int64(index) as TrustedPointerTag;
                rt::dcheck!(is_valid_trusted_pointer_tag(tag));
                let scratch0 = i.temp_register(0);
                let scratch1 = i.temp_register(1);
                let ool = self.zone().make_out_of_line_record_write(
                    self.p(),
                    object,
                    operand,
                    value,
                    scratch0,
                    scratch1,
                    mode,
                    self.determine_stub_call_mode(),
                    tag,
                );
                emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                    self.zone(),
                    self.p(),
                    self.masm(),
                    operand,
                    value,
                    i.p(),
                    self.determine_stub_call_mode(),
                    MachineRepresentation::TrustedPointer,
                    instr,
                );
                self.masm().jump_if_marking(ool.entry(), LabelDistance::Far);
                self.masm().bind(ool.exit());
            }
            ArchOpcode::ArchStoreTrustedSkippedWriteBarrier => {
                let object = i.input_register(0);
                let mut index: usize = 0;
                let operand = i.memory_operand(index.p());
                let v = index;
                index = v.wrapping_add(1);
                let value = i.input_register(v);
                // DCHECK(v8_flags.verify_write_barriers);
                let ool = self.zone().make_out_of_line_verify_skipped_trusted_write_barrier(self.p(), object, value);
                self.masm().jmp(ool.entry(), LabelDistance::Far);
                self.masm().bind(ool.exit());
                emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                    self.zone(),
                    self.p(),
                    self.masm(),
                    operand,
                    value,
                    i.p(),
                    self.determine_stub_call_mode(),
                    MachineRepresentation::TrustedPointer,
                    instr,
                );
            }
            ArchOpcode::X64MFence => {
                self.masm().mfence();
            }
            ArchOpcode::X64LFence => {
                self.masm().lfence();
            }
            ArchOpcode::ArchStackSlot => {
                let mut offset = self.frame_access_state().get_frame_offset(i.input_int32(0));
                let base: Register = if offset.from_stack_pointer() { RSP } else { RBP };
                self.masm().leaq(i.output_register(0), {
                    rt::local!(v = Operand::construct(base, offset.offset()));
                    *v
                });
            }
            ArchOpcode::Ieee754Float64Acos => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_acos_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Acosh => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_acosh_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Asin => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_asin_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Asinh => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_asinh_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Atan => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_atan_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Atanh => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_atanh_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Atan2 => {
                self.masm().prepare_call_c_function(2);
                self.masm().call_c_function(
                    ExternalReference::ieee754_atan2_function(),
                    2,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Cbrt => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_cbrt_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Cos => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_cos_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Cosh => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_cosh_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Exp => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_exp_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Expm1 => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_expm1_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Log => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_log_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Log1p => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_log1p_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Log2 => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_log2_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Log10 => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_log10_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Pow => {
                self.masm().prepare_call_c_function(2);
                self.masm().call_c_function(
                    ExternalReference::ieee754_pow_function(),
                    2,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Sin => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_sin_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Sinh => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_sinh_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Tan => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_tan_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::Ieee754Float64Tanh => {
                self.masm().prepare_call_c_function(1);
                self.masm().call_c_function(
                    ExternalReference::ieee754_tanh_function(),
                    1,
                    SetIsolateDataSlots::Yes,
                    Ptr::null(),
                );
            }
            ArchOpcode::X64Add32 => {
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().addl_register(i.input_register(0), right);
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().addl::<Register, Immediate>(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().addl::<Operand, Immediate>(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().addl::<Register, Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().addl_register(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Add => {
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().addq::<Register, Operand>(i.input_register(0), right);
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().addq::<Register, Immediate>(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().addq::<Operand, Immediate>(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().addq::<Register, Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().addq::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Sub32 => {
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().subl_register(i.input_register(0), right);
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().subl::<Register, Immediate>(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().subl::<Operand, Immediate>(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().subl::<Register, Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().subl_register(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Sub => {
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().subq_ps::<Register, Operand>(i.input_register(0), right);
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().subq_ps::<Register, Immediate>(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().subq(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().subq_ps::<Register, Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().subq_ps::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Add128 => {
                let low_out = i.output_register(0);
                let high_out = i.output_register(1);
                // DCHECK_EQ(low_out, i.input_register(0));
                let mut index: usize = 1;
                if has_addressing_mode(instr) {
                    let b_low = i.memory_operand(index.p());
                    self.masm().addq::<Register, Operand>(low_out, b_low);
                } else if has_immediate_input(instr, index) {
                    self.masm().addq::<Register, Immediate>(
                        low_out,
                        i.input_immediate({
                            let v = index;
                            index = v.wrapping_add(1);
                            v
                        }),
                    );
                } else if has_register_input(instr, index) {
                    self.masm().addq::<Register, Register>(low_out, {
                        let v = index;
                        index = v.wrapping_add(1);
                        i.input_register(v)
                    });
                } else {
                    self.masm().addq::<Register, Operand>(
                        low_out,
                        i.input_operand(
                            {
                                let v = index;
                                index = v.wrapping_add(1);
                                v
                            },
                            0,
                        ),
                    );
                }
                rt::dcheck!(has_register_input(instr, index));
                let v = index;
                index = v.wrapping_add(1);
                let a_high = i.input_register(v);
                let _cmp = cmp_ne_impl_register(a_high, low_out);
                rt::check!(_cmp, v8_fatal, c"a_high != low_out");
                let b_high_mode = AddressingMode::from_raw(<BitField<i32, 23, 9>>::decode::<
                    { <BitField<i32, 23, 9>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_23 },
                >(instr.opcode()) as u8);
                if !matches!(b_high_mode, AddressingMode::Mode_None) {
                    let b_high = i.memory_operand_addressing_mode(b_high_mode, index.p());
                    self.masm().adcq::<Operand>(high_out, b_high);
                } else {
                    rt::check!(
                        !has_register_input(instr, index) || i.input_register(index).ne(low_out.base),
                        v8_fatal,
                        c"!HasRegisterInput(instr, index) || i.InputRegister(index) != low_out"
                    );
                    if has_register_input(instr, index) && i.input_register(index).eq(high_out.base) {
                        self.masm().adcq_register(high_out, a_high);
                        index = index.wrapping_add(1);
                    } else {
                        self.masm().move_register(high_out, a_high);
                        if has_immediate_input(instr, index) {
                            self.masm().adcq::<Immediate>(
                                high_out,
                                i.input_immediate({
                                    let v_2 = index;
                                    index = v_2.wrapping_add(1);
                                    v_2
                                }),
                            );
                        } else if has_register_input(instr, index) {
                            self.masm().adcq_register(high_out, {
                                let v_2 = index;
                                index = v_2.wrapping_add(1);
                                i.input_register(v_2)
                            });
                        } else {
                            self.masm().adcq::<Operand>(
                                high_out,
                                i.input_operand(
                                    {
                                        let v_2 = index;
                                        index = v_2.wrapping_add(1);
                                        v_2
                                    },
                                    0,
                                ),
                            );
                        }
                    }
                }
                rt::dcheck!(index == instr.input_count());
            }
            ArchOpcode::X64Sub128 => {
                let low_out = i.output_register(0);
                let high_out = i.output_register(1);
                // DCHECK_EQ(low_out, i.input_register(0));
                let mut index: usize = 1;
                if has_addressing_mode(instr) {
                    let b_low = i.memory_operand(index.p());
                    self.masm().subq_ps::<Register, Operand>(low_out, b_low);
                } else if has_immediate_input(instr, index) {
                    self.masm().subq_ps::<Register, Immediate>(
                        low_out,
                        i.input_immediate({
                            let v = index;
                            index = v.wrapping_add(1);
                            v
                        }),
                    );
                } else if has_register_input(instr, index) {
                    self.masm().subq_ps::<Register, Register>(low_out, {
                        let v = index;
                        index = v.wrapping_add(1);
                        i.input_register(v)
                    });
                } else {
                    self.masm().subq_ps::<Register, Operand>(
                        low_out,
                        i.input_operand(
                            {
                                let v = index;
                                index = v.wrapping_add(1);
                                v
                            },
                            0,
                        ),
                    );
                }
                rt::dcheck!(has_register_input(instr, index));
                let v = index;
                index = v.wrapping_add(1);
                let a_high = i.input_register(v);
                let _cmp = cmp_ne_impl_register(a_high, low_out);
                rt::check!(_cmp, v8_fatal, c"a_high != low_out");
                let b_high_mode = AddressingMode::from_raw(<BitField<i32, 23, 9>>::decode::<
                    { <BitField<i32, 23, 9>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_23 },
                >(instr.opcode()) as u8);
                if !matches!(b_high_mode, AddressingMode::Mode_None) {
                    let b_high = i.memory_operand_addressing_mode(b_high_mode, index.p());
                    self.masm().sbbq::<Operand>(high_out, b_high);
                } else {
                    rt::check!(
                        !has_register_input(instr, index) || i.input_register(index).ne(low_out.base),
                        v8_fatal,
                        c"!HasRegisterInput(instr, index) || i.InputRegister(index) != low_out"
                    );
                    if has_register_input(instr, index) && i.input_register(index).eq(high_out.base) {
                        self.masm().sbbq_register(high_out, a_high);
                        index = index.wrapping_add(1);
                    } else {
                        self.masm().move_register(high_out, a_high);
                        if has_immediate_input(instr, index) {
                            self.masm().sbbq::<Immediate>(
                                high_out,
                                i.input_immediate({
                                    let v_2 = index;
                                    index = v_2.wrapping_add(1);
                                    v_2
                                }),
                            );
                        } else if has_register_input(instr, index) {
                            self.masm().sbbq_register(high_out, {
                                let v_2 = index;
                                index = v_2.wrapping_add(1);
                                i.input_register(v_2)
                            });
                        } else {
                            self.masm().sbbq::<Operand>(
                                high_out,
                                i.input_operand(
                                    {
                                        let v_2 = index;
                                        index = v_2.wrapping_add(1);
                                        v_2
                                    },
                                    0,
                                ),
                            );
                        }
                    }
                }
                rt::dcheck!(index == instr.input_count());
            }
            ArchOpcode::X64Add64_3 => {
                // DCHECK_EQ(i.input_register(0), i.output_register(0));
                let last_input_index = instr.input_count().wrapping_sub(1);
                rt::dcheck!(has_register_input(instr, last_input_index));
                let carry_in = i.input_register(last_input_index);
                let out_low = i.output_register(0);
                let mut out_high = NO_REG;
                let use_out_high = instr.output_count() > 1;
                if use_out_high {
                    out_high = i.output_register(1);
                    // DCHECK_NE(out_high, out_low);
                    // GCC style: just addc, no setcc.
                    self.masm().xorq_register::<Register>(out_high, out_high);
                }
                let mut index: usize = 1;
                if has_addressing_mode(instr) {
                    let b = i.memory_operand(index.p());
                    self.masm().addq::<Register, Operand>(out_low, b);
                } else if has_immediate_input(instr, index) {
                    self.masm().addq::<Register, Immediate>(
                        out_low,
                        i.input_immediate({
                            let v = index;
                            index = v.wrapping_add(1);
                            v
                        }),
                    );
                } else if has_register_input(instr, index) {
                    self.masm().addq::<Register, Register>(out_low, {
                        let v = index;
                        index = v.wrapping_add(1);
                        i.input_register(v)
                    });
                } else {
                    self.masm().addq::<Register, Operand>(
                        out_low,
                        i.input_operand(
                            {
                                let v = index;
                                index = v.wrapping_add(1);
                                v
                            },
                            0,
                        ),
                    );
                }
                rt::dcheck!(index == last_input_index);
                if use_out_high {
                    self.masm().adcq::<Immediate>(out_high, Immediate::new(0));
                }
                self.masm().addq::<Register, Register>(out_low, carry_in);
                if use_out_high {
                    self.masm().adcq::<Immediate>(out_high, Immediate::new(0));
                }
            }
            ArchOpcode::X64And32 => {
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().andl::<Register, Operand>(i.input_register(0), right);
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().andl_register::<Immediate>(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().andl::<Operand, Immediate>(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().andl_register::<Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().andl::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64And => {
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().andq::<Register, Operand>(i.input_register(0), right);
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().andq_register::<Immediate>(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().andq::<Operand, Immediate>(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().andq_register::<Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().andq::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Cmp8 => {
                if should_align_for_jcc_erratum(instr, FirstMacroFusionInstKind::Cmp) {
                    if has_addressing_mode(instr) {
                        let mut index: usize = 0;
                        let left = i.memory_operand(index.p());
                        if has_immediate_input(instr, index) {
                            self.masm().aligned_cmpb_operand_operand_immediate(left, i.input_immediate(index));
                        } else {
                            self.masm().aligned_cmpb_operand_operand(left, i.input_register(index));
                        }
                    } else if has_immediate_input(instr, 1) {
                        let right = i.input_immediate(1);
                        if has_register_input(instr, 0) {
                            if right.value() == 0 && RelocInfo::is_no_info(right.rmode()) {
                                self.masm().aligned_testb_register(i.input_register(0), i.input_register(0));
                            } else {
                                self.masm().aligned_cmpb(i.input_register(0), right);
                            }
                        } else {
                            self.masm().aligned_cmpb_operand_operand_immediate(i.input_operand(0, 0), right);
                        }
                    } else if has_register_input(instr, 1) {
                        self.masm().aligned_cmpb_register(i.input_register(0), i.input_register(1));
                    } else {
                        self.masm().aligned_cmpb_operand(i.input_register(0), i.input_operand(1, 0));
                    }
                } else if has_addressing_mode(instr) {
                    let mut index: usize = 0;
                    let left = i.memory_operand(index.p());
                    if has_immediate_input(instr, index) {
                        Assembler::cmpb_operand_operand_immediate(&*self.masm(), left, i.input_immediate(index));
                    } else {
                        Assembler::cmpb_operand_operand(&*self.masm(), left, i.input_register(index));
                    }
                } else if has_immediate_input(instr, 1) {
                    let right = i.input_immediate(1);
                    if has_register_input(instr, 0) {
                        if right.value() == 0 && RelocInfo::is_no_info(right.rmode()) {
                            self.masm().testb_register(i.input_register(0), i.input_register(0));
                        } else {
                            Assembler::cmpb(&*self.masm(), i.input_register(0), right);
                        }
                    } else {
                        Assembler::cmpb_operand_operand_immediate(&*self.masm(), i.input_operand(0, 0), right);
                    }
                } else if has_register_input(instr, 1) {
                    Assembler::cmpb_register(&*self.masm(), i.input_register(0), i.input_register(1));
                } else {
                    Assembler::cmpb_operand(&*self.masm(), i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Cmp16 => {
                if should_align_for_jcc_erratum(instr, FirstMacroFusionInstKind::Cmp) {
                    if has_addressing_mode(instr) {
                        let mut index: usize = 0;
                        let left = i.memory_operand(index.p());
                        if has_immediate_input(instr, index) {
                            self.masm().aligned_cmpw(left, i.input_immediate(index));
                        } else {
                            self.masm().aligned_cmpw_register_operand_operand(left, i.input_register(index));
                        }
                    } else if has_immediate_input(instr, 1) {
                        let right = i.input_immediate(1);
                        if has_register_input(instr, 0) {
                            if right.value() == 0 && RelocInfo::is_no_info(right.rmode()) {
                                self.masm().aligned_testw_register(i.input_register(0), i.input_register(0));
                            } else {
                                self.masm().aligned_cmpw_register(i.input_register(0), right);
                            }
                        } else {
                            self.masm().aligned_cmpw(i.input_operand(0, 0), right);
                        }
                    } else if has_register_input(instr, 1) {
                        self.masm().aligned_cmpw_2_registers(i.input_register(0), i.input_register(1));
                    } else {
                        self.masm().aligned_cmpw_register_operand(i.input_register(0), i.input_operand(1, 0));
                    }
                } else if has_addressing_mode(instr) {
                    let mut index: usize = 0;
                    let left = i.memory_operand(index.p());
                    if has_immediate_input(instr, index) {
                        self.masm().cmpw(left, i.input_immediate(index));
                    } else {
                        self.masm().cmpw_register_operand_operand(left, i.input_register(index));
                    }
                } else if has_immediate_input(instr, 1) {
                    let right = i.input_immediate(1);
                    if has_register_input(instr, 0) {
                        if right.value() == 0 && RelocInfo::is_no_info(right.rmode()) {
                            self.masm().testw_register(i.input_register(0), i.input_register(0));
                        } else {
                            self.masm().cmpw_register(i.input_register(0), right);
                        }
                    } else {
                        self.masm().cmpw(i.input_operand(0, 0), right);
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().cmpw_2_registers(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().cmpw_register_operand(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Cmp32 => {
                if should_align_for_jcc_erratum(instr, FirstMacroFusionInstKind::Cmp) {
                    if has_addressing_mode(instr) {
                        let mut index: usize = 0;
                        let left = i.memory_operand(index.p());
                        if has_immediate_input(instr, index) {
                            self.masm().aligned_cmpl::<Operand, Immediate>(left, i.input_immediate(index));
                        } else {
                            self.masm().aligned_cmpl::<Operand, Register>(left, i.input_register(index));
                        }
                    } else if has_immediate_input(instr, 1) {
                        let right = i.input_immediate(1);
                        if has_register_input(instr, 0) {
                            if right.value() == 0 && RelocInfo::is_no_info(right.rmode()) {
                                self.masm()
                                    .aligned_testl::<Register, Register>(i.input_register(0), i.input_register(0));
                            } else {
                                self.masm().aligned_cmpl::<Register, Immediate>(i.input_register(0), right);
                            }
                        } else {
                            self.masm().aligned_cmpl::<Operand, Immediate>(i.input_operand(0, 0), right);
                        }
                    } else if has_register_input(instr, 1) {
                        self.masm().aligned_cmpl::<Register, Register>(i.input_register(0), i.input_register(1));
                    } else {
                        self.masm().aligned_cmpl::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                    }
                } else if has_addressing_mode(instr) {
                    let mut index: usize = 0;
                    let left = i.memory_operand(index.p());
                    if has_immediate_input(instr, index) {
                        self.masm().cmpl::<Operand, Immediate>(left, i.input_immediate(index));
                    } else {
                        self.masm().cmpl_operand(left, i.input_register(index));
                    }
                } else if has_immediate_input(instr, 1) {
                    let right = i.input_immediate(1);
                    if has_register_input(instr, 0) {
                        if right.value() == 0 && RelocInfo::is_no_info(right.rmode()) {
                            self.masm().testl::<Register, Register>(i.input_register(0), i.input_register(0));
                        } else {
                            self.masm().cmpl::<Register, Immediate>(i.input_register(0), right);
                        }
                    } else {
                        self.masm().cmpl::<Operand, Immediate>(i.input_operand(0, 0), right);
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().cmpl::<Register, Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().cmpl::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Cmp32Any => {
                // Sets the flags to "equal" if the value is one of the constants, without
                // a branch: {temp} is the value itself if it is one of the first
                // constants, and the last constant otherwise.
                let value = i.input_register(0);
                let temp = i.temp_register(0);
                let first: i32 = 2;
                let last = first.wrapping_add(i.input_int32(1)).wrapping_sub(1);
                if has_immediate_input(instr, last as usize) {
                    self.masm().movl::<Register, Immediate>(temp, i.input_immediate(last as usize));
                } else {
                    self.masm().movl::<Register, Register>(temp, i.input_register(last as usize));
                }
                for index in first..last {
                    if has_immediate_input(instr, index as usize) {
                        self.masm().cmpl::<Register, Immediate>(value, i.input_immediate(index as usize));
                    } else {
                        self.masm().cmpl::<Register, Register>(value, i.input_register(index as usize));
                    }
                    self.masm().cmovl(Condition::Equal, temp, value);
                }
                self.masm().cmpl::<Register, Register>(value, temp);
            }
            ArchOpcode::X64Cmp => {
                if should_align_for_jcc_erratum(instr, FirstMacroFusionInstKind::Cmp) {
                    if has_addressing_mode(instr) {
                        let mut index: usize = 0;
                        let left = i.memory_operand(index.p());
                        if has_immediate_input(instr, index) {
                            self.masm().aligned_cmpq::<Operand, Immediate>(left, i.input_immediate(index));
                        } else {
                            self.masm().aligned_cmpq::<Operand, Register>(left, i.input_register(index));
                        }
                    } else if has_immediate_input(instr, 1) {
                        let right = i.input_immediate(1);
                        if has_register_input(instr, 0) {
                            if right.value() == 0 && RelocInfo::is_no_info(right.rmode()) {
                                self.masm()
                                    .aligned_testq::<Register, Register>(i.input_register(0), i.input_register(0));
                            } else {
                                self.masm().aligned_cmpq::<Register, Immediate>(i.input_register(0), right);
                            }
                        } else {
                            self.masm().aligned_cmpq::<Operand, Immediate>(i.input_operand(0, 0), right);
                        }
                    } else if has_register_input(instr, 1) {
                        self.masm().aligned_cmpq::<Register, Register>(i.input_register(0), i.input_register(1));
                    } else {
                        self.masm().aligned_cmpq::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                    }
                } else if has_addressing_mode(instr) {
                    let mut index: usize = 0;
                    let left = i.memory_operand(index.p());
                    if has_immediate_input(instr, index) {
                        Assembler::cmpq::<Operand, Immediate>(&*self.masm(), left, i.input_immediate(index));
                    } else {
                        Assembler::cmpq::<Operand, Register>(&*self.masm(), left, i.input_register(index));
                    }
                } else if has_immediate_input(instr, 1) {
                    let right = i.input_immediate(1);
                    if has_register_input(instr, 0) {
                        if right.value() == 0 && RelocInfo::is_no_info(right.rmode()) {
                            self.masm().testq_register::<Register>(i.input_register(0), i.input_register(0));
                        } else {
                            Assembler::cmpq::<Register, Immediate>(&*self.masm(), i.input_register(0), right);
                        }
                    } else {
                        Assembler::cmpq::<Operand, Immediate>(&*self.masm(), i.input_operand(0, 0), right);
                    }
                } else if has_register_input(instr, 1) {
                    Assembler::cmpq::<Register, Register>(&*self.masm(), i.input_register(0), i.input_register(1));
                } else {
                    Assembler::cmpq::<Register, Operand>(&*self.masm(), i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Test8 => {
                if should_align_for_jcc_erratum(instr, FirstMacroFusionInstKind::Test) {
                    if has_addressing_mode(instr) {
                        let mut index: usize = 0;
                        let left = i.memory_operand(index.p());
                        if has_immediate_input(instr, index) {
                            self.masm().aligned_testb_operand(left, i.input_immediate(index));
                        } else {
                            self.masm().aligned_testb_operand_register(left, i.input_register(index));
                        }
                    } else if has_immediate_input(instr, 1) {
                        if has_register_input(instr, 0) {
                            self.masm().aligned_testb_immediate(i.input_register(0), i.input_immediate(1));
                        } else {
                            self.masm().aligned_testb_operand(i.input_operand(0, 0), i.input_immediate(1));
                        }
                    } else if has_register_input(instr, 1) {
                        self.masm().aligned_testb_register(i.input_register(0), i.input_register(1));
                    } else {
                        self.masm().aligned_testb(i.input_register(0), i.input_operand(1, 0));
                    }
                } else if has_addressing_mode(instr) {
                    let mut index: usize = 0;
                    let left = i.memory_operand(index.p());
                    if has_immediate_input(instr, index) {
                        self.masm().testb_operand(left, i.input_immediate(index));
                    } else {
                        self.masm().testb_operand_register(left, i.input_register(index));
                    }
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().testb_immediate(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().testb_operand(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().testb_register(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().testb(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Test16 => {
                if should_align_for_jcc_erratum(instr, FirstMacroFusionInstKind::Test) {
                    if has_addressing_mode(instr) {
                        let mut index: usize = 0;
                        let left = i.memory_operand(index.p());
                        if has_immediate_input(instr, index) {
                            self.masm().aligned_testw_operand(left, i.input_immediate(index));
                        } else {
                            self.masm().aligned_testw_operand_register(left, i.input_register(index));
                        }
                    } else if has_immediate_input(instr, 1) {
                        if has_register_input(instr, 0) {
                            self.masm().aligned_testw_immediate(i.input_register(0), i.input_immediate(1));
                        } else {
                            self.masm().aligned_testw_operand(i.input_operand(0, 0), i.input_immediate(1));
                        }
                    } else if has_register_input(instr, 1) {
                        self.masm().aligned_testw_register(i.input_register(0), i.input_register(1));
                    } else {
                        self.masm().aligned_testw(i.input_register(0), i.input_operand(1, 0));
                    }
                } else if has_addressing_mode(instr) {
                    let mut index: usize = 0;
                    let left = i.memory_operand(index.p());
                    if has_immediate_input(instr, index) {
                        self.masm().testw_operand(left, i.input_immediate(index));
                    } else {
                        self.masm().testw_operand_register(left, i.input_register(index));
                    }
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().testw_immediate(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().testw_operand(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().testw_register(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().testw(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Test32 => {
                if should_align_for_jcc_erratum(instr, FirstMacroFusionInstKind::Test) {
                    if has_addressing_mode(instr) {
                        let mut index: usize = 0;
                        let left = i.memory_operand(index.p());
                        if has_immediate_input(instr, index) {
                            self.masm().aligned_testl::<Operand, Immediate>(left, i.input_immediate(index));
                        } else {
                            self.masm().aligned_testl::<Operand, Register>(left, i.input_register(index));
                        }
                    } else if has_immediate_input(instr, 1) {
                        if has_register_input(instr, 0) {
                            self.masm().aligned_testl::<Register, Immediate>(i.input_register(0), i.input_immediate(1));
                        } else {
                            self.masm()
                                .aligned_testl::<Operand, Immediate>(i.input_operand(0, 0), i.input_immediate(1));
                        }
                    } else if has_register_input(instr, 1) {
                        self.masm().aligned_testl::<Register, Register>(i.input_register(0), i.input_register(1));
                    } else {
                        self.masm().aligned_testl::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                    }
                } else if has_addressing_mode(instr) {
                    let mut index: usize = 0;
                    let left = i.memory_operand(index.p());
                    if has_immediate_input(instr, index) {
                        self.masm().testl::<Operand, Immediate>(left, i.input_immediate(index));
                    } else {
                        self.masm().testl_2::<Operand, Register>(left, i.input_register(index));
                    }
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().testl::<Register, Immediate>(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().testl::<Operand, Immediate>(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().testl::<Register, Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().testl_2::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Test => {
                if should_align_for_jcc_erratum(instr, FirstMacroFusionInstKind::Test) {
                    if has_addressing_mode(instr) {
                        let mut index: usize = 0;
                        let left = i.memory_operand(index.p());
                        if has_immediate_input(instr, index) {
                            self.masm().aligned_testq::<Operand, Immediate>(left, i.input_immediate(index));
                        } else {
                            self.masm().aligned_testq::<Operand, Register>(left, i.input_register(index));
                        }
                    } else if has_immediate_input(instr, 1) {
                        if has_register_input(instr, 0) {
                            self.masm().aligned_testq::<Register, Immediate>(i.input_register(0), i.input_immediate(1));
                        } else {
                            self.masm()
                                .aligned_testq::<Operand, Immediate>(i.input_operand(0, 0), i.input_immediate(1));
                        }
                    } else if has_register_input(instr, 1) {
                        self.masm().aligned_testq::<Register, Register>(i.input_register(0), i.input_register(1));
                    } else {
                        self.masm().aligned_testq::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                    }
                } else if has_addressing_mode(instr) {
                    let mut index: usize = 0;
                    let left = i.memory_operand(index.p());
                    if has_immediate_input(instr, index) {
                        self.masm().testq::<Operand, Immediate>(left, i.input_immediate(index));
                    } else {
                        self.masm().testq::<Operand, Register>(left, i.input_register(index));
                    }
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().testq_register::<Immediate>(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().testq::<Operand, Immediate>(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().testq_register::<Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().testq::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Imul32 => {
                if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().imull_register_with_2_ps_register(
                            i.output_register(0),
                            i.input_register(0),
                            i.input_immediate(1),
                        );
                    } else {
                        self.masm().imull_register_with_2_ps(
                            i.output_register(0),
                            i.input_operand(0, 0),
                            i.input_immediate(1),
                        );
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().imull_register_with_ps_register(i.output_register(0), i.input_register(1));
                } else {
                    self.masm().imull_register_with_ps(i.output_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Imul => {
                if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().imulq_register_with_2_ps_register(
                            i.output_register(0),
                            i.input_register(0),
                            i.input_immediate(1),
                        );
                    } else {
                        self.masm().imulq_register_with_2_ps(
                            i.output_register(0),
                            i.input_operand(0, 0),
                            i.input_immediate(1),
                        );
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().imulq_register_with_ps_register(i.output_register(0), i.input_register(1));
                } else {
                    self.masm().imulq_register_with_ps(i.output_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64ImulHigh32 => {
                if has_register_input(instr, 1) {
                    self.masm().imull_register(i.input_register(1));
                } else {
                    self.masm().imull(i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64UmulHigh32 => {
                if has_register_input(instr, 1) {
                    self.masm().mull(i.input_register(1));
                } else {
                    self.masm().mull_operand(i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64ImulWide => {
                if has_addressing_mode(instr) {
                    self.masm().imulq(i.memory_operand_usize(1));
                } else if has_register_input(instr, 1) {
                    self.masm().imulq_register(i.input_register(1));
                } else {
                    self.masm().imulq(i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64UmulWide => {
                if has_addressing_mode(instr) {
                    self.masm().mulq_operand(i.memory_operand_usize(1));
                } else if has_register_input(instr, 1) {
                    self.masm().mulq(i.input_register(1));
                } else {
                    self.masm().mulq_operand(i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Idiv32 => {
                self.masm().cdq();
                self.masm().idivl(i.input_register(1));
            }
            ArchOpcode::X64Idiv => {
                self.masm().cqo();
                self.masm().idivq(i.input_register(1));
            }
            ArchOpcode::X64Udiv32 => {
                self.masm().xorl_register::<Register>(RDX, RDX);
                self.masm().divl(i.input_register(1));
            }
            ArchOpcode::X64Udiv => {
                self.masm().xorq_register::<Register>(RDX, RDX);
                self.masm().divq(i.input_register(1));
            }
            ArchOpcode::X64Not => {
                if instr.output_mut().is_register() {
                    self.masm().notq_register(i.output_register(0));
                } else {
                    self.masm().notq(i.output_operand());
                }
            }
            ArchOpcode::X64Not32 => {
                if instr.output_mut().is_register() {
                    self.masm().notl_register(i.output_register(0));
                } else {
                    self.masm().notl(i.output_operand());
                }
            }
            ArchOpcode::X64Neg => {
                if instr.output_mut().is_register() {
                    self.masm().negq(i.output_register(0));
                } else {
                    self.masm().negq_operand(i.output_operand());
                }
            }
            ArchOpcode::X64Neg32 => {
                if instr.output_mut().is_register() {
                    self.masm().negl(i.output_register(0));
                } else {
                    self.masm().negl_operand(i.output_operand());
                }
            }
            ArchOpcode::X64Or32 => {
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().orl::<Register, Operand>(i.input_register(0), right);
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().orl_register::<Immediate>(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().orl::<Operand, Immediate>(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().orl_register::<Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().orl::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Or => {
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().orq_register::<Operand>(i.input_register(0), right);
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().orq_register::<Immediate>(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().orq(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().orq_register::<Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().orq_register::<Operand>(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Xor32 => {
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().xorl::<Register, Operand>(i.input_register(0), right);
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().xorl_register::<Immediate>(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().xorl::<Operand, Immediate>(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().xorl_register::<Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().xorl::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Xor => {
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().xorq::<Register, Operand>(i.input_register(0), right);
                } else if has_immediate_input(instr, 1) {
                    if has_register_input(instr, 0) {
                        self.masm().xorq_register::<Immediate>(i.input_register(0), i.input_immediate(1));
                    } else {
                        self.masm().xorq::<Operand, Immediate>(i.input_operand(0, 0), i.input_immediate(1));
                    }
                } else if has_register_input(instr, 1) {
                    self.masm().xorq_register::<Register>(i.input_register(0), i.input_register(1));
                } else {
                    self.masm().xorq::<Register, Operand>(i.input_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::X64Shl32 => {
                if has_immediate_input(instr, 1) {
                    if instr.output_mut().is_register() {
                        self.masm().shll_register(i.output_register(0), Immediate::new(i.input_int5(1) as i32));
                    } else {
                        self.masm().shll(i.output_operand(), Immediate::new(i.input_int5(1) as i32));
                    }
                } else if instr.output_mut().is_register() {
                    self.masm().shll_cl_register(i.output_register(0));
                } else {
                    self.masm().shll_cl(i.output_operand());
                }
            }
            ArchOpcode::X64Shl => {
                if has_immediate_input(instr, 1) {
                    if instr.output_mut().is_register() {
                        self.masm().shlq_register(i.output_register(0), Immediate::new(i.input_int6(1) as i32));
                    } else {
                        self.masm().shlq(i.output_operand(), Immediate::new(i.input_int6(1) as i32));
                    }
                } else if instr.output_mut().is_register() {
                    self.masm().shlq_cl_register(i.output_register(0));
                } else {
                    self.masm().shlq_cl(i.output_operand());
                }
            }
            ArchOpcode::X64Shr32 => {
                if has_immediate_input(instr, 1) {
                    if instr.output_mut().is_register() {
                        self.masm().shrl_register(i.output_register(0), Immediate::new(i.input_int5(1) as i32));
                    } else {
                        self.masm().shrl(i.output_operand(), Immediate::new(i.input_int5(1) as i32));
                    }
                } else if instr.output_mut().is_register() {
                    self.masm().shrl_cl_register(i.output_register(0));
                } else {
                    self.masm().shrl_cl(i.output_operand());
                }
            }
            ArchOpcode::X64Shr => {
                if has_immediate_input(instr, 1) {
                    if instr.output_mut().is_register() {
                        self.masm().shrq_register(i.output_register(0), Immediate::new(i.input_int6(1) as i32));
                    } else {
                        self.masm().shrq(i.output_operand(), Immediate::new(i.input_int6(1) as i32));
                    }
                } else if instr.output_mut().is_register() {
                    self.masm().shrq_cl_register(i.output_register(0));
                } else {
                    self.masm().shrq_cl(i.output_operand());
                }
            }
            ArchOpcode::X64Sar32 => {
                if has_immediate_input(instr, 1) {
                    if instr.output_mut().is_register() {
                        self.masm().sarl_register(i.output_register(0), Immediate::new(i.input_int5(1) as i32));
                    } else {
                        self.masm().sarl(i.output_operand(), Immediate::new(i.input_int5(1) as i32));
                    }
                } else if instr.output_mut().is_register() {
                    self.masm().sarl_cl_register(i.output_register(0));
                } else {
                    self.masm().sarl_cl(i.output_operand());
                }
            }
            ArchOpcode::X64Sar => {
                if has_immediate_input(instr, 1) {
                    if instr.output_mut().is_register() {
                        self.masm().sarq_register(i.output_register(0), Immediate::new(i.input_int6(1) as i32));
                    } else {
                        self.masm().sarq(i.output_operand(), Immediate::new(i.input_int6(1) as i32));
                    }
                } else if instr.output_mut().is_register() {
                    self.masm().sarq_cl_register(i.output_register(0));
                } else {
                    self.masm().sarq_cl(i.output_operand());
                }
            }
            ArchOpcode::X64Rol32 => {
                if has_immediate_input(instr, 1) {
                    if instr.output_mut().is_register() {
                        self.masm().roll_register(i.output_register(0), Immediate::new(i.input_int5(1) as i32));
                    } else {
                        self.masm().roll(i.output_operand(), Immediate::new(i.input_int5(1) as i32));
                    }
                } else if instr.output_mut().is_register() {
                    self.masm().roll_cl_register(i.output_register(0));
                } else {
                    self.masm().roll_cl(i.output_operand());
                }
            }
            ArchOpcode::X64Rol => {
                if has_immediate_input(instr, 1) {
                    if instr.output_mut().is_register() {
                        self.masm().rolq_register(i.output_register(0), Immediate::new(i.input_int6(1) as i32));
                    } else {
                        self.masm().rolq(i.output_operand(), Immediate::new(i.input_int6(1) as i32));
                    }
                } else if instr.output_mut().is_register() {
                    self.masm().rolq_cl_register(i.output_register(0));
                } else {
                    self.masm().rolq_cl(i.output_operand());
                }
            }
            ArchOpcode::X64Ror32 => {
                if has_immediate_input(instr, 1) {
                    if instr.output_mut().is_register() {
                        self.masm().rorl_register(i.output_register(0), Immediate::new(i.input_int5(1) as i32));
                    } else {
                        self.masm().rorl(i.output_operand(), Immediate::new(i.input_int5(1) as i32));
                    }
                } else if instr.output_mut().is_register() {
                    self.masm().rorl_cl_register(i.output_register(0));
                } else {
                    self.masm().rorl_cl(i.output_operand());
                }
            }
            ArchOpcode::X64Ror => {
                if has_immediate_input(instr, 1) {
                    if instr.output_mut().is_register() {
                        self.masm().rorq_register(i.output_register(0), Immediate::new(i.input_int6(1) as i32));
                    } else {
                        self.masm().rorq(i.output_operand(), Immediate::new(i.input_int6(1) as i32));
                    }
                } else if instr.output_mut().is_register() {
                    self.masm().rorq_cl_register(i.output_register(0));
                } else {
                    self.masm().rorq_cl(i.output_operand());
                }
            }
            ArchOpcode::X64Lzcnt => {
                if has_register_input(instr, 0) {
                    self.masm().lzcntq(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().lzcntq_operand(i.output_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::X64Lzcnt32 => {
                if has_register_input(instr, 0) {
                    self.masm().lzcntl(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().lzcntl_operand(i.output_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::X64Tzcnt => {
                if has_register_input(instr, 0) {
                    self.masm().tzcntq(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().tzcntq_operand(i.output_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::X64Tzcnt32 => {
                if has_register_input(instr, 0) {
                    self.masm().tzcntl(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().tzcntl_operand(i.output_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::X64Popcnt => {
                if has_register_input(instr, 0) {
                    self.masm().popcntq(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().popcntq_operand(i.output_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::X64Popcnt32 => {
                if has_register_input(instr, 0) {
                    self.masm().popcntl(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().popcntl_operand(i.output_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::X64Bswap => {
                self.masm().bswapq(i.output_register(0));
            }
            ArchOpcode::X64Bswap32 => {
                self.masm().bswapl(i.output_register(0));
            }
            ArchOpcode::SSEFloat32Cmp => {
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().ucomiss::<Operand>(i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    self.masm().ucomiss::<XMMRegister>(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().ucomiss::<Operand>(i.input_double_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::SSEFloat32Add => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    Assembler::addss_operand(&*self.masm(), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    Assembler::addss(&*self.masm(), i.input_double_register(0), i.input_double_register(1));
                } else {
                    Assembler::addss_operand(&*self.masm(), i.input_double_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::SSEFloat32Sub => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().subss_operand(i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    self.masm().subss(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().subss_operand(i.input_double_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::SSEFloat32Mul => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().mulss_operand(i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    self.masm().mulss(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().mulss_operand(i.input_double_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::SSEFloat32Div => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    Assembler::divss_operand(&*self.masm(), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    Assembler::divss(&*self.masm(), i.input_double_register(0), i.input_double_register(1));
                } else {
                    Assembler::divss_operand(&*self.masm(), i.input_double_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::SSEFloat32Sqrt => {
                if instr.input_at_mut(0).is_fp_register() {
                    Assembler::sqrtss(&*self.masm(), i.output_double_register(0), i.input_double_register(0));
                } else {
                    Assembler::sqrtss_operand(&*self.masm(), i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEFloat32ToFloat64 => {
                if instr.input_at_mut(0).is_fp_register() {
                    self.masm().cvtss2sd(i.output_double_register(0), i.input_double_register(0));
                } else {
                    self.masm().cvtss2sd_operand(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEFloat32Round => {
                let mode = RoundingMode::from_raw(<BitField<i32, 23, 9>>::decode::<
                    { <BitField<i32, 23, 9>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_23 },
                >(instr.opcode()) as u32);
                self.masm().roundss::<XMMRegister>(i.output_double_register(0), i.input_double_register(0), mode);
            }
            ArchOpcode::SSEFloat32ToInt32 => {
                if instr.input_at_mut(0).is_fp_register() {
                    self.masm().cvttss2si(i.output_register(0), i.input_double_register(0));
                } else {
                    self.masm().cvttss2si_operand(i.output_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEFloat32ToUint32 => {
                if instr.input_at_mut(0).is_fp_register() {
                    self.masm().cvttss2siq(i.output_register(0), i.input_double_register(0));
                } else {
                    self.masm().cvttss2siq_operand(i.output_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEFloat64Cmp => {
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().ucomisd::<Operand>(i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    self.masm().ucomisd::<XMMRegister>(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().ucomisd::<Operand>(i.input_double_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::SSEFloat64Add => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    Assembler::addsd_operand(&*self.masm(), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    Assembler::addsd(&*self.masm(), i.input_double_register(0), i.input_double_register(1));
                } else {
                    Assembler::addsd_operand(&*self.masm(), i.input_double_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::SSEFloat64Sub => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    Assembler::subsd_operand(&*self.masm(), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    Assembler::subsd(&*self.masm(), i.input_double_register(0), i.input_double_register(1));
                } else {
                    Assembler::subsd_operand(&*self.masm(), i.input_double_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::SSEFloat64Mul => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    Assembler::mulsd_operand(&*self.masm(), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    Assembler::mulsd(&*self.masm(), i.input_double_register(0), i.input_double_register(1));
                } else {
                    Assembler::mulsd_operand(&*self.masm(), i.input_double_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::SSEFloat64Div => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    Assembler::divsd_operand(&*self.masm(), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    Assembler::divsd(&*self.masm(), i.input_double_register(0), i.input_double_register(1));
                } else {
                    Assembler::divsd_operand(&*self.masm(), i.input_double_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::SSEFloat64Mod => {
                let result = i.output_double_register(0);
                let lhs = i.input_double_register(0);
                let rhs = i.input_double_register(1);
                let ool = self.zone().make_out_of_line_float64_mod(
                    self.p(),
                    result,
                    lhs,
                    rhs,
                    self.unwinding_info_writer.p(),
                );
                if CpuFeatures::is_supported(CpuFeature::FMA3) {
                    self.masm().float64_mod_or_jump(
                        result,
                        lhs,
                        rhs,
                        i.temp_register(0),
                        i.temp_double_register(1),
                        ool.entry(),
                    );
                } else {
                    self.masm().jmp(ool.entry(), LabelDistance::Far);
                }
                self.masm().bind(ool.exit());
            }
            ArchOpcode::SSEFloat32Max => {
                let mut compare_swap = Label::new();
                let mut done_compare = Label::new();
                if instr.input_at_mut(1).is_fp_register() {
                    self.masm().ucomiss::<XMMRegister>(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().ucomiss::<Operand>(i.input_double_register(0), i.input_operand(1, 0));
                }
                let ool = self.zone().make_out_of_line_load_float32_nan(self.p(), i.output_double_register(0));
                self.masm().j(Condition::ParityEven, ool.entry(), LabelDistance::Far);
                self.masm().j(Condition::Above, done_compare.p(), LabelDistance::Near);
                self.masm().j(Condition::Below, compare_swap.p(), LabelDistance::Near);
                self.masm().movmskps(SCRATCH_REGISTER, i.input_double_register(0));
                self.masm().testl::<Register, Immediate>(SCRATCH_REGISTER, Immediate::new(1));
                self.masm().j(Condition::ZERO, done_compare.p(), LabelDistance::Near);
                self.masm().bind(compare_swap.p());
                if instr.input_at_mut(1).is_fp_register() {
                    self.masm().movss_xmm_register(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().movss::<XMMRegister, Operand>(i.input_double_register(0), i.input_operand(1, 0));
                }
                self.masm().bind(done_compare.p());
                self.masm().bind(ool.exit());
            }
            ArchOpcode::SSEFloat32Min => {
                let mut compare_swap = Label::new();
                let mut done_compare = Label::new();
                if instr.input_at_mut(1).is_fp_register() {
                    self.masm().ucomiss::<XMMRegister>(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().ucomiss::<Operand>(i.input_double_register(0), i.input_operand(1, 0));
                }
                let ool = self.zone().make_out_of_line_load_float32_nan(self.p(), i.output_double_register(0));
                self.masm().j(Condition::ParityEven, ool.entry(), LabelDistance::Far);
                self.masm().j(Condition::Below, done_compare.p(), LabelDistance::Near);
                self.masm().j(Condition::Above, compare_swap.p(), LabelDistance::Near);
                if instr.input_at_mut(1).is_fp_register() {
                    self.masm().movmskps(SCRATCH_REGISTER, i.input_double_register(1));
                } else {
                    self.masm().movss::<XMMRegister, Operand>(SCRATCH_DOUBLE_REG, i.input_operand(1, 0));
                    self.masm().movmskps(SCRATCH_REGISTER, SCRATCH_DOUBLE_REG);
                }
                self.masm().testl::<Register, Immediate>(SCRATCH_REGISTER, Immediate::new(1));
                self.masm().j(Condition::ZERO, done_compare.p(), LabelDistance::Near);
                self.masm().bind(compare_swap.p());
                if instr.input_at_mut(1).is_fp_register() {
                    self.masm().movss_xmm_register(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().movss::<XMMRegister, Operand>(i.input_double_register(0), i.input_operand(1, 0));
                }
                self.masm().bind(done_compare.p());
                self.masm().bind(ool.exit());
            }
            ArchOpcode::SSEFloat64Max => {
                let mut compare_swap = Label::new();
                let mut done_compare = Label::new();
                if instr.input_at_mut(1).is_fp_register() {
                    self.masm().ucomisd::<XMMRegister>(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().ucomisd::<Operand>(i.input_double_register(0), i.input_operand(1, 0));
                }
                let ool = self.zone().make_out_of_line_load_float64_nan(self.p(), i.output_double_register(0));
                self.masm().j(Condition::ParityEven, ool.entry(), LabelDistance::Far);
                self.masm().j(Condition::Above, done_compare.p(), LabelDistance::Near);
                self.masm().j(Condition::Below, compare_swap.p(), LabelDistance::Near);
                self.masm().movmskpd(SCRATCH_REGISTER, i.input_double_register(0));
                self.masm().testl::<Register, Immediate>(SCRATCH_REGISTER, Immediate::new(1));
                self.masm().j(Condition::ZERO, done_compare.p(), LabelDistance::Near);
                self.masm().bind(compare_swap.p());
                if instr.input_at_mut(1).is_fp_register() {
                    self.masm().movsd_xmm_register(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().movsd::<XMMRegister, Operand>(i.input_double_register(0), i.input_operand(1, 0));
                }
                self.masm().bind(done_compare.p());
                self.masm().bind(ool.exit());
            }
            ArchOpcode::SSEFloat64Min => {
                let mut compare_swap = Label::new();
                let mut done_compare = Label::new();
                if instr.input_at_mut(1).is_fp_register() {
                    self.masm().ucomisd::<XMMRegister>(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().ucomisd::<Operand>(i.input_double_register(0), i.input_operand(1, 0));
                }
                let ool = self.zone().make_out_of_line_load_float64_nan(self.p(), i.output_double_register(0));
                self.masm().j(Condition::ParityEven, ool.entry(), LabelDistance::Far);
                self.masm().j(Condition::Below, done_compare.p(), LabelDistance::Near);
                self.masm().j(Condition::Above, compare_swap.p(), LabelDistance::Near);
                if instr.input_at_mut(1).is_fp_register() {
                    self.masm().movmskpd(SCRATCH_REGISTER, i.input_double_register(1));
                } else {
                    self.masm().movsd::<XMMRegister, Operand>(SCRATCH_DOUBLE_REG, i.input_operand(1, 0));
                    self.masm().movmskpd(SCRATCH_REGISTER, SCRATCH_DOUBLE_REG);
                }
                self.masm().testl::<Register, Immediate>(SCRATCH_REGISTER, Immediate::new(1));
                self.masm().j(Condition::ZERO, done_compare.p(), LabelDistance::Near);
                self.masm().bind(compare_swap.p());
                if instr.input_at_mut(1).is_fp_register() {
                    self.masm().movsd_xmm_register(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().movsd::<XMMRegister, Operand>(i.input_double_register(0), i.input_operand(1, 0));
                }
                self.masm().bind(done_compare.p());
                self.masm().bind(ool.exit());
            }
            ArchOpcode::SSEFloat64Sqrt => {
                if instr.input_at_mut(0).is_fp_register() {
                    self.masm().sqrtsd::<XMMRegister>(i.output_double_register(0), i.input_double_register(0));
                } else {
                    self.masm().sqrtsd::<Operand>(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEFloat64Round => {
                let mode = RoundingMode::from_raw(<BitField<i32, 23, 9>>::decode::<
                    { <BitField<i32, 23, 9>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_23 },
                >(instr.opcode()) as u32);
                self.masm().roundsd::<XMMRegister>(i.output_double_register(0), i.input_double_register(0), mode);
            }
            ArchOpcode::SSEFloat64ToFloat16RawBits => {
                let tmp_dst = i.temp_double_register(0);
                self.masm().cvtpd2ph(tmp_dst, i.input_double_register(0), i.temp_register(1));
                self.masm().pextrw::<Register>(i.output_register(0), tmp_dst, 0);
            }
            ArchOpcode::SSEFloat16RawBitsToFloat64 => {
                let tmp_dst = i.temp_double_register(0);
                self.masm().movq(tmp_dst, i.input_register(0));
                self.masm().cvtph2pd(i.output_double_register(0), tmp_dst);
            }
            ArchOpcode::SSEFloat64ToFloat32 => {
                if instr.input_at_mut(0).is_fp_register() {
                    self.masm().cvtsd2ss(i.output_double_register(0), i.input_double_register(0));
                } else {
                    self.masm().cvtsd2ss_operand(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEFloat64ToInt32 => 'switch: {
                let output_reg = i.output_register(0);
                if instr.output_count() == 1 {
                    if instr.input_at_mut(0).is_fp_register() {
                        self.masm().cvttsd2si(i.output_register(0), i.input_double_register(0));
                    } else {
                        self.masm().cvttsd2si_operand(i.output_register(0), i.input_operand(0, 0));
                    }
                    break 'switch;
                }
                rt::dcheck!(2 == instr.output_count());
                let success_reg = i.output_register(1);
                if CpuFeatures::is_supported(CpuFeature::SSE4_1) || CpuFeatures::is_supported(CpuFeature::AVX) {
                    let rounded = SCRATCH_DOUBLE_REG;
                    if instr.input_at_mut(0).is_fp_register() {
                        self.masm().roundsd::<XMMRegister>(
                            rounded,
                            i.input_double_register(0),
                            RoundingMode::RoundToZero,
                        );
                        self.masm().cvttsd2si(output_reg, i.input_double_register(0));
                    } else {
                        self.masm().roundsd::<Operand>(rounded, i.input_operand(0, 0), RoundingMode::RoundToZero);
                        // Convert {rounded} instead of the input operand, to avoid another
                        // load.
                        self.masm().cvttsd2si(output_reg, rounded);
                    }
                    let converted_back = i.temp_simd128_register(0);
                    self.masm().cvtlsi2sd(converted_back, output_reg);
                    // Compare the converted back value to the rounded value, set
                    // success_reg to 0 if they differ, or 1 on success.
                    self.masm().cmpeqsd(converted_back, rounded);
                    self.masm().movq_register(success_reg, converted_back);
                    self.masm().and(success_reg, Immediate::new(1));
                } else {
                    // Less efficient code for non-AVX and non-SSE4_1 CPUs.
                    if instr.input_at_mut(0).is_fp_register() {
                        self.masm().cvttsd2si(i.output_register(0), i.input_double_register(0));
                    } else {
                        self.masm().cvttsd2si_operand(i.output_register(0), i.input_operand(0, 0));
                    }
                    self.masm().move_(success_reg, 1);
                    let mut done = Label::new();
                    let mut fail = Label::new();
                    self.masm().move_xmm_register_f64(SCRATCH_DOUBLE_REG, (-2147483647i32 - 1) as f64);
                    if instr.input_at_mut(0).is_fp_register() {
                        self.masm().ucomisd::<XMMRegister>(SCRATCH_DOUBLE_REG, i.input_double_register(0));
                    } else {
                        self.masm().ucomisd::<Operand>(SCRATCH_DOUBLE_REG, i.input_operand(0, 0));
                    }
                    // If the input is NaN, then the conversion fails.
                    self.masm().j(Condition::ParityEven, fail.p(), LabelDistance::Near);
                    // If the input is INT32_MIN, then the conversion succeeds.
                    self.masm().j(Condition::Equal, done.p(), LabelDistance::Near);
                    self.masm().cmpl::<Register, Immediate>(output_reg, Immediate::new(1));
                    // If the conversion results in INT32_MIN, but the input was not
                    // INT32_MIN, then the conversion fails.
                    self.masm().j(Condition::NoOverflow, done.p(), LabelDistance::Near);
                    self.masm().bind(fail.p());
                    self.masm().move_(success_reg, 0);
                    self.masm().bind(done.p());
                }
            }
            ArchOpcode::SSEFloat64ToUint32 => {
                let mut fail = Label::new();
                // Set Projection(1) to 0, denoting value out of range.
                if instr.output_count() > 1 {
                    self.masm().move_(i.output_register(1), 0);
                }
                if instr.input_at_mut(0).is_fp_register() {
                    self.masm().cvttsd2ui_xmm_register(i.output_register(0), i.input_double_register(0), fail.p());
                } else {
                    self.masm().cvttsd2ui(i.output_register(0), i.input_operand(0, 0), fail.p());
                }
                // Set Projection(1) to 1, denoting value in range (otherwise the
                // conversion above would have jumped to `fail`), which is the success
                // case.
                if instr.output_count() > 1 {
                    self.masm().move_(i.output_register(1), 1);
                }
                self.masm().bind(fail.p());
            }
            ArchOpcode::SSEFloat32ToInt64 => 'switch: {
                let output_reg = i.output_register(0);
                if instr.output_count() == 1 {
                    if instr.input_at_mut(0).is_fp_register() {
                        self.masm().cvttss2siq(output_reg, i.input_double_register(0));
                    } else {
                        self.masm().cvttss2siq_operand(output_reg, i.input_operand(0, 0));
                    }
                    break 'switch;
                }
                rt::dcheck!(2 == instr.output_count());
                let success_reg = i.output_register(1);
                if CpuFeatures::is_supported(CpuFeature::SSE4_1) || CpuFeatures::is_supported(CpuFeature::AVX) {
                    let rounded = SCRATCH_DOUBLE_REG;
                    if instr.input_at_mut(0).is_fp_register() {
                        self.masm().roundss::<XMMRegister>(
                            rounded,
                            i.input_double_register(0),
                            RoundingMode::RoundToZero,
                        );
                        self.masm().cvttss2siq(output_reg, i.input_double_register(0));
                    } else {
                        self.masm().roundss::<Operand>(rounded, i.input_operand(0, 0), RoundingMode::RoundToZero);
                        // Convert {rounded} instead of the input operand, to avoid another
                        // load.
                        self.masm().cvttss2siq(output_reg, rounded);
                    }
                    let converted_back = i.temp_simd128_register(0);
                    self.masm().cvtqsi2ss(converted_back, output_reg);
                    // Compare the converted back value to the rounded value, set
                    // success_reg to 0 if they differ, or 1 on success.
                    self.masm().cmpeqss(converted_back, rounded);
                    self.masm().movq_register(success_reg, converted_back);
                    self.masm().and(success_reg, Immediate::new(1));
                } else {
                    // Less efficient code for non-AVX and non-SSE4_1 CPUs.
                    if instr.input_at_mut(0).is_fp_register() {
                        self.masm().cvttss2siq(i.output_register(0), i.input_double_register(0));
                    } else {
                        self.masm().cvttss2siq_operand(i.output_register(0), i.input_operand(0, 0));
                    }
                    self.masm().move_(success_reg, 1);
                    let mut done = Label::new();
                    let mut fail = Label::new();
                    self.masm().move_xmm_register(SCRATCH_DOUBLE_REG, (-isize::MAX - 1) as f32);
                    if instr.input_at_mut(0).is_fp_register() {
                        self.masm().ucomiss::<XMMRegister>(SCRATCH_DOUBLE_REG, i.input_double_register(0));
                    } else {
                        self.masm().ucomiss::<Operand>(SCRATCH_DOUBLE_REG, i.input_operand(0, 0));
                    }
                    // If the input is NaN, then the conversion fails.
                    self.masm().j(Condition::ParityEven, fail.p(), LabelDistance::Near);
                    // If the input is INT64_MIN, then the conversion succeeds.
                    self.masm().j(Condition::Equal, done.p(), LabelDistance::Near);
                    Assembler::cmpq::<Register, Immediate>(&*self.masm(), output_reg, Immediate::new(1));
                    // If the conversion results in INT64_MIN, but the input was not
                    // INT64_MIN, then the conversion fails.
                    self.masm().j(Condition::NoOverflow, done.p(), LabelDistance::Near);
                    self.masm().bind(fail.p());
                    self.masm().move_(success_reg, 0);
                    self.masm().bind(done.p());
                }
            }
            ArchOpcode::SSEFloat64ToInt64 => 'switch: {
                let output_reg = i.output_register(0);
                if instr.output_count() == 1 {
                    if instr.input_at_mut(0).is_fp_register() {
                        self.masm().cvttsd2siq(output_reg, i.input_double_register(0));
                    } else {
                        self.masm().cvttsd2siq_operand(output_reg, i.input_operand(0, 0));
                    }
                    break 'switch;
                }
                rt::dcheck!(2 == instr.output_count());
                let success_reg = i.output_register(1);
                if CpuFeatures::is_supported(CpuFeature::SSE4_1) || CpuFeatures::is_supported(CpuFeature::AVX) {
                    let rounded = SCRATCH_DOUBLE_REG;
                    if instr.input_at_mut(0).is_fp_register() {
                        self.masm().roundsd::<XMMRegister>(
                            rounded,
                            i.input_double_register(0),
                            RoundingMode::RoundToZero,
                        );
                        self.masm().cvttsd2siq(output_reg, i.input_double_register(0));
                    } else {
                        self.masm().roundsd::<Operand>(rounded, i.input_operand(0, 0), RoundingMode::RoundToZero);
                        // Convert {rounded} instead of the input operand, to avoid another
                        // load.
                        self.masm().cvttsd2siq(output_reg, rounded);
                    }
                    let converted_back = i.temp_simd128_register(0);
                    self.masm().cvtqsi2sd(converted_back, output_reg);
                    // Compare the converted back value to the rounded value, set
                    // success_reg to 0 if they differ, or 1 on success.
                    self.masm().cmpeqsd(converted_back, rounded);
                    self.masm().movq_register(success_reg, converted_back);
                    self.masm().and(success_reg, Immediate::new(1));
                } else {
                    // Less efficient code for non-AVX and non-SSE4_1 CPUs.
                    if instr.input_at_mut(0).is_fp_register() {
                        self.masm().cvttsd2siq(i.output_register(0), i.input_double_register(0));
                    } else {
                        self.masm().cvttsd2siq_operand(i.output_register(0), i.input_operand(0, 0));
                    }
                    self.masm().move_(success_reg, 1);
                    let mut done = Label::new();
                    let mut fail = Label::new();
                    self.masm().move_xmm_register_f64(SCRATCH_DOUBLE_REG, (-isize::MAX - 1) as f64);
                    if instr.input_at_mut(0).is_fp_register() {
                        self.masm().ucomisd::<XMMRegister>(SCRATCH_DOUBLE_REG, i.input_double_register(0));
                    } else {
                        self.masm().ucomisd::<Operand>(SCRATCH_DOUBLE_REG, i.input_operand(0, 0));
                    }
                    // If the input is NaN, then the conversion fails.
                    self.masm().j(Condition::ParityEven, fail.p(), LabelDistance::Near);
                    // If the input is INT64_MIN, then the conversion succeeds.
                    self.masm().j(Condition::Equal, done.p(), LabelDistance::Near);
                    Assembler::cmpq::<Register, Immediate>(&*self.masm(), output_reg, Immediate::new(1));
                    // If the conversion results in INT64_MIN, but the input was not
                    // INT64_MIN, then the conversion fails.
                    self.masm().j(Condition::NoOverflow, done.p(), LabelDistance::Near);
                    self.masm().bind(fail.p());
                    self.masm().move_(success_reg, 0);
                    self.masm().bind(done.p());
                }
            }
            ArchOpcode::SSEFloat32ToUint64 => {
                // See SSEFloat64ToUint32 for explanation.
                let mut fail = Label::new();
                if instr.output_count() > 1 {
                    self.masm().move_(i.output_register(1), 0);
                }
                if instr.input_at_mut(0).is_fp_register() {
                    self.masm().cvttss2uiq_xmm_register(i.output_register(0), i.input_double_register(0), fail.p());
                } else {
                    self.masm().cvttss2uiq(i.output_register(0), i.input_operand(0, 0), fail.p());
                }
                if instr.output_count() > 1 {
                    self.masm().move_(i.output_register(1), 1);
                }
                self.masm().bind(fail.p());
            }
            ArchOpcode::SSEFloat64ToUint64 => {
                // See SSEFloat64ToUint32 for explanation.
                let mut fail = Label::new();
                if instr.output_count() > 1 {
                    self.masm().move_(i.output_register(1), 0);
                }
                if instr.input_at_mut(0).is_fp_register() {
                    self.masm().cvttsd2uiq_xmm_register(i.output_register(0), i.input_double_register(0), fail.p());
                } else {
                    self.masm().cvttsd2uiq(i.output_register(0), i.input_operand(0, 0), fail.p());
                }
                if instr.output_count() > 1 {
                    self.masm().move_(i.output_register(1), 1);
                }
                self.masm().bind(fail.p());
            }
            ArchOpcode::SSEInt32ToFloat64 => {
                if has_register_input(instr, 0) {
                    self.masm().cvtlsi2sd(i.output_double_register(0), i.input_register(0));
                } else {
                    self.masm().cvtlsi2sd_operand(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEInt32ToFloat32 => {
                if has_register_input(instr, 0) {
                    self.masm().cvtlsi2ss(i.output_double_register(0), i.input_register(0));
                } else {
                    self.masm().cvtlsi2ss_operand(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEInt64ToFloat32 => {
                if has_register_input(instr, 0) {
                    self.masm().cvtqsi2ss(i.output_double_register(0), i.input_register(0));
                } else {
                    self.masm().cvtqsi2ss_operand(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEInt64ToFloat64 => {
                if has_register_input(instr, 0) {
                    self.masm().cvtqsi2sd(i.output_double_register(0), i.input_register(0));
                } else {
                    self.masm().cvtqsi2sd_operand(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEUint64ToFloat32 => {
                if has_register_input(instr, 0) {
                    self.masm().cvtqui2ss(i.output_double_register(0), i.input_register(0));
                } else {
                    self.masm().cvtqui2ss_operand(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEUint64ToFloat64 => {
                if has_register_input(instr, 0) {
                    self.masm().cvtqui2sd(i.output_double_register(0), i.input_register(0));
                } else {
                    self.masm().cvtqui2sd_operand(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEUint32ToFloat64 => {
                if has_register_input(instr, 0) {
                    self.masm().cvtlui2sd(i.output_double_register(0), i.input_register(0));
                } else {
                    self.masm().cvtlui2sd_operand(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEUint32ToFloat32 => {
                if has_register_input(instr, 0) {
                    self.masm().cvtlui2ss(i.output_double_register(0), i.input_register(0));
                } else {
                    self.masm().cvtlui2ss_operand(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::SSEFloat64ExtractLowWord32 => {
                if instr.input_at_mut(0).is_fp_stack_slot() {
                    self.masm().movl::<Register, Operand>(i.output_register(0), i.input_operand(0, 0));
                } else {
                    self.masm().movd::<Register, XMMRegister>(i.output_register(0), i.input_double_register(0));
                }
            }
            ArchOpcode::SSEFloat64ExtractHighWord32 => {
                if instr.input_at_mut(0).is_fp_stack_slot() {
                    self.masm().movl::<Register, Operand>(i.output_register(0), i.input_operand(0, DOUBLE_SIZE / 2));
                } else {
                    self.masm().pextrd(i.output_register(0), i.input_double_register(0), 1);
                }
            }
            ArchOpcode::SSEFloat64InsertLowWord32 => {
                if has_register_input(instr, 1) {
                    self.masm().pinsrd::<Register>(i.output_double_register(0), i.input_register(1), 0, Ptr::null());
                } else {
                    self.masm().pinsrd::<Operand>(i.output_double_register(0), i.input_operand(1, 0), 0, Ptr::null());
                }
            }
            ArchOpcode::SSEFloat64InsertHighWord32 => {
                if has_register_input(instr, 1) {
                    self.masm().pinsrd::<Register>(i.output_double_register(0), i.input_register(1), 1, Ptr::null());
                } else {
                    self.masm().pinsrd::<Operand>(i.output_double_register(0), i.input_operand(1, 0), 1, Ptr::null());
                }
            }
            ArchOpcode::SSEFloat64LoadLowWord32 => {
                if has_register_input(instr, 0) {
                    self.masm().movd::<XMMRegister, Register>(i.output_double_register(0), i.input_register(0));
                } else {
                    self.masm().movd::<XMMRegister, Operand>(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::AVXFloat32Cmp => {
                if instr.input_at_mut(1).is_fp_register() {
                    self.masm().vucomiss(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().vucomiss_operand(i.input_double_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::AVXFloat32Add => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().vaddss_operand(i.output_double_register(0), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    self.masm().vaddss(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_double_register(1),
                    );
                } else {
                    self.masm().vaddss_operand(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_operand(1, 0),
                    );
                }
            }
            ArchOpcode::AVXFloat32Sub => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().vsubss_operand(i.output_double_register(0), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    self.masm().vsubss(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_double_register(1),
                    );
                } else {
                    self.masm().vsubss_operand(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_operand(1, 0),
                    );
                }
            }
            ArchOpcode::AVXFloat32Mul => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().vmulss_operand(i.output_double_register(0), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    self.masm().vmulss(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_double_register(1),
                    );
                } else {
                    self.masm().vmulss_operand(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_operand(1, 0),
                    );
                }
            }
            ArchOpcode::AVXFloat32Div => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().vdivss_operand(i.output_double_register(0), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    self.masm().vdivss(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_double_register(1),
                    );
                } else {
                    self.masm().vdivss_operand(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_operand(1, 0),
                    );
                }
            }
            ArchOpcode::AVXFloat64Cmp => {
                if instr.input_at_mut(1).is_fp_register() {
                    self.masm().vucomisd(i.input_double_register(0), i.input_double_register(1));
                } else {
                    self.masm().vucomisd_operand(i.input_double_register(0), i.input_operand(1, 0));
                }
            }
            ArchOpcode::AVXFloat64Add => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().vaddsd_operand(i.output_double_register(0), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    self.masm().vaddsd(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_double_register(1),
                    );
                } else {
                    self.masm().vaddsd_operand(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_operand(1, 0),
                    );
                }
            }
            ArchOpcode::AVXFloat64Sub => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().vsubsd_operand(i.output_double_register(0), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    self.masm().vsubsd(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_double_register(1),
                    );
                } else {
                    self.masm().vsubsd_operand(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_operand(1, 0),
                    );
                }
            }
            ArchOpcode::AVXFloat64Mul => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().vmulsd_operand(i.output_double_register(0), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    self.masm().vmulsd(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_double_register(1),
                    );
                } else {
                    self.masm().vmulsd_operand(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_operand(1, 0),
                    );
                }
            }
            ArchOpcode::AVXFloat64Div => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    let mut index: usize = 1;
                    let right = i.memory_operand(index.p());
                    self.masm().vdivsd_operand(i.output_double_register(0), i.input_double_register(0), right);
                } else if instr.input_at_mut(1).is_fp_register() {
                    self.masm().vdivsd(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_double_register(1),
                    );
                } else {
                    self.masm().vdivsd_operand(
                        i.output_double_register(0),
                        i.input_double_register(0),
                        i.input_operand(1, 0),
                    );
                }
            }
            ArchOpcode::X64Float32Abs => {
                self.masm().absps(i.output_double_register(0), i.input_double_register(0), SCRATCH_REGISTER);
            }
            ArchOpcode::X64Float32Neg => {
                SharedMacroAssembler::negps(
                    &*self.masm(),
                    i.output_double_register(0),
                    i.input_double_register(0),
                    SCRATCH_REGISTER,
                );
            }
            ArchOpcode::X64FAbs => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_abs
                            self.masm().absph(
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                SCRATCH_REGISTER,
                            );
                        }
                        LaneSize::L32 => {
                            // f32x4_abs
                            self.masm().absps(
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                SCRATCH_REGISTER,
                            );
                        }
                        LaneSize::L64 => {
                            // f64x2_abs
                            self.masm().abspd(
                                i.output_double_register(0),
                                i.input_double_register(0),
                                SCRATCH_REGISTER,
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L32 => {
                            // F32x8Abs
                            let dst = i.output_simd256_register();
                            let src = i.input_simd256_register(0);
                            if dst.eq(src.base.base) {
                                self.masm().vpcmpeqd_ymm_register(
                                    SCRATCH_SIMD256_REG,
                                    SCRATCH_SIMD256_REG,
                                    SCRATCH_SIMD256_REG,
                                );
                                self.masm().vpsrld_ymm_register_u8(SCRATCH_SIMD256_REG, SCRATCH_SIMD256_REG, 1);
                                self.masm().vpand_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                            } else {
                                self.masm().vpcmpeqd_ymm_register(dst, dst, dst);
                                self.masm().vpsrld_ymm_register_u8(dst, dst, 1);
                                self.masm().vpand_ymm_register(dst, dst, src);
                            }
                        }
                        LaneSize::L64 => {
                            // F64x4Abs
                            let dst = i.output_simd256_register();
                            let src = i.input_simd256_register(0);
                            if dst.eq(src.base.base) {
                                self.masm().vpcmpeqq_ymm_register(
                                    SCRATCH_SIMD256_REG,
                                    SCRATCH_SIMD256_REG,
                                    SCRATCH_SIMD256_REG,
                                );
                                self.masm().vpsrlq_ymm_register_u8(SCRATCH_SIMD256_REG, SCRATCH_SIMD256_REG, 1);
                                self.masm().vpand_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                            } else {
                                self.masm().vpcmpeqq_ymm_register(dst, dst, dst);
                                self.masm().vpsrlq_ymm_register_u8(dst, dst, 1);
                                self.masm().vpand_ymm_register(dst, dst, src);
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64Float64Abs => {
                self.masm().abspd(i.output_double_register(0), i.input_double_register(0), SCRATCH_REGISTER);
            }
            ArchOpcode::X64FNeg => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_neg
                            self.masm().negph(
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                SCRATCH_REGISTER,
                            );
                        }
                        LaneSize::L32 => {
                            // f32x4_neg
                            SharedMacroAssembler::negps(
                                &*self.masm(),
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                SCRATCH_REGISTER,
                            );
                        }
                        LaneSize::L64 => {
                            // f64x2_neg
                            SharedMacroAssembler::negpd(
                                &*self.masm(),
                                i.output_double_register(0),
                                i.input_double_register(0),
                                SCRATCH_REGISTER,
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L32 => {
                            // F32x8Neg
                            self.masm().negps(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                SCRATCH_SIMD256_REG,
                            );
                        }
                        LaneSize::L64 => {
                            // F64x4Neg
                            self.masm().negpd(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                SCRATCH_SIMD256_REG,
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64Float64Neg => {
                SharedMacroAssembler::negpd(
                    &*self.masm(),
                    i.output_double_register(0),
                    i.input_double_register(0),
                    SCRATCH_REGISTER,
                );
            }
            ArchOpcode::SSEFloat64SilenceNaN => {
                self.masm().canonicalize_nan_with_src(i.output_double_register(0), i.input_double_register(0));
            }
            ArchOpcode::X64Movsxbl => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    self.masm().movsxbl_operand(i.output_register(0), i.memory_operand_usize(0));
                } else if has_register_input(instr, 0) {
                    self.masm().movsxbl(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().movsxbl_operand(i.output_register(0), i.input_operand(0, 0));
                }
                self.masm().assert_zero_extended(i.output_register(0));
            }
            ArchOpcode::X64Movzxbl => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    self.masm().movzxbl::<Operand>(i.output_register(0), i.memory_operand_usize(0));
                } else if has_register_input(instr, 0) {
                    self.masm().movzxbl::<Register>(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().movzxbl::<Operand>(i.output_register(0), i.input_operand(0, 0));
                }
                self.masm().assert_zero_extended(i.output_register(0));
            }
            ArchOpcode::X64Movsxbq => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    self.masm().movsxbq(i.output_register(0), i.memory_operand_usize(0));
                } else if has_register_input(instr, 0) {
                    self.masm().movsxbq_register(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().movsxbq(i.output_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::X64Movzxbq => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    self.masm().movzxbq(i.output_register(0), i.memory_operand_usize(0));
                } else if has_register_input(instr, 0) {
                    self.masm().movzxbq_register(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().movzxbq(i.output_register(0), i.input_operand(0, 0));
                }
                self.masm().assert_zero_extended(i.output_register(0));
            }
            ArchOpcode::X64Movb => {
                let mut index: usize = 0;
                let operand = i.memory_operand(index.p());
                if has_immediate_input(instr, index) {
                    let value = Immediate::new(i.input_int8(index) as i32);
                    emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                        self.zone(),
                        self.p(),
                        self.masm(),
                        operand,
                        value,
                        i.p(),
                        self.determine_stub_call_mode(),
                        MachineRepresentation::Word8,
                        instr,
                    );
                } else {
                    let value = i.input_register(index);
                    emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                        self.zone(),
                        self.p(),
                        self.masm(),
                        operand,
                        value,
                        i.p(),
                        self.determine_stub_call_mode(),
                        MachineRepresentation::Word8,
                        instr,
                    );
                }
            }
            ArchOpcode::X64Movsxwl => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    self.masm().movsxwl_operand(i.output_register(0), i.memory_operand_usize(0));
                } else if has_register_input(instr, 0) {
                    self.masm().movsxwl(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().movsxwl_operand(i.output_register(0), i.input_operand(0, 0));
                }
                self.masm().assert_zero_extended(i.output_register(0));
            }
            ArchOpcode::X64Movzxwl => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    self.masm().movzxwl(i.output_register(0), i.memory_operand_usize(0));
                } else if has_register_input(instr, 0) {
                    self.masm().movzxwl_register(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().movzxwl(i.output_register(0), i.input_operand(0, 0));
                }
                self.masm().assert_zero_extended(i.output_register(0));
            }
            ArchOpcode::X64Movsxwq => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    self.masm().movsxwq(i.output_register(0), i.memory_operand_usize(0));
                } else if has_register_input(instr, 0) {
                    self.masm().movsxwq_register(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().movsxwq(i.output_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::X64Movzxwq => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    self.masm().movzxwq::<Operand>(i.output_register(0), i.memory_operand_usize(0));
                } else if has_register_input(instr, 0) {
                    self.masm().movzxwq::<Register>(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().movzxwq::<Operand>(i.output_register(0), i.input_operand(0, 0));
                }
                self.masm().assert_zero_extended(i.output_register(0));
            }
            ArchOpcode::X64Movw => {
                let mut index: usize = 0;
                let operand = i.memory_operand(index.p());
                if has_immediate_input(instr, index) {
                    let value = Immediate::new(i.input_int16(index) as i32);
                    emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                        self.zone(),
                        self.p(),
                        self.masm(),
                        operand,
                        value,
                        i.p(),
                        self.determine_stub_call_mode(),
                        MachineRepresentation::Word16,
                        instr,
                    );
                } else {
                    let value = i.input_register(index);
                    emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                        self.zone(),
                        self.p(),
                        self.masm(),
                        operand,
                        value,
                        i.p(),
                        self.determine_stub_call_mode(),
                        MachineRepresentation::Word16,
                        instr,
                    );
                }
            }
            ArchOpcode::X64Movl => {
                if instr.has_output() {
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    if has_addressing_mode(instr) {
                        let address = i.memory_operand_usize(0);
                        self.masm().movl::<Register, Operand>(i.output_register(0), address);
                        emit_tsan_relaxed_load_ool_if_needed(
                            self.zone(),
                            self.p(),
                            self.masm(),
                            address,
                            make_shared_base_tsan_argument(instr, i.p()),
                            i.p(),
                            self.determine_stub_call_mode(),
                            INT32_SIZE,
                        );
                    } else if has_register_input(instr, 0) {
                        self.masm().movl::<Register, Register>(i.output_register(0), i.input_register(0));
                    } else {
                        self.masm().movl::<Register, Operand>(i.output_register(0), i.input_operand(0, 0));
                    }
                    self.masm().assert_zero_extended(i.output_register(0));
                } else {
                    let mut index: usize = 0;
                    let operand = i.memory_operand(index.p());
                    if has_immediate_input(instr, index) {
                        let value = i.input_immediate(index);
                        emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                            self.zone(),
                            self.p(),
                            self.masm(),
                            operand,
                            value,
                            i.p(),
                            self.determine_stub_call_mode(),
                            MachineRepresentation::Word32,
                            instr,
                        );
                    } else {
                        let value = i.input_register(index);
                        emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                            self.zone(),
                            self.p(),
                            self.masm(),
                            operand,
                            value,
                            i.p(),
                            self.determine_stub_call_mode(),
                            MachineRepresentation::Word32,
                            instr,
                        );
                    }
                }
            }
            ArchOpcode::X64Movsxlq => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if has_addressing_mode(instr) {
                    self.masm().movsxlq_operand(i.output_register(0), i.memory_operand_usize(0));
                } else if has_register_input(instr, 0) {
                    self.masm().movsxlq(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().movsxlq_operand(i.output_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::ArchLoadTrustedPointer => {
                check!(instr.has_output(), c"instr->HasOutput()");
                let base = i.input_register(0);
                let mut offset = i.input_int32(1);
                let table = i.input_register(2);
                let first = i.input_int32(3) as TrustedPointerTag;
                let last = i.input_int32(4) as TrustedPointerTag;
                let tag_range = CppHeapPointerTagRange::with_last(first, last);
                let destination = i.output_register(0);
                let handle = i.temp_register(0);
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().movl::<Register, Operand>(handle, {
                    rt::local!(v = Operand::construct(base, offset));
                    *v
                });
                self.masm().shrl_register(handle, Immediate::new(TRUSTED_POINTER_HANDLE_SHIFT as i32));
                const { assert!(TRUSTED_POINTER_TABLE_ENTRY_SIZE_LOG2 == ScaleFactor::Times8 as i32) };
                Assembler::movq::<Register, Operand>(&*self.masm(), destination, {
                    rt::local!(v = Operand::construct_with_index(table, handle, ScaleFactor::Times8, 0));
                    *v
                });
                if is_fast_trusted_pointer_tag_range(tag_range) {
                    let mask = compute_untagging_mask_for_fast_trusted_pointer_tag(tag_range);
                    Assembler::movq::<Register, Immediate64>(
                        &*self.masm(),
                        SCRATCH_REGISTER,
                        Immediate64::new(mask as isize),
                    );
                    self.masm().andq_register::<Register>(destination, SCRATCH_REGISTER);
                } else {
                    let tag = handle; // Reuse handle for tag
                    Assembler::movq::<Register, Register>(&*self.masm(), tag, destination);
                    self.masm().shrq_register(tag, Immediate::new(TRUSTED_POINTER_TABLE_TAG_SHIFT as i32));
                    Assembler::movq::<Register, Immediate64>(&*self.masm(), SCRATCH_REGISTER, Immediate64::new(0));
                    if tag_range.size() == 1 {
                        self.masm().cmpl::<Register, Immediate>(tag, Immediate::new(tag_range.first as i32));
                        self.masm().cmovq(Condition::NotEqual, destination, SCRATCH_REGISTER);
                    } else {
                        self.masm().subl::<Register, Immediate>(tag, Immediate::new(tag_range.first as i32));
                        self.masm().cmpl::<Register, Immediate>(
                            tag,
                            Immediate::new(tag_range.last as i32 - tag_range.first as i32),
                        );
                        self.masm().cmovq(Condition::Above, destination, SCRATCH_REGISTER);
                    }
                    Assembler::movq::<Register, Immediate64>(
                        &*self.masm(),
                        SCRATCH_REGISTER,
                        Immediate64::new(TRUSTED_POINTER_TABLE_PAYLOAD_MASK as isize),
                    );
                    self.masm().andq_register::<Register>(destination, SCRATCH_REGISTER);
                }
            }
            ArchOpcode::X64MovqDecompressTaggedSigned => {
                check!(instr.has_output(), c"instr->HasOutput()");
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                let address = i.memory_operand_usize(0);
                self.masm().decompress_tagged_signed(i.output_register(0), address);
                emit_tsan_relaxed_load_ool_if_needed(
                    self.zone(),
                    self.p(),
                    self.masm(),
                    address,
                    make_shared_base_tsan_argument(instr, i.p()),
                    i.p(),
                    self.determine_stub_call_mode(),
                    TAGGED_SIZE,
                );
            }
            ArchOpcode::X64MovqDecompressTagged => {
                check!(instr.has_output(), c"instr->HasOutput()");
                if has_addressing_mode(instr) {
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    let address = i.memory_operand_usize(0);
                    self.masm().decompress_tagged(i.output_register(0), address);
                    emit_tsan_relaxed_load_ool_if_needed(
                        self.zone(),
                        self.p(),
                        self.masm(),
                        address,
                        make_shared_base_tsan_argument(instr, i.p()),
                        i.p(),
                        self.determine_stub_call_mode(),
                        TAGGED_SIZE,
                    );
                } else if instr.input_at_mut(0).is_register() {
                    self.masm().decompress_tagged_register(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().decompress_tagged(i.output_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::X64MovqCompressTagged => {
                // {emit_tsan_aware_store} calls record_trap_info_if_needed. No need to do it
                // here.
                check!(!instr.has_output(), c"!instr->HasOutput()");
                let mut index: usize = 0;
                let operand = i.memory_operand(index.p());
                if has_immediate_input(instr, index) {
                    let value = i.input_immediate(index);
                    emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                        self.zone(),
                        self.p(),
                        self.masm(),
                        operand,
                        value,
                        i.p(),
                        self.determine_stub_call_mode(),
                        MachineRepresentation::Tagged,
                        instr,
                    );
                } else {
                    let value = i.input_register(index);
                    emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                        self.zone(),
                        self.p(),
                        self.masm(),
                        operand,
                        value,
                        i.p(),
                        self.determine_stub_call_mode(),
                        MachineRepresentation::Tagged,
                        instr,
                    );
                }
            }
            ArchOpcode::X64MovqDecompressProtected => {
                check!(instr.has_output(), c"instr->HasOutput()");
                let address = i.memory_operand_usize(0);
                self.masm().decompress_protected(i.output_register(0), address);
                // DCHECK(!instr->shared_base());
                emit_tsan_relaxed_load_ool_if_needed(
                    self.zone(),
                    self.p(),
                    self.masm(),
                    address,
                    optional_3::new(),
                    i.p(),
                    self.determine_stub_call_mode(),
                    TAGGED_SIZE,
                );
            }
            ArchOpcode::X64MovqStoreTrustedPointer => {
                check!(!instr.has_output(), c"!instr->HasOutput()");
                let mut index: usize = 0;
                let operand = i.memory_operand(index.p());
                check!(!has_immediate_input(instr, index), c"!HasImmediateInput(instr, index)");
                let value = i.input_register(index);
                emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                    self.zone(),
                    self.p(),
                    self.masm(),
                    operand,
                    value,
                    i.p(),
                    self.determine_stub_call_mode(),
                    MachineRepresentation::TrustedPointer,
                    instr,
                );
            }
            ArchOpcode::X64MovqDecodeSandboxedPointer => {
                check!(instr.has_output(), c"instr->HasOutput()");
                let address = i.memory_operand_usize(0);
                let dst = i.output_register(0);
                Assembler::movq::<Register, Operand>(&*self.masm(), dst, address);
                self.masm().decode_sandboxed_pointer(dst);
                // DCHECK(!instr->shared_base());
                emit_tsan_relaxed_load_ool_if_needed(
                    self.zone(),
                    self.p(),
                    self.masm(),
                    address,
                    optional_3::new(),
                    i.p(),
                    self.determine_stub_call_mode(),
                    SYSTEM_POINTER_SIZE,
                );
            }
            ArchOpcode::X64MovqEncodeSandboxedPointer => {
                check!(!instr.has_output(), c"!instr->HasOutput()");
                let mut index: usize = 0;
                let operand = i.memory_operand(index.p());
                check!(!has_immediate_input(instr, index), c"!HasImmediateInput(instr, index)");
                let value = i.input_register(index);
                emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                    self.zone(),
                    self.p(),
                    self.masm(),
                    operand,
                    value,
                    i.p(),
                    self.determine_stub_call_mode(),
                    MachineRepresentation::SandboxedPointer,
                    instr,
                );
            }
            ArchOpcode::X64Movq => {
                if instr.has_output() {
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    let address = i.memory_operand_usize(0);
                    Assembler::movq::<Register, Operand>(&*self.masm(), i.output_register(0), address);
                    emit_tsan_relaxed_load_ool_if_needed(
                        self.zone(),
                        self.p(),
                        self.masm(),
                        address,
                        make_shared_base_tsan_argument(instr, i.p()),
                        i.p(),
                        self.determine_stub_call_mode(),
                        INT64_SIZE,
                    );
                } else {
                    let mut index: usize = 0;
                    let operand = i.memory_operand(index.p());
                    if has_immediate_input(instr, index) {
                        let value = i.input_immediate(index);
                        emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                            self.zone(),
                            self.p(),
                            self.masm(),
                            operand,
                            value,
                            i.p(),
                            self.determine_stub_call_mode(),
                            MachineRepresentation::Word64,
                            instr,
                        );
                    } else {
                        let value = i.input_register(index);
                        emit_tsan_aware_store::<{ memory_order_::RELAXED }, _>(
                            self.zone(),
                            self.p(),
                            self.masm(),
                            operand,
                            value,
                            i.p(),
                            self.determine_stub_call_mode(),
                            MachineRepresentation::Word64,
                            instr,
                        );
                    }
                }
            }
            ArchOpcode::X64Movsh => {
                if instr.has_output() {
                    let dst = i.output_double_register(0);
                    if CpuFeatures::is_supported(CpuFeature::AVX2) {
                        record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                        self.masm().vpbroadcastw_xmm_register::<Operand>(dst, i.memory_operand_usize(0));
                    } else {
                        self.masm().vxorps(dst, dst, dst);
                        record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                        self.masm().vpinsrw_operand(dst, dst, i.memory_operand_usize(0), 0);
                    }
                    self.masm().vcvtph2ps(dst, dst);
                } else {
                    let mut index: usize = 0;
                    let operand = i.memory_operand(index.p());
                    self.masm().vcvtps2ph_xmm_register(SCRATCH_DOUBLE_REG, i.input_double_register(index), 0);
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().pextrw::<Operand>(operand, SCRATCH_DOUBLE_REG, 0);
                }
            }
            ArchOpcode::X64Movss => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if instr.has_output() {
                    self.masm().movss::<XMMRegister, Operand>(i.output_double_register(0), i.memory_operand_usize(0));
                } else {
                    let mut index: usize = 0;
                    let operand = i.memory_operand(index.p());
                    self.masm().movss::<Operand, XMMRegister>(operand, i.input_double_register(index));
                }
            }
            ArchOpcode::X64Movsd => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if instr.has_output() {
                    self.masm().movsd::<XMMRegister, Operand>(i.output_double_register(0), i.memory_operand_usize(0));
                } else {
                    let mut index: usize = 0;
                    let operand = i.memory_operand(index.p());
                    self.masm().movsd::<Operand, XMMRegister>(operand, i.input_double_register(index));
                }
            }
            ArchOpcode::X64Movdqu => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if instr.has_output() {
                    self.masm().movdqu::<XMMRegister, Operand>(i.output_simd128_register(), i.memory_operand_usize(0));
                } else {
                    let mut index: usize = 0;
                    let operand = i.memory_operand(index.p());
                    self.masm().movdqu::<Operand, XMMRegister>(operand, i.input_simd128_register(index));
                }
            }
            ArchOpcode::X64BitcastFI => {
                if instr.input_at_mut(0).is_fp_stack_slot() {
                    self.masm().movl::<Register, Operand>(i.output_register(0), i.input_operand(0, 0));
                } else {
                    self.masm().movd::<Register, XMMRegister>(i.output_register(0), i.input_double_register(0));
                }
            }
            ArchOpcode::X64BitcastDL => {
                if instr.input_at_mut(0).is_fp_stack_slot() {
                    Assembler::movq::<Register, Operand>(&*self.masm(), i.output_register(0), i.input_operand(0, 0));
                } else {
                    self.masm().movq_register(i.output_register(0), i.input_double_register(0));
                }
            }
            ArchOpcode::X64BitcastIF => {
                if has_register_input(instr, 0) {
                    self.masm().movd::<XMMRegister, Register>(i.output_double_register(0), i.input_register(0));
                } else {
                    self.masm().movss::<XMMRegister, Operand>(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::X64BitcastLD => {
                if has_register_input(instr, 0) {
                    self.masm().movq(i.output_double_register(0), i.input_register(0));
                } else {
                    self.masm().movsd::<XMMRegister, Operand>(i.output_double_register(0), i.input_operand(0, 0));
                }
            }
            ArchOpcode::X64Lea32 => {
                let mode = AddressingModeField::decode(instr.opcode());
                // Shorten "leal" to "addl", "subl" or "shll" if the register allocation
                // and addressing mode just happens to work out. The "addl"/"subl" forms
                // in these cases are faster based on measurements.
                if i.input_register(0).eq(i.output_register(0).base) {
                    if matches!(mode, AddressingMode::Mode_MRI) {
                        let constant_summand = i.input_int32(1);
                        rt::dcheck!(0 != constant_summand);
                        if constant_summand > 0 {
                            self.masm()
                                .addl::<Register, Immediate>(i.output_register(0), Immediate::new(constant_summand));
                        } else {
                            self.masm().subl::<Register, Immediate>(
                                i.output_register(0),
                                Immediate::new(negate_with_wraparound(constant_summand)),
                            );
                        }
                    } else if matches!(mode, AddressingMode::Mode_MR1) {
                        if i.input_register(1).eq(i.output_register(0).base) {
                            self.masm().shll_register(i.output_register(0), Immediate::new(1));
                        } else {
                            self.masm().addl::<Register, Register>(i.output_register(0), i.input_register(1));
                        }
                    } else if matches!(mode, AddressingMode::Mode_M2) {
                        self.masm().shll_register(i.output_register(0), Immediate::new(1));
                    } else if matches!(mode, AddressingMode::Mode_M4) {
                        self.masm().shll_register(i.output_register(0), Immediate::new(2));
                    } else if matches!(mode, AddressingMode::Mode_M8) {
                        self.masm().shll_register(i.output_register(0), Immediate::new(3));
                    } else {
                        self.masm().leal(i.output_register(0), i.memory_operand_usize(0));
                    }
                } else if matches!(mode, AddressingMode::Mode_MR1) && i.input_register(1).eq(i.output_register(0).base)
                {
                    self.masm().addl::<Register, Register>(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().leal(i.output_register(0), i.memory_operand_usize(0));
                }
                self.masm().assert_zero_extended(i.output_register(0));
            }
            ArchOpcode::X64Lea => {
                let mode = AddressingModeField::decode(instr.opcode());
                // Shorten "leaq" to "addq", "subq" or "shlq" if the register allocation
                // and addressing mode just happens to work out. The "addq"/"subq" forms
                // in these cases are faster based on measurements.
                if i.input_register(0).eq(i.output_register(0).base) {
                    if matches!(mode, AddressingMode::Mode_MRI) {
                        let constant_summand = i.input_int32(1);
                        if constant_summand > 0 {
                            self.masm()
                                .addq::<Register, Immediate>(i.output_register(0), Immediate::new(constant_summand));
                        } else if constant_summand < 0 {
                            self.masm().subq_ps::<Register, Immediate>(
                                i.output_register(0),
                                Immediate::new(constant_summand.wrapping_neg()),
                            );
                        }
                    } else if matches!(mode, AddressingMode::Mode_MR1) {
                        if i.input_register(1).eq(i.output_register(0).base) {
                            self.masm().shlq_register(i.output_register(0), Immediate::new(1));
                        } else {
                            self.masm().addq::<Register, Register>(i.output_register(0), i.input_register(1));
                        }
                    } else if matches!(mode, AddressingMode::Mode_M2) {
                        self.masm().shlq_register(i.output_register(0), Immediate::new(1));
                    } else if matches!(mode, AddressingMode::Mode_M4) {
                        self.masm().shlq_register(i.output_register(0), Immediate::new(2));
                    } else if matches!(mode, AddressingMode::Mode_M8) {
                        self.masm().shlq_register(i.output_register(0), Immediate::new(3));
                    } else {
                        self.masm().leaq(i.output_register(0), i.memory_operand_usize(0));
                    }
                } else if matches!(mode, AddressingMode::Mode_MR1) && i.input_register(1).eq(i.output_register(0).base)
                {
                    self.masm().addq::<Register, Register>(i.output_register(0), i.input_register(0));
                } else {
                    self.masm().leaq(i.output_register(0), i.memory_operand_usize(0));
                }
            }
            ArchOpcode::X64Dec32 => {
                self.masm().decl::<Register>(i.output_register(0));
            }
            ArchOpcode::X64Inc32 => {
                self.masm().incl::<Register>(i.output_register(0));
            }
            ArchOpcode::X64Push => {
                let stack_decrement = i.input_int32(0);
                let slots = stack_decrement / SYSTEM_POINTER_SIZE;
                // Whenever codegen uses pushq, we need to check if stack_decrement
                // contains any extra padding and adjust the stack before the pushq.
                if has_addressing_mode(instr) {
                    self.masm().allocate_stack_space_i32(stack_decrement.wrapping_sub(SYSTEM_POINTER_SIZE));
                    let mut index: usize = 1;
                    let operand = i.memory_operand(index.p());
                    self.masm().pushq_operand(operand);
                } else if has_immediate_input(instr, 1) {
                    self.masm().allocate_stack_space_i32(stack_decrement.wrapping_sub(SYSTEM_POINTER_SIZE));
                    self.masm().pushq_immediate(i.input_immediate(1));
                } else {
                    let input = instr.input_at_mut(1);
                    if input.is_register() {
                        self.masm().allocate_stack_space_i32(stack_decrement.wrapping_sub(SYSTEM_POINTER_SIZE));
                        self.masm().pushq(i.input_register(1));
                    } else if input.is_float_register() || input.is_double_register() {
                        rt::dcheck!(stack_decrement >= SYSTEM_POINTER_SIZE);
                        self.masm().allocate_stack_space_i32(stack_decrement);
                        self.masm().movsd::<Operand, XMMRegister>(
                            {
                                rt::local!(v = Operand::construct(RSP, 0));
                                *v
                            },
                            i.input_double_register(1),
                        );
                    } else if input.can_be_simd128_register() {
                        rt::dcheck!(stack_decrement >= SIMD128_SIZE);
                        self.masm().allocate_stack_space_i32(stack_decrement);
                        // TODO(bbudge) Use Movaps when slots are aligned.
                        self.masm().movups::<Operand, XMMRegister>(
                            {
                                rt::local!(v = Operand::construct(RSP, 0));
                                *v
                            },
                            i.input_simd128_register(1),
                        );
                    } else if input.is_stack_slot() || input.is_float_stack_slot() || input.is_double_stack_slot() {
                        self.masm().allocate_stack_space_i32(stack_decrement.wrapping_sub(SYSTEM_POINTER_SIZE));
                        self.masm().pushq_operand(i.input_operand(1, 0));
                    } else {
                        // Simd256 stack slots can be used as Simd128 since the lower
                        // 128 bits are at the base address, analogous to register aliasing.
                        // DCHECK(input->CanBeSimd128StackSlot());
                        rt::dcheck!(stack_decrement >= SIMD128_SIZE);
                        // TODO(bbudge) Use Movaps when slots are aligned.
                        self.masm().movups::<XMMRegister, Operand>(SCRATCH_DOUBLE_REG, i.input_operand(1, 0));
                        self.masm().allocate_stack_space_i32(stack_decrement);
                        self.masm().movups::<Operand, XMMRegister>(
                            {
                                rt::local!(v = Operand::construct(RSP, 0));
                                *v
                            },
                            SCRATCH_DOUBLE_REG,
                        );
                    }
                }
                self.frame_access_state().increase_sp_delta(slots);
                self.unwinding_info_writer.maybe_increase_base_offset_at(self.masm().pc_offset(), stack_decrement);
            }
            ArchOpcode::X64Poke => {
                let slot = <BitField<i32, 23, 9>>::decode::<{ <BitField<i32, 23, 9>>::MASK_I32 }, { BIT_FIELD_SHIFT_23 }>(
                    instr.opcode(),
                );
                if has_immediate_input(instr, 0) {
                    Assembler::movq::<Operand, Immediate>(
                        &*self.masm(),
                        {
                            rt::local!(v = Operand::construct(RSP, slot.wrapping_mul(SYSTEM_POINTER_SIZE)));
                            *v
                        },
                        i.input_immediate(0),
                    );
                } else if instr.input_at_mut(0).is_fp_register() {
                    let op = LocationOperand::cast_mut(instr.input_at_mut(0));
                    if matches!(op.representation(), MachineRepresentation::Float64) {
                        self.masm().movsd::<Operand, XMMRegister>(
                            {
                                rt::local!(v = Operand::construct(RSP, slot.wrapping_mul(SYSTEM_POINTER_SIZE)));
                                *v
                            },
                            i.input_double_register(0),
                        );
                    } else {
                        rt::dcheck!(matches!(op.representation(), MachineRepresentation::Float32));
                        self.masm().movss::<Operand, XMMRegister>(
                            {
                                rt::local!(v = Operand::construct(RSP, slot.wrapping_mul(SYSTEM_POINTER_SIZE)));
                                *v
                            },
                            i.input_float_register(0),
                        );
                    }
                } else {
                    Assembler::movq::<Operand, Register>(
                        &*self.masm(),
                        {
                            rt::local!(v = Operand::construct(RSP, slot.wrapping_mul(SYSTEM_POINTER_SIZE)));
                            *v
                        },
                        i.input_register(0),
                    );
                }
            }
            ArchOpcode::X64Peek => {
                let reverse_slot = i.input_int32(0);
                let mut offset =
                    frame_slot_to_fp_offset(self.frame().get_total_frame_slot_count().wrapping_sub(reverse_slot));
                if instr.output_at_mut(0).is_fp_register() {
                    let op = LocationOperand::cast_mut(instr.output_at_mut(0));
                    if matches!(op.representation(), MachineRepresentation::Float64) {
                        self.masm().movsd::<XMMRegister, Operand>(i.output_double_register(0), {
                            rt::local!(v = Operand::construct(RBP, offset));
                            *v
                        });
                    } else if matches!(op.representation(), MachineRepresentation::Float32) {
                        self.masm().movss::<XMMRegister, Operand>(i.output_float_register(0), {
                            rt::local!(v = Operand::construct(RBP, offset));
                            *v
                        });
                    } else {
                        rt::dcheck!(matches!(op.representation(), MachineRepresentation::Simd128));
                        self.masm().movdqu::<XMMRegister, Operand>(i.output_simd128_register(), {
                            rt::local!(v = Operand::construct(RBP, offset));
                            *v
                        });
                    }
                } else {
                    Assembler::movq::<Register, Operand>(&*self.masm(), i.output_register(0), {
                        rt::local!(v = Operand::construct(RBP, offset));
                        *v
                    });
                }
            }
            ArchOpcode::X64FSplat => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            self.masm().f16x8_splat(i.output_simd128_register(), i.input_double_register(0));
                        }
                        LaneSize::L32 => {
                            // f32x4_splat
                            self.masm().f32x4_splat(i.output_simd128_register(), i.input_double_register(0));
                        }
                        LaneSize::L64 => {
                            // F64X2Splat
                            let dst = i.output_simd128_register();
                            if instr.input_at_mut(0).is_fp_register() {
                                self.masm().movddup::<XMMRegister>(dst, i.input_double_register(0));
                            } else {
                                self.masm().movddup::<Operand>(dst, i.input_operand(0, 0));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L16 => {
                            // F16x16Splat
                            self.masm().vcvtps2ph_xmm_register(
                                i.output_double_register(0),
                                i.input_double_register(0),
                                0,
                            );
                            self.masm()
                                .vpbroadcastw::<XMMRegister>(i.output_simd256_register(), i.output_double_register(0));
                        }
                        LaneSize::L32 => {
                            // f32x8_splat
                            self.masm().f32x8_splat(i.output_simd256_register(), i.input_float_register(0));
                        }
                        LaneSize::L64 => {
                            // F64X4Splat
                            self.masm().f64x4_splat(i.output_simd256_register(), i.input_double_register(0));
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FExtractLane => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_extract_lane
                            self.masm().pextrw::<Register>(
                                SCRATCH_REGISTER,
                                i.input_simd128_register(0),
                                i.input_uint8(1),
                            );
                            self.masm().vmovd(i.output_float_register(0), SCRATCH_REGISTER);
                            self.masm().vcvtph2ps(i.output_float_register(0), i.output_float_register(0));
                        }
                        LaneSize::L32 => {
                            // f32x4_extract_lane
                            self.masm().f32x4_extract_lane(
                                i.output_float_register(0),
                                i.input_simd128_register(0),
                                i.input_uint8(1),
                            );
                        }
                        LaneSize::L64 => {
                            // F64X2ExtractLane
                            self.masm().f64x2_extract_lane(
                                i.output_double_register(0),
                                i.input_double_register(0),
                                i.input_uint8(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FReplaceLane => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_replace_lane
                            self.masm().vcvtps2ph_xmm_register(SCRATCH_DOUBLE_REG, i.input_double_register(2), 0);
                            self.masm().vmovd_register(SCRATCH_REGISTER, SCRATCH_DOUBLE_REG);
                            self.masm().vpinsrw(
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                SCRATCH_REGISTER,
                                i.input_int8(1) as u8,
                            );
                        }
                        LaneSize::L32 => {
                            // f32x4_replace_lane
                            // The insertps instruction uses imm8[5:4] to indicate the lane
                            // that needs to be replaced.
                            let select = ((i.input_int8(1) as u8) << 4) & 0x30;
                            if instr.input_at_mut(2).is_fp_register() {
                                self.masm().insertps::<XMMRegister>(
                                    i.output_simd128_register(),
                                    i.input_double_register(2),
                                    select,
                                );
                            } else {
                                self.masm().insertps::<Operand>(
                                    i.output_simd128_register(),
                                    i.input_operand(2, 0),
                                    select,
                                );
                            }
                        }
                        LaneSize::L64 => {
                            // F64X2ReplaceLane
                            self.masm().f64x2_replace_lane(
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                i.input_double_register(2),
                                i.input_int8(1) as u8,
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FSqrt => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    let dst = i.output_simd128_register();
                    let src = i.input_simd128_register(0);
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_sqrt
                            if use_avx10_1() {
                                self.masm().vsqrtph(dst, src);
                            } else {
                                self.masm().vcvtph2ps_ymm_register(SCRATCH_SIMD256_REG, src);
                                self.masm().vsqrtps_ymm_register(SCRATCH_SIMD256_REG, SCRATCH_SIMD256_REG);
                                self.masm().vcvtps2ph(dst, SCRATCH_SIMD256_REG, 0);
                            }
                        }
                        LaneSize::L32 => {
                            // f32x4_sqrt
                            self.masm().sqrtps(dst, src);
                        }
                        LaneSize::L64 => {
                            // f64x2_sqrt
                            self.masm().sqrtpd(dst, src);
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    let dst = i.output_simd256_register();
                    let src = i.input_simd256_register(0);
                    match lane_size {
                        LaneSize::L32 => {
                            // F32x8Sqrt
                            self.masm().vsqrtps_ymm_register(dst, src);
                        }
                        LaneSize::L64 => {
                            // F64x4Sqrt
                            self.masm().vsqrtpd_ymm_register(dst, src);
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FAdd => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_add
                            if use_avx10_1() {
                                self.masm().vaddph(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                let tmp1 = i.temp_simd256_register(0);
                                let tmp2 = i.temp_simd256_register(1);
                                self.masm().vcvtph2ps_ymm_register(tmp1, i.input_simd128_register(0));
                                self.masm().vcvtph2ps_ymm_register(tmp2, i.input_simd128_register(1));
                                self.masm().vaddps_ymm_register(tmp2, tmp1, tmp2);
                                self.masm().vcvtps2ph(i.output_simd128_register(), tmp2, 0);
                            }
                        }
                        LaneSize::L32 => {
                            // f32x4_add
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vaddps(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::addps(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L64 => {
                            // f64x2_add
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vaddpd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().addpd(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L32 => {
                            // F32x8Add
                            self.masm().vaddps_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L64 => {
                            // F64x4Add
                            self.masm().vaddpd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FSub => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_sub
                            if use_avx10_1() {
                                self.masm().vsubph(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                let tmp1 = i.temp_simd256_register(0);
                                let tmp2 = i.temp_simd256_register(1);
                                self.masm().vcvtph2ps_ymm_register(tmp1, i.input_simd128_register(0));
                                self.masm().vcvtph2ps_ymm_register(tmp2, i.input_simd128_register(1));
                                self.masm().vsubps_ymm_register(tmp2, tmp1, tmp2);
                                self.masm().vcvtps2ph(i.output_simd128_register(), tmp2, 0);
                            }
                        }
                        LaneSize::L32 => {
                            // f32x4_sub
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vsubps(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::subps(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L64 => {
                            // f64x2_sub
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vsubpd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::subpd(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L32 => {
                            // F32x8Sub
                            self.masm().vsubps_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L64 => {
                            // F64x4Sub
                            self.masm().vsubpd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FMul => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_mul
                            if use_avx10_1() {
                                self.masm().vmulph(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                let tmp1 = i.temp_simd256_register(0);
                                let tmp2 = i.temp_simd256_register(1);
                                self.masm().vcvtph2ps_ymm_register(tmp1, i.input_simd128_register(0));
                                self.masm().vcvtph2ps_ymm_register(tmp2, i.input_simd128_register(1));
                                self.masm().vmulps_ymm_register(tmp2, tmp1, tmp2);
                                self.masm().vcvtps2ph(i.output_simd128_register(), tmp2, 0);
                            }
                        }
                        LaneSize::L32 => {
                            // f32x4_mul
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vmulps(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().mulps(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L64 => {
                            // f64x2_mul
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vmulpd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().mulpd(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L64 => {
                            // F64x4Mul
                            self.masm().vmulpd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L32 => {
                            // F32x8Mul
                            self.masm().vmulps_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FDiv => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_div
                            if use_avx10_1() {
                                self.masm().vdivph(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                let tmp1 = i.temp_simd256_register(0);
                                let tmp2 = i.temp_simd256_register(1);
                                self.masm().vcvtph2ps_ymm_register(tmp1, i.input_simd128_register(0));
                                self.masm().vcvtph2ps_ymm_register(tmp2, i.input_simd128_register(1));
                                self.masm().vdivps_ymm_register(tmp2, tmp1, tmp2);
                                self.masm().vcvtps2ph(i.output_simd128_register(), tmp2, 0);
                            }
                        }
                        LaneSize::L32 => {
                            // f32x4_div
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vdivps(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().divps(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L64 => {
                            // f64x2_div
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vdivpd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().divpd(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L32 => {
                            // F32x8Div
                            self.masm().vdivps_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L64 => {
                            // F64x4Div
                            self.masm().vdivpd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FMin => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_min
                            // f16x8_min packs result in XMM register, but uses it as temporary
                            // YMM register during computation. Cast dst to YMM here.
                            let ydst = YMMRegister::from_code(i.output_simd128_register().code() as i32);
                            self.masm().f16x8_min(
                                ydst,
                                i.input_simd128_register(0),
                                i.input_simd128_register(1),
                                i.temp_simd256_register(0),
                                i.temp_simd256_register(1),
                            );
                        }
                        LaneSize::L32 => {
                            // f32x4_min
                            self.masm().f32x4_min(
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                i.input_simd128_register(1),
                                SCRATCH_DOUBLE_REG,
                            );
                        }
                        LaneSize::L64 => {
                            // f64x2_min
                            // Avoids a move in no-AVX case if dst = src0.
                            // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                            self.masm().f64x2_min(
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                i.input_simd128_register(1),
                                SCRATCH_DOUBLE_REG,
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L32 => {
                            // f32x8_min
                            self.masm().f32x8_min(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                                SCRATCH_SIMD256_REG,
                            );
                        }
                        LaneSize::L64 => {
                            // f64x4_min
                            // DCHECK_EQ(i.output_simd256_register(), i.input_simd256_register(0));
                            self.masm().f64x4_min(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                                SCRATCH_SIMD256_REG,
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FMax => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_max
                            // f16x8_max packs result in XMM dst register, but uses it as temp
                            // YMM register during computation. Cast dst to YMM here.
                            let ydst = YMMRegister::from_code(i.output_simd128_register().code() as i32);
                            self.masm().f16x8_max(
                                ydst,
                                i.input_simd128_register(0),
                                i.input_simd128_register(1),
                                i.temp_simd256_register(0),
                                i.temp_simd256_register(1),
                            );
                        }
                        LaneSize::L32 => {
                            // f32x4_max
                            self.masm().f32x4_max(
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                i.input_simd128_register(1),
                                SCRATCH_DOUBLE_REG,
                            );
                        }
                        LaneSize::L64 => {
                            // f64x2_max
                            // Avoids a move in no-AVX case if dst = src0.
                            // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                            self.masm().f64x2_max(
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                i.input_simd128_register(1),
                                SCRATCH_DOUBLE_REG,
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L32 => {
                            // f32x8_max
                            self.masm().f32x8_max(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                                SCRATCH_SIMD256_REG,
                            );
                        }
                        LaneSize::L64 => {
                            // f64x4_max
                            // DCHECK_EQ(i.output_simd256_register(), i.input_simd256_register(0));
                            self.masm().f64x4_max(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                                SCRATCH_SIMD256_REG,
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FEq => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_eq
                            let tmp1 = i.temp_simd256_register(0);
                            let tmp2 = i.temp_simd256_register(1);
                            self.masm().vcvtph2ps_ymm_register(tmp1, i.input_simd128_register(0));
                            self.masm().vcvtph2ps_ymm_register(tmp2, i.input_simd128_register(1));
                            self.masm().vcmpeqps_ymm_register(tmp2, tmp1, tmp2);
                            self.masm().vextractf128(tmp1.base, tmp2, 1);
                            self.masm().vpackssdw(i.output_simd128_register(), tmp2.base, tmp1.base);
                        }
                        LaneSize::L32 => {
                            // f32x4_eq
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vcmpeqps(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().cmpeqps(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L64 => {
                            // f64x2_eq
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vcmpeqpd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().cmpeqpd(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L32 => {
                            // F32x8Eq
                            self.masm().vcmpeqps_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L64 => {
                            // F64x4Eq
                            self.masm().vcmpeqpd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FNe => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_ne
                            let tmp1 = i.temp_simd256_register(0);
                            let tmp2 = i.temp_simd256_register(1);
                            self.masm().vcvtph2ps_ymm_register(tmp1, i.input_simd128_register(0));
                            self.masm().vcvtph2ps_ymm_register(tmp2, i.input_simd128_register(1));
                            self.masm().vcmpneqps_ymm_register(tmp2, tmp1, tmp2);
                            self.masm().vextractf128(tmp1.base, tmp2, 1);
                            self.masm().vpackssdw(i.output_simd128_register(), tmp2.base, tmp1.base);
                        }
                        LaneSize::L32 => {
                            // f32x4_ne
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vcmpneqps(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().cmpneqps(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L64 => {
                            // f64x2_ne
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vcmpneqpd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().cmpneqpd(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L32 => {
                            // F32x8Ne
                            self.masm().vcmpneqps_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L64 => {
                            // F64x4Ne
                            self.masm().vcmpneqpd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FLt => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_lt
                            let tmp1 = i.temp_simd256_register(0);
                            let tmp2 = i.temp_simd256_register(1);
                            self.masm().vcvtph2ps_ymm_register(tmp1, i.input_simd128_register(0));
                            self.masm().vcvtph2ps_ymm_register(tmp2, i.input_simd128_register(1));
                            self.masm().vcmpltps_ymm_register(tmp2, tmp1, tmp2);
                            self.masm().vextractf128(tmp1.base, tmp2, 1);
                            self.masm().vpackssdw(i.output_simd128_register(), tmp2.base, tmp1.base);
                        }
                        LaneSize::L32 => {
                            // f32x4_lt
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vcmpltps(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().cmpltps(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L64 => {
                            // f64x2_lt
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vcmpltpd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().cmpltpd(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L32 => {
                            // F32x8Lt
                            self.masm().vcmpltps_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L64 => {
                            // F64x8Lt
                            self.masm().vcmpltpd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64FLe => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // f16x8_le
                            let tmp1 = i.temp_simd256_register(0);
                            let tmp2 = i.temp_simd256_register(1);
                            self.masm().vcvtph2ps_ymm_register(tmp1, i.input_simd128_register(0));
                            self.masm().vcvtph2ps_ymm_register(tmp2, i.input_simd128_register(1));
                            self.masm().vcmpleps_ymm_register(tmp2, tmp1, tmp2);
                            self.masm().vextractf128(tmp1.base, tmp2, 1);
                            self.masm().vpackssdw(i.output_simd128_register(), tmp2.base, tmp1.base);
                        }
                        LaneSize::L32 => {
                            // f32x4_le
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vcmpleps(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::cmpleps(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L64 => {
                            // f64x2_le
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vcmplepd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().cmplepd(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L32 => {
                            // F32x8Le
                            self.masm().vcmpleps_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L64 => {
                            // F64x4Le
                            self.masm().vcmplepd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64F64x2Qfma => {
                self.masm().f64x2_qfma(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    i.input_simd128_register(2),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64F64x2Qfms => {
                self.masm().f64x2_qfms(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    i.input_simd128_register(2),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64F64x4Qfma => {
                self.masm().f64x4_qfma(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    i.input_simd256_register(1),
                    i.input_simd256_register(2),
                    SCRATCH_SIMD256_REG,
                );
            }
            ArchOpcode::X64F64x4Qfms => {
                self.masm().f64x4_qfms(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    i.input_simd256_register(1),
                    i.input_simd256_register(2),
                    SCRATCH_SIMD256_REG,
                );
            }
            ArchOpcode::X64F64x2ConvertLowI32x4S => {
                self.masm().cvtdq2pd(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64F64x2ConvertLowI32x4U => {
                self.masm().f64x2_convert_low_i32x4_u(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_REGISTER,
                );
            }
            ArchOpcode::X64F64x2PromoteLowF32x4 => {
                if has_addressing_mode(instr) {
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().cvtps2pd::<Operand>(i.output_simd128_register(), i.memory_operand_usize(0));
                } else {
                    self.masm().cvtps2pd::<XMMRegister>(i.output_simd128_register(), i.input_simd128_register(0));
                }
            }
            ArchOpcode::X64F32x4DemoteF64x2Zero => {
                self.masm().cvtpd2ps(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I32x4TruncSatF64x2SZero => {
                self.masm().i32x4_trunc_sat_f64x2_s_zero(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_DOUBLE_REG,
                    SCRATCH_REGISTER,
                );
            }
            ArchOpcode::X64I32x4TruncSatF64x2UZero => {
                self.masm().i32x4_trunc_sat_f64x2_u_zero(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_DOUBLE_REG,
                    SCRATCH_REGISTER,
                );
            }
            ArchOpcode::X64F32x4SConvertI32x4 => {
                self.masm().cvtdq2ps(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64F32x8SConvertI32x8 => {
                self.masm().vcvtdq2ps_ymm_register(i.output_simd256_register(), i.input_simd256_register(0));
            }
            ArchOpcode::X64I16x8SConvertF16x8 => {
                let ydst = YMMRegister::from_code(i.output_simd128_register().code() as i32);
                self.masm().i16x8_s_convert_f16x8(
                    ydst,
                    i.input_simd128_register(0),
                    SCRATCH_SIMD256_REG,
                    SCRATCH_REGISTER,
                );
            }
            ArchOpcode::X64I16x8UConvertF16x8 => {
                let ydst = YMMRegister::from_code(i.output_simd128_register().code() as i32);
                self.masm().i16x8_trunc_f16x8_u(ydst, i.input_simd128_register(0), SCRATCH_SIMD256_REG);
            }
            ArchOpcode::X64F16x8SConvertI16x8 => {
                self.masm().f16x8_s_convert_i16x8(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_SIMD256_REG,
                );
            }
            ArchOpcode::X64F16x8UConvertI16x8 => {
                self.masm().f16x8_u_convert_i16x8(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_SIMD256_REG,
                );
            }
            ArchOpcode::X64F16x8DemoteF32x4Zero => {
                self.masm().vcvtps2ph_xmm_register(i.output_simd128_register(), i.input_simd128_register(0), 0);
            }
            ArchOpcode::X64F16x8DemoteF64x2Zero => {
                let mut tmp = i.temp_register(0);
                let ftmp = i.temp_simd128_register(1);
                let ftmp2 = i.temp_simd128_register(2);
                let dst = i.output_simd128_register();
                let src = i.input_simd128_register(0);
                self.masm().f64x2_extract_lane(ftmp, src, 1);
                // Cvtpd2ph requires dst and src to not overlap.
                self.masm().cvtpd2ph(ftmp2, ftmp, tmp);
                self.masm().cvtpd2ph(dst, src, tmp);
                self.masm().vmovd_register(tmp, ftmp2);
                self.masm().vpinsrw(dst, dst, tmp, 1);
                // Set ftmp to 0.
                Assembler::pxor(&*self.masm(), ftmp, ftmp);
                // Reset all unaffected lanes.
                self.masm().f64x2_replace_lane(dst, dst, ftmp, 1);
                self.masm().vinsertps(dst, dst, ftmp, (1 << 4) & 0x30);
            }
            ArchOpcode::X64F32x4PromoteLowF16x8 => {
                self.masm().vcvtph2ps(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64F32x4UConvertI32x4 => {
                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                // DCHECK_NE(i.output_simd128_register(), SCRATCH_DOUBLE_REG);
                let dst = i.output_simd128_register();
                self.masm().pxor(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG); // zeros
                self.masm().pblendw::<XMMRegister>(SCRATCH_DOUBLE_REG, dst, 0x55); // get lo 16 bits
                self.masm().psubd(dst, SCRATCH_DOUBLE_REG); // get hi 16 bits
                self.masm().cvtdq2ps(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG); // convert lo exactly
                self.masm().psrld(dst, 1); // divide by 2 to get in unsigned range
                self.masm().cvtdq2ps(dst, dst); // convert hi exactly
                self.masm().addps(dst, dst); // double hi, exactly
                self.masm().addps(dst, SCRATCH_DOUBLE_REG); // add hi and lo, may round.
            }
            ArchOpcode::X64F32x8UConvertI32x8 => {
                // DCHECK_EQ(i.output_simd256_register(), i.input_simd256_register(0));
                // DCHECK_NE(i.output_simd256_register(), SCRATCH_SIMD256_REG);
                let dst = i.output_simd256_register();
                self.masm().vpxor_ymm_register(SCRATCH_SIMD256_REG, SCRATCH_SIMD256_REG, SCRATCH_SIMD256_REG); // zeros
                self.masm().vpblendw_ymm_register(SCRATCH_SIMD256_REG, SCRATCH_SIMD256_REG, dst, 0x55); // get lo 16 bits
                self.masm().vpsubd_ymm_register(dst, dst, SCRATCH_SIMD256_REG); // get hi 16 bits
                self.masm().vcvtdq2ps_ymm_register(SCRATCH_SIMD256_REG, SCRATCH_SIMD256_REG); // convert lo exactly
                self.masm().vpsrld_ymm_register_u8(dst, dst, 1); // divide by 2 to get in unsigned range
                self.masm().vcvtdq2ps_ymm_register(dst, dst); // convert hi
                self.masm().vaddps_ymm_register(dst, dst, dst); // double hi
                self.masm().vaddps_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
            }
            ArchOpcode::X64F32x4Qfma => {
                self.masm().f32x4_qfma(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    i.input_simd128_register(2),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64F32x4Qfms => {
                self.masm().f32x4_qfms(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    i.input_simd128_register(2),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64F32x8Qfma => {
                self.masm().f32x8_qfma(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    i.input_simd256_register(1),
                    i.input_simd256_register(2),
                    SCRATCH_SIMD256_REG,
                );
            }
            ArchOpcode::X64F32x8Qfms => {
                self.masm().f32x8_qfms(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    i.input_simd256_register(1),
                    i.input_simd256_register(2),
                    SCRATCH_SIMD256_REG,
                );
            }
            ArchOpcode::X64F16x8Qfma => 'switch: {
                if use_avx10_1() {
                    // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                    if instr.input_at_mut(2).is_simd128_register() {
                        self.masm().vfmadd213ph(
                            i.output_simd128_register(),
                            i.input_simd128_register(1),
                            i.input_simd128_register(2),
                        );
                    } else {
                        self.masm().vfmadd213ph_operand(
                            i.output_simd128_register(),
                            i.input_simd128_register(1),
                            i.input_operand(2, 0),
                        );
                    }
                    break 'switch;
                }
                let ydst = YMMRegister::from_code(i.output_simd128_register().code() as i32);
                self.masm().f16x8_qfma(
                    ydst,
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    i.input_simd128_register(2),
                    i.temp_simd256_register(0),
                    i.temp_simd256_register(1),
                );
            }
            ArchOpcode::X64F16x8Qfms => 'switch: {
                if use_avx10_1() {
                    // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                    if instr.input_at_mut(2).is_simd128_register() {
                        self.masm().vfnmadd213ph(
                            i.output_simd128_register(),
                            i.input_simd128_register(1),
                            i.input_simd128_register(2),
                        );
                    } else {
                        self.masm().vfnmadd213ph_operand(
                            i.output_simd128_register(),
                            i.input_simd128_register(1),
                            i.input_operand(2, 0),
                        );
                    }
                    break 'switch;
                }
                let ydst = YMMRegister::from_code(i.output_simd128_register().code() as i32);
                self.masm().f16x8_qfms(
                    ydst,
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    i.input_simd128_register(2),
                    i.temp_simd256_register(0),
                    i.temp_simd256_register(1),
                );
            }
            ArchOpcode::X64Minps => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    if CpuFeatures::is_supported(CpuFeature::AVX) {
                        self.masm().vminps(
                            i.output_simd128_register(),
                            i.input_simd128_register(0),
                            i.input_simd128_register(1),
                        );
                    } else {
                        // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                        self.masm().minps(i.output_simd128_register(), i.input_simd128_register(1));
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    self.masm().vminps_ymm_register(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                    );
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64Maxps => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    if CpuFeatures::is_supported(CpuFeature::AVX) {
                        self.masm().vmaxps(
                            i.output_simd128_register(),
                            i.input_simd128_register(0),
                            i.input_simd128_register(1),
                        );
                    } else {
                        // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                        self.masm().maxps(i.output_simd128_register(), i.input_simd128_register(1));
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    self.masm().vmaxps_ymm_register(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                    );
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64Minph => {
                rt::dcheck!(matches!(VectorLengthField::decode(opcode), VectorLength::V128));
                if use_avx10_1() {
                    self.masm().vminph(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                    );
                } else {
                    let tmp1 = i.temp_simd256_register(0);
                    let tmp2 = i.temp_simd256_register(1);
                    self.masm().vcvtph2ps_ymm_register(tmp1, i.input_simd128_register(0));
                    self.masm().vcvtph2ps_ymm_register(tmp2, i.input_simd128_register(1));
                    self.masm().vminps_ymm_register(tmp2, tmp1, tmp2);
                    self.masm().vcvtps2ph(i.output_simd128_register(), tmp2, 0);
                }
            }
            ArchOpcode::X64Maxph => {
                rt::dcheck!(matches!(VectorLengthField::decode(opcode), VectorLength::V128));
                if use_avx10_1() {
                    self.masm().vmaxph(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                    );
                } else {
                    let tmp1 = i.temp_simd256_register(0);
                    let tmp2 = i.temp_simd256_register(1);
                    self.masm().vcvtph2ps_ymm_register(tmp1, i.input_simd128_register(0));
                    self.masm().vcvtph2ps_ymm_register(tmp2, i.input_simd128_register(1));
                    self.masm().vmaxps_ymm_register(tmp2, tmp1, tmp2);
                    self.masm().vcvtps2ph(i.output_simd128_register(), tmp2, 0);
                }
            }
            ArchOpcode::X64F32x8Pmin => {
                let dst = i.output_simd256_register();
                self.masm().vminps_ymm_register(dst, i.input_simd256_register(0), i.input_simd256_register(1));
            }
            ArchOpcode::X64F32x8Pmax => {
                let dst = i.output_simd256_register();
                self.masm().vmaxps_ymm_register(dst, i.input_simd256_register(0), i.input_simd256_register(1));
            }
            ArchOpcode::X64F64x4Pmin => {
                let dst = i.output_simd256_register();
                self.masm().vminpd_ymm_register(dst, i.input_simd256_register(0), i.input_simd256_register(1));
            }
            ArchOpcode::X64F64x4Pmax => {
                let dst = i.output_simd256_register();
                self.masm().vmaxpd_ymm_register(dst, i.input_simd256_register(0), i.input_simd256_register(1));
            }
            ArchOpcode::X64F32x4Round => {
                let mode = RoundingMode::from_raw(<BitField<i32, 23, 9>>::decode::<
                    { <BitField<i32, 23, 9>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_23 },
                >(instr.opcode()) as u32);
                self.masm().roundps(i.output_simd128_register(), i.input_simd128_register(0), mode);
            }
            ArchOpcode::X64F32x8Round => {
                let mode = RoundingMode::from_raw(<BitField<i32, 23, 9>>::decode::<
                    { <BitField<i32, 23, 9>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_23 },
                >(instr.opcode()) as u32);
                self.masm().vroundps_ymm_register(i.output_simd256_register(), i.input_simd256_register(0), mode);
            }
            ArchOpcode::X64F16x8Round => 'switch: {
                let mode = RoundingMode::from_raw(<BitField<i32, 23, 9>>::decode::<
                    { <BitField<i32, 23, 9>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_23 },
                >(instr.opcode()) as u32);
                if use_avx10_1() {
                    self.masm().vrndscaleph(i.output_simd128_register(), i.input_simd128_register(0), mode);
                    break 'switch;
                }
                self.masm().vcvtph2ps_ymm_register(SCRATCH_SIMD256_REG, i.input_simd128_register(0));
                self.masm().vroundps_ymm_register(SCRATCH_SIMD256_REG, SCRATCH_SIMD256_REG, mode);
                self.masm().vcvtps2ph(i.output_simd128_register(), SCRATCH_SIMD256_REG, 0);
            }
            ArchOpcode::X64F64x2Round => {
                let mode = RoundingMode::from_raw(<BitField<i32, 23, 9>>::decode::<
                    { <BitField<i32, 23, 9>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_23 },
                >(instr.opcode()) as u32);
                self.masm().roundpd(i.output_simd128_register(), i.input_simd128_register(0), mode);
            }
            ArchOpcode::X64Minpd => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    if CpuFeatures::is_supported(CpuFeature::AVX) {
                        self.masm().vminpd(
                            i.output_simd128_register(),
                            i.input_simd128_register(0),
                            i.input_simd128_register(1),
                        );
                    } else {
                        // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                        self.masm().minpd(i.output_simd128_register(), i.input_simd128_register(1));
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    self.masm().vminpd_ymm_register(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                    );
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64Maxpd => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    if CpuFeatures::is_supported(CpuFeature::AVX) {
                        self.masm().vmaxpd(
                            i.output_simd128_register(),
                            i.input_simd128_register(0),
                            i.input_simd128_register(1),
                        );
                    } else {
                        // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                        self.masm().maxpd(i.output_simd128_register(), i.input_simd128_register(1));
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    self.masm().vmaxpd_ymm_register(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                    );
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64ISplat => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x16Splat
                            let dst = i.output_simd128_register();
                            if has_register_input(instr, 0) {
                                self.masm().i8x16_splat(dst, i.input_register(0), SCRATCH_DOUBLE_REG);
                            } else {
                                self.masm().i8x16_splat_operand(dst, i.input_operand(0, 0), SCRATCH_DOUBLE_REG);
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_splat
                            let dst = i.output_simd128_register();
                            if has_register_input(instr, 0) {
                                self.masm().i16x8_splat(dst, i.input_register(0));
                            } else {
                                self.masm().i16x8_splat_operand(dst, i.input_operand(0, 0));
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_splat
                            let dst = i.output_simd128_register();
                            if has_register_input(instr, 0) {
                                self.masm().movd::<XMMRegister, Register>(dst, i.input_register(0));
                            } else {
                                // TODO(v8:9198): Pshufd can load from aligned memory once
                                // supported.
                                self.masm().movd::<XMMRegister, Operand>(dst, i.input_operand(0, 0));
                            }
                            self.masm().pshufd(dst, dst, 0);
                        }
                        LaneSize::L64 => {
                            // I64X2Splat
                            let dst = i.output_simd128_register();
                            if has_register_input(instr, 0) {
                                self.masm().movq(dst, i.input_register(0));
                                self.masm().movddup::<XMMRegister>(dst, dst);
                            } else {
                                self.masm().movddup::<Operand>(dst, i.input_operand(0, 0));
                            }
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x32_splat
                            let dst = i.output_simd256_register();
                            if has_register_input(instr, 0) {
                                self.masm().i8x32_splat_register(dst, i.input_register(0));
                            } else {
                                self.masm().i8x32_splat(dst, i.input_operand(0, 0));
                            }
                        }
                        LaneSize::L16 => {
                            // i16x16_splat
                            let dst = i.output_simd256_register();
                            if has_register_input(instr, 0) {
                                self.masm().i16x16_splat_register(dst, i.input_register(0));
                            } else {
                                self.masm().i16x16_splat(dst, i.input_operand(0, 0));
                            }
                        }
                        LaneSize::L32 => {
                            // i32x8_splat
                            let dst = i.output_simd256_register();
                            if has_register_input(instr, 0) {
                                self.masm().i32x8_splat_register(dst, i.input_register(0));
                            } else {
                                self.masm().i32x8_splat(dst, i.input_operand(0, 0));
                            }
                        }
                        LaneSize::L64 => {
                            // I64X4Splat
                            let dst = i.output_simd256_register();
                            if has_register_input(instr, 0) {
                                self.masm().i64x4_splat_register(dst, i.input_register(0));
                            } else {
                                self.masm().i64x4_splat(dst, i.input_operand(0, 0));
                            }
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IExtractLane => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L32 => {
                            // i32x4_extract_lane
                            self.masm().pextrd(
                                i.output_register(0),
                                i.input_simd128_register(0),
                                i.input_int8(1) as u8,
                            );
                        }
                        LaneSize::L64 => {
                            // I64X2ExtractLane
                            self.masm().pextrq(i.output_register(0), i.input_simd128_register(0), i.input_int8(1));
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IAbs => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    let dst = i.output_simd128_register();
                    let src = i.input_simd128_register(0);
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_abs
                            self.masm().pabsb(dst, src);
                        }
                        LaneSize::L16 => {
                            // i16x8_abs
                            self.masm().pabsw(dst, src);
                        }
                        LaneSize::L32 => {
                            // i32x4_abs
                            self.masm().pabsd(dst, src);
                        }
                        LaneSize::L64 => {
                            // i64x2_abs
                            self.masm().i64x2_abs(dst, src, SCRATCH_DOUBLE_REG);
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    let dst = i.output_simd256_register();
                    let src = i.input_simd256_register(0);
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32Abs
                            self.masm().vpabsb_ymm_register(dst, src);
                        }
                        LaneSize::L16 => {
                            // I16x16Abs
                            self.masm().vpabsw_ymm_register(dst, src);
                        }
                        LaneSize::L32 => {
                            // I32x8Abs
                            self.masm().vpabsd_ymm_register(dst, src);
                        }
                        LaneSize::L64 => {
                            // I64x4Abs
                            unimplemented!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64INeg => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    let dst = i.output_simd128_register();
                    let src = i.input_simd128_register(0);
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_neg
                            if dst.eq(src.base) {
                                self.masm().pcmpeqd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().psignb(dst, SCRATCH_DOUBLE_REG);
                            } else {
                                self.masm().pxor(dst, dst);
                                self.masm().psubb(dst, src);
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_neg
                            if dst.eq(src.base) {
                                self.masm().pcmpeqd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().psignw(dst, SCRATCH_DOUBLE_REG);
                            } else {
                                self.masm().pxor(dst, dst);
                                self.masm().psubw(dst, src);
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_neg
                            if dst.eq(src.base) {
                                self.masm().pcmpeqd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().psignd(dst, SCRATCH_DOUBLE_REG);
                            } else {
                                self.masm().pxor(dst, dst);
                                self.masm().psubd(dst, src);
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_neg
                            self.masm().i64x2_neg(dst, src, SCRATCH_DOUBLE_REG);
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    let dst = i.output_simd256_register();
                    let src = i.input_simd256_register(0);
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32Neg
                            if dst.eq(src.base.base) {
                                self.masm().vpcmpeqd_ymm_register(
                                    SCRATCH_SIMD256_REG,
                                    SCRATCH_SIMD256_REG,
                                    SCRATCH_SIMD256_REG,
                                );
                                self.masm().vpsignb_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                            } else {
                                self.masm().vpxor_ymm_register(dst, dst, dst);
                                self.masm().vpsubb_ymm_register(dst, dst, src);
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_neg
                            if dst.eq(src.base.base) {
                                self.masm().vpcmpeqd_ymm_register(
                                    SCRATCH_SIMD256_REG,
                                    SCRATCH_SIMD256_REG,
                                    SCRATCH_SIMD256_REG,
                                );
                                self.masm().vpsignw_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                            } else {
                                self.masm().vpxor_ymm_register(dst, dst, dst);
                                self.masm().vpsubw_ymm_register(dst, dst, src);
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_neg
                            if dst.eq(src.base.base) {
                                self.masm().vpcmpeqd_ymm_register(
                                    SCRATCH_SIMD256_REG,
                                    SCRATCH_SIMD256_REG,
                                    SCRATCH_SIMD256_REG,
                                );
                                self.masm().vpsignd_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                            } else {
                                self.masm().vpxor_ymm_register(dst, dst, dst);
                                self.masm().vpsubd_ymm_register(dst, dst, src);
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_neg
                            unimplemented!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IBitMask => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x16BitMask
                            self.masm().pmovmskb(i.output_register(0), i.input_simd128_register(0));
                        }
                        LaneSize::L16 => {
                            // i16x8_bit_mask
                            let dst = i.output_register(0);
                            self.masm().packsswb(SCRATCH_DOUBLE_REG, i.input_simd128_register(0));
                            self.masm().pmovmskb(dst, SCRATCH_DOUBLE_REG);
                            self.masm().shrq_register(dst, Immediate::new(8));
                        }
                        LaneSize::L32 => {
                            // I632x4BitMask
                            self.masm().movmskps(i.output_register(0), i.input_simd128_register(0));
                        }
                        LaneSize::L64 => {
                            // i64x2_bit_mask
                            self.masm().movmskpd(i.output_register(0), i.input_simd128_register(0));
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IShl => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_shl
                            let dst = i.output_simd128_register();
                            let src = i.input_simd128_register(0);
                            // DCHECK_IMPLIES(!CpuFeatures::is_supported(AVX), dst == src);
                            if has_immediate_input(instr, 1) {
                                self.masm().i8x16_shl(dst, src, i.input_int3(1), SCRATCH_REGISTER, SCRATCH_DOUBLE_REG);
                            } else {
                                self.masm().i8x16_shl_register(
                                    dst,
                                    src,
                                    i.input_register(1),
                                    SCRATCH_REGISTER,
                                    SCRATCH_DOUBLE_REG,
                                    i.temp_simd128_register(0),
                                );
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_shl
                            // Take shift value modulo 2^4.
                            let dst = i.output_simd128_register();
                            if has_immediate_input(instr, 1) {
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsllw_u8(dst, i.input_simd128_register(0), i.input_int4(1));
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psllw_u8(&*self.masm(), dst, i.input_int4(1));
                                }
                            } else {
                                let mask: i32 = (1 << 4) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsllw(dst, i.input_simd128_register(0), SCRATCH_DOUBLE_REG);
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psllw(&*self.masm(), dst, SCRATCH_DOUBLE_REG);
                                }
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_shl
                            // Take shift value modulo 2^5.
                            let dst = i.output_simd128_register();
                            if has_immediate_input(instr, 1) {
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpslld_u8(dst, i.input_simd128_register(0), i.input_int5(1));
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::pslld_u8(&*self.masm(), dst, i.input_int5(1));
                                }
                            } else {
                                let mask: i32 = (1 << 5) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpslld(dst, i.input_simd128_register(0), SCRATCH_DOUBLE_REG);
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::pslld(&*self.masm(), dst, SCRATCH_DOUBLE_REG);
                                }
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_shl
                            // Take shift value modulo 2^6.
                            let dst = i.output_simd128_register();
                            if has_immediate_input(instr, 1) {
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsllq_u8(dst, i.input_simd128_register(0), i.input_int6(1));
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psllq_u8(&*self.masm(), dst, i.input_int6(1));
                                }
                            } else {
                                let mask: i32 = (1 << 6) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsllq(dst, i.input_simd128_register(0), SCRATCH_DOUBLE_REG);
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psllq(&*self.masm(), dst, SCRATCH_DOUBLE_REG);
                                }
                            }
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32Shl
                            unimplemented!();
                        }
                        LaneSize::L16 => {
                            // I16x16Shl
                            // Take shift value modulo 2^4.
                            let src = i.input_simd256_register(0);
                            let dst = i.output_simd256_register();
                            if has_immediate_input(instr, 1) {
                                self.masm().vpsllw_ymm_register_u8(dst, src, i.input_int4(1));
                            } else {
                                let mask: i32 = (1 << 4) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                self.masm().vpsllw_ymm_register(dst, src, SCRATCH_DOUBLE_REG);
                            }
                        }
                        LaneSize::L32 => {
                            // I32x8Shl
                            // Take shift value modulo 2^5.
                            let src = i.input_simd256_register(0);
                            let dst = i.output_simd256_register();
                            if has_immediate_input(instr, 1) {
                                self.masm().vpslld_ymm_register_u8(dst, src, i.input_int5(1));
                            } else {
                                let mask: i32 = (1 << 5) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                self.masm().vpslld_ymm_register(dst, src, SCRATCH_DOUBLE_REG);
                            }
                        }
                        LaneSize::L64 => {
                            // I64x4Shl
                            // Take shift value modulo 2^6.
                            let src = i.input_simd256_register(0);
                            let dst = i.output_simd256_register();
                            if has_immediate_input(instr, 1) {
                                self.masm().vpsllq_ymm_register_u8(dst, src, i.input_int6(1));
                            } else {
                                let mask: i32 = (1 << 6) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                self.masm().vpsllq_ymm_register(dst, src, SCRATCH_DOUBLE_REG);
                            }
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IShrS => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_shr_s
                            let dst = i.output_simd128_register();
                            let src = i.input_simd128_register(0);
                            // DCHECK_IMPLIES(!CpuFeatures::is_supported(AVX), dst == src);
                            if has_immediate_input(instr, 1) {
                                self.masm().i8x16_shr_s(dst, src, i.input_int3(1), SCRATCH_DOUBLE_REG);
                            } else {
                                self.masm().i8x16_shr_s_register(
                                    dst,
                                    src,
                                    i.input_register(1),
                                    SCRATCH_REGISTER,
                                    SCRATCH_DOUBLE_REG,
                                    i.temp_simd128_register(0),
                                );
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_shr_s
                            // Take shift value modulo 2^4.
                            let dst = i.output_simd128_register();
                            if has_immediate_input(instr, 1) {
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsraw_u8(dst, i.input_simd128_register(0), i.input_int4(1));
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psraw_u8(&*self.masm(), dst, i.input_int4(1));
                                }
                            } else {
                                let mask: i32 = (1 << 4) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsraw(dst, i.input_simd128_register(0), SCRATCH_DOUBLE_REG);
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psraw(&*self.masm(), dst, SCRATCH_DOUBLE_REG);
                                }
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_shr_s
                            // Take shift value modulo 2^5.
                            let dst = i.output_simd128_register();
                            if has_immediate_input(instr, 1) {
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsrad_u8(dst, i.input_simd128_register(0), i.input_int5(1));
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psrad_u8(&*self.masm(), dst, i.input_int5(1));
                                }
                            } else {
                                let mask: i32 = (1 << 5) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsrad(dst, i.input_simd128_register(0), SCRATCH_DOUBLE_REG);
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psrad(&*self.masm(), dst, SCRATCH_DOUBLE_REG);
                                }
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_shr_s
                            let dst = i.output_simd128_register();
                            let src = i.input_simd128_register(0);
                            if has_immediate_input(instr, 1) {
                                self.masm().i64x2_shr_s(dst, src, i.input_int6(1), SCRATCH_DOUBLE_REG);
                            } else {
                                let temp: XMMRegister = if use_avx10_1() {
                                    RegisterBase::<XMMRegister>::no_reg()
                                } else {
                                    i.temp_simd128_register(0)
                                };
                                self.masm().i64x2_shr_s_register(
                                    dst,
                                    src,
                                    i.input_register(1),
                                    temp,
                                    SCRATCH_DOUBLE_REG,
                                    SCRATCH_REGISTER,
                                );
                            }
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32ShrS
                            unimplemented!();
                        }
                        LaneSize::L16 => {
                            // i16x8_shr_s
                            // Take shift value modulo 2^4.
                            let src = i.input_simd256_register(0);
                            let dst = i.output_simd256_register();
                            if has_immediate_input(instr, 1) {
                                self.masm().vpsraw_ymm_register_u8(dst, src, i.input_int4(1));
                            } else {
                                let mask: i32 = (1 << 4) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                self.masm().vpsraw_ymm_register(dst, src, SCRATCH_DOUBLE_REG);
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_shr_s
                            // Take shift value modulo 2^5.
                            let src = i.input_simd256_register(0);
                            let dst = i.output_simd256_register();
                            if has_immediate_input(instr, 1) {
                                self.masm().vpsrad_ymm_register_u8(dst, src, i.input_int5(1));
                            } else {
                                let mask: i32 = (1 << 5) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                self.masm().vpsrad_ymm_register(dst, src, SCRATCH_DOUBLE_REG);
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_shr_s
                            unimplemented!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IAdd => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_add
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpaddb(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().paddb(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_add
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpaddw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().paddw(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_add
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpaddd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::paddd(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_add
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpaddq(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().paddq(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L64 => {
                            // I64x4Add
                            self.masm().vpaddq_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L32 => {
                            // I32x8Add
                            self.masm().vpaddd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16Add
                            self.masm().vpaddw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L8 => {
                            // I8x32Add
                            self.masm().vpaddb_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64ISub => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_sub
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpsubb(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::psubb(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_sub
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpsubw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::psubw(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_sub
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpsubd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::psubd(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_sub
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpsubq(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::psubq(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L64 => {
                            // I64x4Sub
                            self.masm().vpsubq_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L32 => {
                            // I32x8Sub
                            self.masm().vpsubd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16Sub
                            self.masm().vpsubw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L8 => {
                            // I8x32Sub
                            self.masm().vpsubb_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IMul => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L16 => {
                            // i16x8_mul
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpmullw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pmullw(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_mul
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpmulld(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().pmulld(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_mul
                            let temp: XMMRegister = if use_avx10_1() {
                                RegisterBase::<XMMRegister>::no_reg()
                            } else {
                                i.temp_simd128_register(0)
                            };
                            self.masm().i64x2_mul(
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                i.input_simd128_register(1),
                                temp,
                                SCRATCH_DOUBLE_REG,
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L16 => {
                            // I16x16Mul
                            self.masm().vpmullw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L32 => {
                            // I32x8Mul
                            self.masm().vpmulld_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L64 => {
                            // i64x4_mul
                            let temp: YMMRegister =
                                if use_avx10_1() { YMMRegister::no_reg() } else { i.temp_simd256_register(0) };
                            self.masm().i64x4_mul(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                                temp,
                                SCRATCH_SIMD256_REG,
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IEq => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x16Eq
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpcmpeqb(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pcmpeqb(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_eq
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpcmpeqw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pcmpeqw(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_eq
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpcmpeqd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pcmpeqd(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_eq
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpcmpeqq(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pcmpeqq(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32Eq
                            self.masm().vpcmpeqb_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16Eq
                            self.masm().vpcmpeqw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L32 => {
                            // I32x8Eq
                            self.masm().vpcmpeqd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L64 => {
                            // I64x4Eq
                            self.masm().vpcmpeqq_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64INe => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            let dst = i.output_simd128_register();
                            self.masm().pcmpeqb(dst, i.input_simd128_register(1));
                            self.masm().pcmpeqb(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                            self.masm().pxor(dst, SCRATCH_DOUBLE_REG);
                        }
                        LaneSize::L16 => {
                            // i16x8_ne
                            let dst = i.output_simd128_register();
                            self.masm().pcmpeqw(dst, i.input_simd128_register(1));
                            self.masm().pcmpeqw(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                            self.masm().pxor(dst, SCRATCH_DOUBLE_REG);
                        }
                        LaneSize::L32 => {
                            // i32x4_ne
                            self.masm().pcmpeqd(i.output_simd128_register(), i.input_simd128_register(1));
                            self.masm().pcmpeqd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                            self.masm().pxor(i.output_simd128_register(), SCRATCH_DOUBLE_REG);
                        }
                        LaneSize::L64 => {
                            // i64x2_ne
                            // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                            self.masm().pcmpeqq(i.output_simd128_register(), i.input_simd128_register(1));
                            self.masm().pcmpeqq(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                            self.masm().pxor(i.output_simd128_register(), SCRATCH_DOUBLE_REG);
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    // DCHECK_EQ(i.output_simd256_register(), i.input_simd256_register(0));
                    let dst = i.output_simd256_register();
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32Ne
                            self.masm().vpcmpeqb_ymm_register(dst, dst, i.input_simd256_register(1));
                            self.masm().vpcmpeqb_ymm_register(
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                            );
                            self.masm().vpxor_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                        }
                        LaneSize::L16 => {
                            // I16x16Ne
                            self.masm().vpcmpeqw_ymm_register(dst, dst, i.input_simd256_register(1));
                            self.masm().vpcmpeqw_ymm_register(
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                            );
                            self.masm().vpxor_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                        }
                        LaneSize::L32 => {
                            // I32x8Ne
                            self.masm().vpcmpeqd_ymm_register(dst, dst, i.input_simd256_register(1));
                            self.masm().vpcmpeqd_ymm_register(
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                            );
                            self.masm().vpxor_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                        }
                        LaneSize::L64 => {
                            // I64x4Ne
                            self.masm().vpcmpeqq_ymm_register(dst, dst, i.input_simd256_register(1));
                            self.masm().vpcmpeqq_ymm_register(
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                            );
                            self.masm().vpxor_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IGtS => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_gt_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpcmpgtb(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pcmpgtb(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_gt_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpcmpgtw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().pcmpgtw(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_gt_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpcmpgtd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().pcmpgtd(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_gt_s
                            self.masm().i64x2_gt_s(
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                i.input_simd128_register(1),
                                SCRATCH_DOUBLE_REG,
                            );
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32GtS
                            self.masm().vpcmpgtb_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16GtS
                            self.masm().vpcmpgtw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L32 => {
                            // I32x8GtS
                            self.masm().vpcmpgtd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L64 => {
                            // I64x4GtS
                            self.masm().vpcmpgtq_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IGeS => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_ge_s
                            let dst = i.output_simd128_register();
                            let src = i.input_simd128_register(1);
                            self.masm().pminsb(dst, src);
                            self.masm().pcmpeqb(dst, src);
                        }
                        LaneSize::L16 => {
                            // i16x8_ge_s
                            let dst = i.output_simd128_register();
                            let src = i.input_simd128_register(1);
                            self.masm().pminsw(dst, src);
                            self.masm().pcmpeqw(dst, src);
                        }
                        LaneSize::L32 => {
                            // i32x4_ge_s
                            let dst = i.output_simd128_register();
                            let src = i.input_simd128_register(1);
                            self.masm().pminsd(dst, src);
                            self.masm().pcmpeqd(dst, src);
                        }
                        LaneSize::L64 => {
                            // i64x2_ge_s
                            self.masm().i64x2_ge_s(
                                i.output_simd128_register(),
                                i.input_simd128_register(0),
                                i.input_simd128_register(1),
                                SCRATCH_DOUBLE_REG,
                            );
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    let dst = i.output_simd256_register();
                    let src = i.input_simd256_register(1);
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32GeS
                            // DCHECK_EQ(i.output_simd256_register(), i.input_simd256_register(0));
                            self.masm().vpminsb_ymm_register(dst, dst, src);
                            self.masm().vpcmpeqb_ymm_register(dst, dst, src);
                        }
                        LaneSize::L16 => {
                            // I16x16GeS
                            // DCHECK_EQ(i.output_simd256_register(), i.input_simd256_register(0));
                            self.masm().vpminsw_ymm_register(dst, dst, src);
                            self.masm().vpcmpeqw_ymm_register(dst, dst, src);
                        }
                        LaneSize::L32 => {
                            // I32x8GeS
                            // DCHECK_EQ(i.output_simd256_register(), i.input_simd256_register(0));
                            self.masm().vpminsd_ymm_register(dst, dst, src);
                            self.masm().vpcmpeqd_ymm_register(dst, dst, src);
                        }
                        LaneSize::L64 => {
                            // I64x4GeS
                            self.masm().vpcmpgtq_ymm_register(
                                dst,
                                i.input_simd256_register(1),
                                i.input_simd256_register(0),
                            );
                            self.masm().vpcmpeqq_ymm_register(
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                            );
                            self.masm().vpxor_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IShrU => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_shr_u
                            let dst = i.output_simd128_register();
                            let src = i.input_simd128_register(0);
                            // DCHECK_IMPLIES(!CpuFeatures::is_supported(AVX), dst == src);
                            if has_immediate_input(instr, 1) {
                                self.masm().i8x16_shr_u(
                                    dst,
                                    src,
                                    i.input_int3(1),
                                    SCRATCH_REGISTER,
                                    SCRATCH_DOUBLE_REG,
                                );
                            } else {
                                self.masm().i8x16_shr_u_register(
                                    dst,
                                    src,
                                    i.input_register(1),
                                    SCRATCH_REGISTER,
                                    SCRATCH_DOUBLE_REG,
                                    i.temp_simd128_register(0),
                                );
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_shr_u
                            // Take shift value modulo 2^4.
                            let dst = i.output_simd128_register();
                            if has_immediate_input(instr, 1) {
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsrlw_u8(dst, i.input_simd128_register(0), i.input_int4(1));
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psrlw_u8(&*self.masm(), dst, i.input_int4(1));
                                }
                            } else {
                                let mask: i32 = (1 << 4) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsrlw(dst, i.input_simd128_register(0), SCRATCH_DOUBLE_REG);
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psrlw(&*self.masm(), dst, SCRATCH_DOUBLE_REG);
                                }
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_shr_u
                            // Take shift value modulo 2^5.
                            let dst = i.output_simd128_register();
                            if has_immediate_input(instr, 1) {
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsrld_u8(dst, i.input_simd128_register(0), i.input_int5(1));
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psrld_u8(&*self.masm(), dst, i.input_int5(1));
                                }
                            } else {
                                let mask: i32 = (1 << 5) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsrld(dst, i.input_simd128_register(0), SCRATCH_DOUBLE_REG);
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psrld(&*self.masm(), dst, SCRATCH_DOUBLE_REG);
                                }
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_shr_u
                            // Take shift value modulo 2^6.
                            let dst = i.output_simd128_register();
                            if has_immediate_input(instr, 1) {
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsrlq_u8(dst, i.input_simd128_register(0), i.input_int6(1));
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psrlq_u8(&*self.masm(), dst, i.input_int6(1));
                                }
                            } else {
                                let mask: i32 = (1 << 6) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                if CpuFeatures::is_supported(CpuFeature::AVX) {
                                    self.masm().vpsrlq(dst, i.input_simd128_register(0), SCRATCH_DOUBLE_REG);
                                } else {
                                    // DCHECK_EQ(dst, i.input_simd128_register(0));
                                    Assembler::psrlq(&*self.masm(), dst, SCRATCH_DOUBLE_REG);
                                }
                            }
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32ShrU
                            unimplemented!();
                        }
                        LaneSize::L16 => {
                            // i16x8_shr_u
                            // Take shift value modulo 2^4.
                            let src = i.input_simd256_register(0);
                            let dst = i.output_simd256_register();
                            if has_immediate_input(instr, 1) {
                                self.masm().vpsrlw_ymm_register_u8(dst, src, i.input_int4(1));
                            } else {
                                let mask: i32 = (1 << 4) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                self.masm().vpsrlw_ymm_register(dst, src, SCRATCH_DOUBLE_REG);
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_shr_u
                            // Take shift value modulo 2^5.
                            let src = i.input_simd256_register(0);
                            let dst = i.output_simd256_register();
                            if has_immediate_input(instr, 1) {
                                self.masm().vpsrld_ymm_register_u8(dst, src, i.input_int5(1));
                            } else {
                                let mask: i32 = (1 << 5) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                self.masm().vpsrld_ymm_register(dst, src, SCRATCH_DOUBLE_REG);
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_shr_u
                            // Take shift value modulo 2^6.
                            let src = i.input_simd256_register(0);
                            let dst = i.output_simd256_register();
                            if has_immediate_input(instr, 1) {
                                self.masm().vpsrlq_ymm_register_u8(dst, src, i.input_int6(1));
                            } else {
                                let mask: i32 = (1 << 6) - 1;
                                Assembler::movq::<Register, Register>(
                                    &*self.masm(),
                                    SCRATCH_REGISTER,
                                    i.input_register(1),
                                );
                                self.masm().andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
                                self.masm().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
                                self.masm().vpsrlq_ymm_register(dst, src, SCRATCH_DOUBLE_REG);
                            }
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64I64x2ExtMulLowI32x4S => {
                self.masm().i64x2_ext_mul(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                    /* low= */ true,
                    /* is_signed= */ true,
                );
            }
            ArchOpcode::X64I64x2ExtMulHighI32x4S => {
                self.masm().i64x2_ext_mul(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                    /* low= */ false,
                    /* is_signed= */ true,
                );
            }
            ArchOpcode::X64I64x2ExtMulLowI32x4U => {
                self.masm().i64x2_ext_mul(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                    /* low= */ true,
                    /* is_signed= */ false,
                );
            }
            ArchOpcode::X64I64x2ExtMulHighI32x4U => {
                self.masm().i64x2_ext_mul(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                    /* low= */ false,
                    /* is_signed= */ false,
                );
            }
            ArchOpcode::X64I64x2ExtMulEvenI32x4S => {
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    self.masm().vpmuldq(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                    );
                } else {
                    // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                    self.masm().pmuldq(i.output_simd128_register(), i.input_simd128_register(1));
                }
            }
            ArchOpcode::X64I64x2ExtMulEvenI32x4U => {
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    self.masm().vpmuludq(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                    );
                } else {
                    // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                    self.masm().pmuludq(i.output_simd128_register(), i.input_simd128_register(1));
                }
            }
            ArchOpcode::X64I64x2SConvertI32x4Low => {
                self.masm().pmovsxdq::<XMMRegister>(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I64x2SConvertI32x4High => {
                self.masm().i64x2_s_convert_i32x4_high(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I64x4SConvertI32x4 => {
                self.masm()
                    .vpmovsxdq_ymm_register_xmm_register(i.output_simd256_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I64x2UConvertI32x4Low => {
                self.masm().pmovzxdq::<XMMRegister>(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I64x2UConvertI32x4High => {
                self.masm().i64x2_u_convert_i32x4_high(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64I64x4UConvertI32x4 => {
                self.masm()
                    .vpmovzxdq_ymm_register_xmm_register(i.output_simd256_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I32x4SConvertF32x4 => {
                self.masm().i32x4_s_convert_f32x4(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_DOUBLE_REG,
                    SCRATCH_REGISTER,
                );
            }
            ArchOpcode::X64I32x8SConvertF32x8 => {
                self.masm().i32x8_s_convert_f32x8(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    SCRATCH_SIMD256_REG,
                    SCRATCH_REGISTER,
                );
            }
            ArchOpcode::X64I32x4SConvertI16x8Low => {
                self.masm().pmovsxwd::<XMMRegister>(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I32x4SConvertI16x8High => {
                self.masm().i32x4_s_convert_i16x8_high(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I32x8SConvertI16x8 => {
                self.masm()
                    .vpmovsxwd_ymm_register_xmm_register(i.output_simd256_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64IMinS => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_min_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpminsb(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pminsb(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_min_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpminsw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pminsw(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_min_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpminsd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pminsd(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32MinS
                            self.masm().vpminsb_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16MinS
                            self.masm().vpminsw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L32 => {
                            // I32x8MinS
                            self.masm().vpminsd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IMaxS => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_max_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpmaxsb(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().pmaxsb(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_max_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpmaxsw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().pmaxsw(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_max_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpmaxsd(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pmaxsd(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32MaxS
                            self.masm().vpmaxsb_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16MaxS
                            self.masm().vpmaxsw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L32 => {
                            // I32x8MaxS
                            self.masm().vpmaxsd_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64I32x4UConvertF32x4 => {
                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                let dst = i.output_simd128_register();
                let mut tmp = i.temp_simd128_register(0);
                let tmp2 = i.temp_simd128_register(1);
                self.masm().i32x4_trunc_f32x4_u(dst, dst, tmp, tmp2);
            }
            ArchOpcode::X64I32x8UConvertF32x8 => {
                // DCHECK_EQ(i.output_simd256_register(), i.input_simd256_register(0));
                let dst = i.output_simd256_register();
                let tmp1 = i.temp_simd256_register(0);
                let tmp2 = i.temp_simd256_register(1);
                // NAN->0, negative->0
                self.masm().vpxor_ymm_register(tmp2, tmp2, tmp2);
                self.masm().vmaxps_ymm_register(dst, dst, tmp2);
                // scratch: float representation of max_signed
                self.masm().vpcmpeqd_ymm_register(tmp2, tmp2, tmp2);
                self.masm().vpsrld_ymm_register_u8(tmp2, tmp2, 1); // 0x7fffffff
                self.masm().vcvtdq2ps_ymm_register(tmp2, tmp2); // 0x4f000000
                // tmp1: convert (src-max_signed).
                // Positive overflow lanes -> 0x7FFFFFFF
                // Negative lanes -> 0
                self.masm().vmovaps_ymm_register(tmp1, dst);
                self.masm().vsubps_ymm_register(tmp1, tmp1, tmp2);
                self.masm().vcmpleps_ymm_register(tmp2, tmp2, tmp1);
                self.masm().vcvttps2dq_ymm_register(tmp1, tmp1);
                self.masm().vpxor_ymm_register(tmp1, tmp1, tmp2);
                self.masm().vpxor_ymm_register(tmp2, tmp2, tmp2);
                self.masm().vpmaxsd_ymm_register(tmp1, tmp1, tmp2);
                // convert. Overflow lanes above max_signed will be 0x80000000
                self.masm().vcvttps2dq_ymm_register(dst, dst);
                // Add (src-max_signed) for overflow lanes.
                self.masm().vpaddd_ymm_register(dst, dst, tmp1);
            }
            ArchOpcode::X64I32x4UConvertI16x8Low => {
                self.masm().pmovzxwd::<XMMRegister>(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I32x4UConvertI16x8High => {
                self.masm().i32x4_u_convert_i16x8_high(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64I32x8UConvertI16x8 => {
                self.masm()
                    .vpmovzxwd_ymm_register_xmm_register(i.output_simd256_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64IMinU => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_min_u
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpminub(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pminub(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_min_u
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpminuw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pminuw(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_min_u
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpminud(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pminud(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32MinU
                            self.masm().vpminub_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16MinU
                            self.masm().vpminuw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L32 => {
                            // I32x8MinU
                            self.masm().vpminud_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IMaxU => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_max_u
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpmaxub(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pmaxub(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_max_u
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpmaxuw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pmaxuw(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_max_u
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpmaxud(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                Assembler::pmaxud(
                                    &*self.masm(),
                                    i.output_simd128_register(),
                                    i.input_simd128_register(1),
                                );
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32MaxU
                            self.masm().vpmaxub_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16MaxU
                            self.masm().vpmaxuw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L32 => {
                            // I32x8MaxU
                            self.masm().vpmaxud_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IGtU => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    let dst = i.output_simd128_register();
                    let src = i.input_simd128_register(1);
                    match lane_size {
                        LaneSize::L8 => {
                            self.masm().pmaxub(dst, src);
                            self.masm().pcmpeqb(dst, src);
                            self.masm().pcmpeqb(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                            self.masm().pxor(dst, SCRATCH_DOUBLE_REG);
                        }
                        LaneSize::L16 => {
                            // i16x8_gt_u
                            self.masm().pmaxuw(dst, src);
                            self.masm().pcmpeqw(dst, src);
                            self.masm().pcmpeqw(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                            self.masm().pxor(dst, SCRATCH_DOUBLE_REG);
                        }
                        LaneSize::L32 => {
                            // i32x4_gt_u
                            self.masm().pmaxud(dst, src);
                            self.masm().pcmpeqd(dst, src);
                            self.masm().pcmpeqd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                            self.masm().pxor(dst, SCRATCH_DOUBLE_REG);
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    // DCHECK_EQ(i.output_simd256_register(), i.input_simd256_register(0));
                    let dst = i.output_simd256_register();
                    let src = i.input_simd256_register(1);
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32GtU
                            self.masm().vpmaxub_ymm_register(dst, dst, src);
                            self.masm().vpcmpeqb_ymm_register(dst, dst, src);
                            self.masm().vpcmpeqb_ymm_register(
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                            );
                            self.masm().vpxor_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                        }
                        LaneSize::L16 => {
                            // I16x16GtU
                            self.masm().vpmaxuw_ymm_register(dst, dst, src);
                            self.masm().vpcmpeqw_ymm_register(dst, dst, src);
                            self.masm().vpcmpeqw_ymm_register(
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                            );
                            self.masm().vpxor_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                        }
                        LaneSize::L32 => {
                            // I32x8GtU
                            self.masm().vpmaxud_ymm_register(dst, dst, src);
                            self.masm().vpcmpeqd_ymm_register(dst, dst, src);
                            self.masm().vpcmpeqd_ymm_register(
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                                SCRATCH_SIMD256_REG,
                            );
                            self.masm().vpxor_ymm_register(dst, dst, SCRATCH_SIMD256_REG);
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IGeU => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    let dst = i.output_simd128_register();
                    let src = i.input_simd128_register(1);
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_ge_u
                            self.masm().pminub(dst, src);
                            self.masm().pcmpeqb(dst, src);
                        }
                        LaneSize::L16 => {
                            // i16x8_ge_u
                            self.masm().pminuw(dst, src);
                            self.masm().pcmpeqw(dst, src);
                        }
                        LaneSize::L32 => {
                            // i32x4_ge_u
                            self.masm().pminud(dst, src);
                            self.masm().pcmpeqd(dst, src);
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    // DCHECK_EQ(i.output_simd256_register(), i.input_simd256_register(0));
                    let dst = i.output_simd256_register();
                    let src = i.input_simd256_register(1);
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32GeU
                            self.masm().vpminub_ymm_register(dst, dst, src);
                            self.masm().vpcmpeqb_ymm_register(dst, dst, src);
                        }
                        LaneSize::L16 => {
                            // I16x16GeU
                            self.masm().vpminuw_ymm_register(dst, dst, src);
                            self.masm().vpcmpeqw_ymm_register(dst, dst, src);
                        }
                        LaneSize::L32 => {
                            // I32x8GeU
                            self.masm().vpminud_ymm_register(dst, dst, src);
                            self.masm().vpcmpeqd_ymm_register(dst, dst, src);
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64I32x4DotI16x8S => {
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    self.masm().vpmaddwd(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                    );
                } else {
                    // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                    Assembler::pmaddwd(&*self.masm(), i.output_simd128_register(), i.input_simd128_register(1));
                }
            }
            ArchOpcode::X64I32x4DotI8x16I7x16AddS => {
                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(2));
                // If AVX_VNNI supported, pass SCRATCH_DOUBLE_REG twice as unused
                // arguments.
                let mut tmp = SCRATCH_DOUBLE_REG;
                if !(CpuFeatures::is_supported(CpuFeature::AVX_VNNI)
                    || CpuFeatures::is_supported(CpuFeature::AVX_VNNI_INT8))
                {
                    tmp = i.temp_simd128_register(0);
                }
                self.masm().i32x4_dot_i8x16_i7x16_add_s(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    i.input_simd128_register(2),
                    SCRATCH_DOUBLE_REG,
                    tmp,
                );
            }
            ArchOpcode::X64I32x8DotI8x32I7x32AddS => {
                // DCHECK_EQ(i.output_simd256_register(), i.input_simd256_register(2));
                // If AVX_VNNI supported, pass SCRATCH_SIMD256_REG twice as unused
                // arguments.
                let mut tmp = SCRATCH_SIMD256_REG;
                if !CpuFeatures::is_supported(CpuFeature::AVX_VNNI) {
                    tmp = i.temp_simd256_register(0);
                }
                self.masm().i32x8_dot_i8x32_i7x32_add_s(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    i.input_simd256_register(1),
                    i.input_simd256_register(2),
                    SCRATCH_SIMD256_REG,
                    tmp,
                );
            }
            ArchOpcode::X64I32x4ExtAddPairwiseI16x8S => {
                self.masm().i32x4_ext_add_pairwise_i16x8_s(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_REGISTER,
                );
            }
            ArchOpcode::X64I32x8ExtAddPairwiseI16x16S => {
                self.masm().i32x8_ext_add_pairwise_i16x16_s(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    SCRATCH_SIMD256_REG,
                );
            }
            ArchOpcode::X64I32x4ExtAddPairwiseI16x8U => {
                self.masm().i32x4_ext_add_pairwise_i16x8_u(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64I32x8ExtAddPairwiseI16x16U => {
                self.masm().i32x8_ext_add_pairwise_i16x16_u(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    SCRATCH_SIMD256_REG,
                );
            }
            ArchOpcode::X64I32X4ShiftZeroExtendI8x16 => {
                let dst = i.output_simd128_register();
                let src = i.input_simd128_register(0);
                let shift = i.input_uint8(1);
                if shift != 0 {
                    self.masm().palignr(dst, src, shift);
                    self.masm().pmovzxbd(dst, dst);
                } else {
                    self.masm().pmovzxbd(dst, src);
                }
            }
            ArchOpcode::X64S128Const => {
                // Emit code for generic constants as all zeros, or ones cases will be
                // handled separately by the selector.
                let low = make_uint64(i.input_uint32(1), i.input_uint32(0));
                let high = make_uint64(i.input_uint32(3), i.input_uint32(2));
                self.masm().movdqa::<Operand>(
                    i.output_simd128_register(),
                    Operand::new(self.add_simd128_constant(high, low), 0),
                );
            }
            ArchOpcode::X64SZero => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    // s128_zero
                    let dst = i.output_simd128_register();
                    self.masm().pxor(dst, dst);
                } else if matches!(vec_len, VectorLength::V256) {
                    // S256Zero
                    let dst = i.output_simd256_register();
                    self.masm().vpxor_ymm_register(dst, dst, dst);
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64SAllOnes => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    // S128AllOnes
                    let dst = i.output_simd128_register();
                    self.masm().pcmpeqd(dst, dst);
                } else if matches!(vec_len, VectorLength::V256) {
                    // S256AllOnes
                    let dst = i.output_simd256_register();
                    self.masm().vpcmpeqd_ymm_register(dst, dst, dst);
                } else {
                    unreachable!();
                }
            }
            // case kX64I16x8ExtractLaneS: {
            ArchOpcode::X64IExtractLaneS => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_extract_lane_s
                            let dst = i.output_register(0);
                            self.masm().pextrb::<Register>(dst, i.input_simd128_register(0), i.input_uint8(1));
                            self.masm().movsxbl(dst, dst);
                        }
                        LaneSize::L16 => {
                            // i16x8_extract_lane_s
                            let dst = i.output_register(0);
                            self.masm().pextrw::<Register>(dst, i.input_simd128_register(0), i.input_uint8(1));
                            self.masm().movsxwl(dst, dst);
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64I16x8SConvertI8x16Low => {
                self.masm().pmovsxbw::<XMMRegister>(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I16x8SConvertI8x16High => {
                self.masm().i16x8_s_convert_i8x16_high(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I16x16SConvertI8x16 => {
                self.masm()
                    .vpmovsxbw_ymm_register_xmm_register(i.output_simd256_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I16x8SConvertI32x4 => {
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    self.masm().vpackssdw(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                    );
                } else {
                    // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                    self.masm().packssdw(i.output_simd128_register(), i.input_simd128_register(1));
                }
            }
            ArchOpcode::X64IAddSatS => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_add_sat_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpaddsb(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().paddsb(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_add_sat_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpaddsw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().paddsw(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32AddSatS
                            self.masm().vpaddsb_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16AddSatS
                            self.masm().vpaddsw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64ISubSatS => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_sub_sat_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpsubsb(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().psubsb(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_sub_sat_s
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpsubsw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().psubsw(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32SubSatS
                            self.masm().vpsubsb_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16SubSatS
                            self.masm().vpsubsw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64I16x8UConvertI8x16Low => {
                self.masm().pmovzxbw::<XMMRegister>(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I16x8UConvertI8x16High => {
                self.masm().i16x8_u_convert_i8x16_high(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64I16x16UConvertI8x16 => {
                self.masm()
                    .vpmovzxbw_ymm_register_xmm_register(i.output_simd256_register(), i.input_simd128_register(0));
            }
            ArchOpcode::X64I16x8UConvertI32x4 => {
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    self.masm().vpackusdw(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                    );
                } else {
                    // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                    Assembler::packusdw(&*self.masm(), i.output_simd128_register(), i.input_simd128_register(1));
                }
            }
            ArchOpcode::X64IAddSatU => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_add_sat_u
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpaddusb(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().paddusb(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_add_sat_u
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpaddusw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().paddusw(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32AddSatU
                            self.masm().vpaddusb_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16AddSatU
                            self.masm().vpaddusw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64ISubSatU => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_sub_sat_u
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpsubusb(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().psubusb(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_sub_sat_u
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpsubusw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().psubusw(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32SubSatU
                            self.masm().vpsubusb_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16SubSatU
                            self.masm().vpsubusw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64IRoundingAverageU => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_rounding_average_u
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpavgb(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().pavgb(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_rounding_average_u
                            if CpuFeatures::is_supported(CpuFeature::AVX) {
                                self.masm().vpavgw(
                                    i.output_simd128_register(),
                                    i.input_simd128_register(0),
                                    i.input_simd128_register(1),
                                );
                            } else {
                                // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                                self.masm().pavgw(i.output_simd128_register(), i.input_simd128_register(1));
                            }
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    match lane_size {
                        LaneSize::L8 => {
                            // I8x32RoundingAverageU
                            self.masm().vpavgb_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        LaneSize::L16 => {
                            // I16x16RoundingAverageU
                            self.masm().vpavgw_ymm_register(
                                i.output_simd256_register(),
                                i.input_simd256_register(0),
                                i.input_simd256_register(1),
                            );
                        }
                        _ => {
                            unreachable!();
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64I16x8ExtMulLowI8x16S => {
                self.masm().i16x8_ext_mul_low(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                    /* is_signed= */ true,
                );
            }
            ArchOpcode::X64I16x8ExtMulHighI8x16S => {
                self.masm().i16x8_ext_mul_high_s(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64I16x8ExtMulLowI8x16U => {
                self.masm().i16x8_ext_mul_low(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                    /* is_signed= */ false,
                );
            }
            ArchOpcode::X64I16x8ExtMulHighI8x16U => {
                self.masm().i16x8_ext_mul_high_u(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64I16x8ExtAddPairwiseI8x16S => {
                self.masm().i16x8_ext_add_pairwise_i8x16_s(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_DOUBLE_REG,
                    SCRATCH_REGISTER,
                );
            }
            ArchOpcode::X64I16x16ExtAddPairwiseI8x32S => {
                self.masm().i16x16_ext_add_pairwise_i8x32_s(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    SCRATCH_SIMD256_REG,
                );
            }
            ArchOpcode::X64I16x8ExtAddPairwiseI8x16U => {
                self.masm().i16x8_ext_add_pairwise_i8x16_u(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_REGISTER,
                );
            }
            ArchOpcode::X64I16x16ExtAddPairwiseI8x32U => {
                self.masm().i16x16_ext_add_pairwise_i8x32_u(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    SCRATCH_SIMD256_REG,
                );
            }
            ArchOpcode::X64I16x8Q15MulRSatS => {
                self.masm().i16x8_q15_mul_r_sat_s(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64I16x8RelaxedQ15MulRS => {
                self.masm().pmulhrsw(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                );
            }
            ArchOpcode::X64I16x8DotI8x16I7x16S => {
                self.masm().i16x8_dot_i8x16_i7x16_s(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                );
            }
            ArchOpcode::X64I16x16DotI8x32I7x32S => {
                self.masm().vpmaddubsw_ymm_register(
                    i.output_simd256_register(),
                    i.input_simd256_register(1),
                    i.input_simd256_register(0),
                );
            }
            ArchOpcode::X64Pextrb => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                let mut index: usize = 0;
                if has_addressing_mode(instr) {
                    let operand = i.memory_operand(index.p());
                    self.masm().pextrb::<Operand>(
                        operand,
                        i.input_simd128_register(index),
                        i.input_uint8(index.wrapping_add(1)),
                    );
                } else {
                    self.masm().pextrb::<Register>(i.output_register(0), i.input_simd128_register(0), i.input_uint8(1));
                }
            }
            ArchOpcode::X64Pextrw => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                let mut index: usize = 0;
                if has_addressing_mode(instr) {
                    let operand = i.memory_operand(index.p());
                    self.masm().pextrw::<Operand>(
                        operand,
                        i.input_simd128_register(index),
                        i.input_uint8(index.wrapping_add(1)),
                    );
                } else {
                    self.masm().pextrw::<Register>(i.output_register(0), i.input_simd128_register(0), i.input_uint8(1));
                }
            }
            ArchOpcode::X64Pinsrb => {
                let dst = i.output_simd128_register();
                let src = i.input_simd128_register(0);
                let laneidx = i.input_uint8(1);
                let mut load_offset: u32 = 0;
                if has_addressing_mode(instr) {
                    self.masm().pinsrb_operand(dst, src, i.memory_operand_usize(2), laneidx, load_offset.p());
                } else if instr.input_at_mut(2).is_fp_register() {
                    self.masm().movq_register(SCRATCH_REGISTER, i.input_double_register(2));
                    self.masm().pinsrb_register(dst, src, SCRATCH_REGISTER, laneidx, load_offset.p());
                } else if instr.input_at_mut(2).is_register() {
                    self.masm().pinsrb_register(dst, src, i.input_register(2), laneidx, load_offset.p());
                } else {
                    self.masm().pinsrb_operand(dst, src, i.input_operand(2, 0), laneidx, load_offset.p());
                }
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, load_offset as i32);
            }
            ArchOpcode::X64Pinsrw => {
                let dst = i.output_simd128_register();
                let src = i.input_simd128_register(0);
                let laneidx = i.input_uint8(1);
                let mut load_offset: u32 = 0;
                if has_addressing_mode(instr) {
                    self.masm().pinsrw_operand(dst, src, i.memory_operand_usize(2), laneidx, load_offset.p());
                } else if instr.input_at_mut(2).is_fp_register() {
                    self.masm().movq_register(SCRATCH_REGISTER, i.input_double_register(2));
                    self.masm().pinsrw_register(dst, src, SCRATCH_REGISTER, laneidx, load_offset.p());
                } else if instr.input_at_mut(2).is_register() {
                    self.masm().pinsrw_register(dst, src, i.input_register(2), laneidx, load_offset.p());
                } else {
                    self.masm().pinsrw_operand(dst, src, i.input_operand(2, 0), laneidx, load_offset.p());
                }
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, load_offset as i32);
            }
            ArchOpcode::X64Pinsrd => {
                let dst = i.output_simd128_register();
                let src = i.input_simd128_register(0);
                let laneidx = i.input_uint8(1);
                let mut load_offset: u32 = 0;
                if has_addressing_mode(instr) {
                    self.masm().pinsrd_xmm_register_operand(
                        dst,
                        src,
                        i.memory_operand_usize(2),
                        laneidx,
                        load_offset.p(),
                    );
                } else if instr.input_at_mut(2).is_fp_register() {
                    self.masm().movq_register(SCRATCH_REGISTER, i.input_double_register(2));
                    self.masm().pinsrd_xmm_register_register(dst, src, SCRATCH_REGISTER, laneidx, load_offset.p());
                } else if instr.input_at_mut(2).is_register() {
                    self.masm().pinsrd_xmm_register_register(dst, src, i.input_register(2), laneidx, load_offset.p());
                } else {
                    self.masm().pinsrd_xmm_register_operand(dst, src, i.input_operand(2, 0), laneidx, load_offset.p());
                }
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, load_offset as i32);
            }
            ArchOpcode::X64Pinsrq => {
                let dst = i.output_simd128_register();
                let src = i.input_simd128_register(0);
                let laneidx = i.input_uint8(1);
                let mut load_offset: u32 = 0;
                if has_addressing_mode(instr) {
                    self.masm().pinsrq_operand(dst, src, i.memory_operand_usize(2), laneidx, load_offset.p());
                } else if instr.input_at_mut(2).is_fp_register() {
                    self.masm().movq_register(SCRATCH_REGISTER, i.input_double_register(2));
                    self.masm().pinsrq(dst, src, SCRATCH_REGISTER, laneidx, load_offset.p());
                } else if instr.input_at_mut(2).is_register() {
                    self.masm().pinsrq(dst, src, i.input_register(2), laneidx, load_offset.p());
                } else {
                    self.masm().pinsrq_operand(dst, src, i.input_operand(2, 0), laneidx, load_offset.p());
                }
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, load_offset as i32);
            }
            ArchOpcode::X64I8x16SConvertI16x8 => {
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    self.masm().vpacksswb(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                    );
                } else {
                    // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                    Assembler::packsswb(&*self.masm(), i.output_simd128_register(), i.input_simd128_register(1));
                }
            }
            ArchOpcode::X64I8x16UConvertI16x8 => {
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    self.masm().vpackuswb(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                    );
                } else {
                    // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                    Assembler::packuswb(&*self.masm(), i.output_simd128_register(), i.input_simd128_register(1));
                }
            }
            ArchOpcode::X64I32x4ExtMulLowI16x8S => {
                self.masm().i32x4_ext_mul(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                    /* low= */ true,
                    /* is_signed= */ true,
                );
            }
            ArchOpcode::X64I32x4ExtMulHighI16x8S => {
                self.masm().i32x4_ext_mul(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                    /* low= */ false,
                    /* is_signed= */ true,
                );
            }
            ArchOpcode::X64I32x4ExtMulLowI16x8U => {
                self.masm().i32x4_ext_mul(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                    /* low= */ true,
                    /* is_signed= */ false,
                );
            }
            ArchOpcode::X64I32x4ExtMulHighI16x8U => {
                self.masm().i32x4_ext_mul(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                    /* low= */ false,
                    /* is_signed= */ false,
                );
            }
            ArchOpcode::X64SAnd => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    // s128_and
                    if CpuFeatures::is_supported(CpuFeature::AVX) {
                        self.masm().vpand(
                            i.output_simd128_register(),
                            i.input_simd128_register(0),
                            i.input_simd128_register(1),
                        );
                    } else {
                        // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                        Assembler::pand(&*self.masm(), i.output_simd128_register(), i.input_simd128_register(1));
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    // S256And
                    self.masm().vpand_ymm_register(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                    );
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64SOr => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    // s128_or
                    if CpuFeatures::is_supported(CpuFeature::AVX) {
                        self.masm().vpor(
                            i.output_simd128_register(),
                            i.input_simd128_register(0),
                            i.input_simd128_register(1),
                        );
                    } else {
                        // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                        Assembler::por(&*self.masm(), i.output_simd128_register(), i.input_simd128_register(1));
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    // S256Or
                    self.masm().vpor_ymm_register(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                    );
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64SXor => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    // s128_xor
                    if CpuFeatures::is_supported(CpuFeature::AVX) {
                        self.masm().vpxor(
                            i.output_simd128_register(),
                            i.input_simd128_register(0),
                            i.input_simd128_register(1),
                        );
                    } else {
                        // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                        Assembler::pxor(&*self.masm(), i.output_simd128_register(), i.input_simd128_register(1));
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    // S256Xor
                    self.masm().vpxor_ymm_register(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                    );
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64SNot => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    // s128_not
                    self.masm().s128_not(i.output_simd128_register(), i.input_simd128_register(0), SCRATCH_DOUBLE_REG);
                } else if matches!(vec_len, VectorLength::V256) {
                    // s256_not
                    self.masm().s256_not(i.output_simd256_register(), i.input_simd256_register(0), SCRATCH_SIMD256_REG);
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64SSelect => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    // s128_select
                    self.masm().s128_select(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                        i.input_simd128_register(2),
                        SCRATCH_DOUBLE_REG,
                    );
                } else if matches!(vec_len, VectorLength::V256) {
                    // s256_select
                    self.masm().s256_select(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                        i.input_simd256_register(2),
                        SCRATCH_SIMD256_REG,
                    );
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64SAndNot => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    // s128_and_not
                    // The inputs have been inverted by instruction selector, so we can call
                    // andnps here without any modifications.
                    if CpuFeatures::is_supported(CpuFeature::AVX) {
                        self.masm().vandnps(
                            i.output_simd128_register(),
                            i.input_simd128_register(0),
                            i.input_simd128_register(1),
                        );
                    } else {
                        // DCHECK_EQ(i.output_simd128_register(), i.input_simd128_register(0));
                        Assembler::andnps(&*self.masm(), i.output_simd128_register(), i.input_simd128_register(1));
                    }
                } else if matches!(vec_len, VectorLength::V256) {
                    // S256AndNot
                    // The inputs have been inverted by instruction selector, so we can call
                    // andnps here without any modifications.
                    self.masm().vandnps_ymm_register(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                    );
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64I8x16Swizzle => {
                self.masm().i8x16_swizzle(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_DOUBLE_REG,
                    SCRATCH_REGISTER,
                    <BitField<i32, 23, 9>>::decode::<{ <BitField<i32, 23, 9>>::MASK_I32 }, { BIT_FIELD_SHIFT_23 }>(
                        instr.opcode(),
                    ) != 0,
                );
            }
            ArchOpcode::X64Vpermq => {
                self.masm().vpermq_ymm_register(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    i.input_uint8(1),
                );
            }
            ArchOpcode::X64Vpshufd => {
                if instr.input_count() == 2 && instr.input_at_mut(1).is_immediate() {
                    let dst = i.output_simd256_register();
                    let src = i.input_simd256_register(0);
                    let imm = i.input_uint8(1);
                    self.masm().vpshufd_ymm_register(dst, src, imm);
                } else {
                    unimplemented!();
                }
            }
            ArchOpcode::X64Vpshufb => {
                // Both halves are shuffled the same way.
                let low = make_uint64(i.input_uint32(2), i.input_uint32(1));
                let high = make_uint64(i.input_uint32(4), i.input_uint32(3));
                self.masm().vpshufb_ymm_register_operand(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    Operand::new(
                        self.add_simd256_constant(Ptr::to(&mut array::<usize, 4> { __elems: [low, high, low, high] })),
                        0,
                    ),
                );
            }
            ArchOpcode::X64I8x16Shuffle
            | ArchOpcode::X64S16x8HalfShuffle2
            | ArchOpcode::X64S16x8Dup
            | ArchOpcode::X64S8x16Dup
            | ArchOpcode::X64S8x16UnzipLow
            | ArchOpcode::X64S8x16TransposeLow
            | ArchOpcode::X64S8x16TransposeHigh
            | ArchOpcode::X64S8x8Reverse
            | ArchOpcode::X64S8x4Reverse
            | ArchOpcode::X64S8x2Reverse => {
                self.assemble_byte_shuffle(instr);
            }
            ArchOpcode::X64I8x16Popcnt => {
                if use_avx10_1() {
                    self.masm().i8x16_popcnt(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        SCRATCH_REGISTER,
                        RegisterBase::no_reg(),
                        RegisterBase::no_reg(),
                    );
                } else {
                    self.masm().i8x16_popcnt(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        SCRATCH_REGISTER,
                        i.temp_simd128_register(0),
                        SCRATCH_DOUBLE_REG,
                    );
                }
            }
            ArchOpcode::X64S128Load8Splat => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().s128_load8_splat(
                    i.output_simd128_register(),
                    i.memory_operand_usize(0),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64S128Load16Splat => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().s128_load16_splat(
                    i.output_simd128_register(),
                    i.memory_operand_usize(0),
                    SCRATCH_DOUBLE_REG,
                );
            }
            ArchOpcode::X64S128Load32Splat => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().s128_load32_splat(i.output_simd128_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S128Load64Splat => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().movddup::<Operand>(i.output_simd128_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S128Load8x8S => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().pmovsxbw::<Operand>(i.output_simd128_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S128Load8x8U => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().pmovzxbw::<Operand>(i.output_simd128_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S128Load16x4S => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().pmovsxwd::<Operand>(i.output_simd128_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S128Load16x4U => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().pmovzxwd::<Operand>(i.output_simd128_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S128Load32x2S => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().pmovsxdq::<Operand>(i.output_simd128_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S128Load32x2U => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().pmovzxdq::<Operand>(i.output_simd128_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S128Store32Lane => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                let mut index: usize = 0;
                let operand = i.memory_operand(index.p());
                let lane = i.input_uint8(index.wrapping_add(1));
                self.masm().s128_store32_lane(operand, i.input_simd128_register(index), lane);
            }
            ArchOpcode::X64S128Store64Lane => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                let mut index: usize = 0;
                let operand = i.memory_operand(index.p());
                let lane = i.input_uint8(index.wrapping_add(1));
                self.masm().s128_store64_lane(operand, i.input_simd128_register(index), lane);
            }
            ArchOpcode::X64Shufps => {
                if instr.output_mut().is_simd128_register() {
                    self.masm().shufps(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                        i.input_uint8(2),
                    );
                } else {
                    rt::dcheck!(instr.output_mut().is_simd256_register());
                    rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX));
                    self.masm().vshufps_ymm_register(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                        i.input_uint8(2),
                    );
                }
            }
            ArchOpcode::X64S32x4Rotate => {
                let dst = i.output_simd128_register();
                let src = i.input_simd128_register(0);
                let mask = i.input_uint8(1);
                if dst.eq(src.base) {
                    // 1-byte shorter encoding than pshufd.
                    self.masm().shufps(dst, src, src, mask);
                } else {
                    self.masm().pshufd(dst, src, mask);
                }
            }
            ArchOpcode::X64S32x4Swizzle => {
                rt::dcheck!(2 == instr.input_count());
                assemble_simd_imm_instr!(self, i.output_simd128_register(), 0, i.input_uint8(1), instr, i);
            }
            ArchOpcode::X64S32x4Shuffle => {
                rt::dcheck!(4 == instr.input_count()); // Swizzles should be handled above.
                let shuffle = i.input_uint8(2);
                rt::dcheck!(0xe4 != shuffle); // A simple blend should be handled below.
                assemble_simd_imm_instr!(self, SCRATCH_DOUBLE_REG, 1, shuffle, instr, i);
                assemble_simd_imm_instr!(self, i.output_simd128_register(), 0, shuffle, instr, i);
                self.masm().pblendw::<XMMRegister>(i.output_simd128_register(), SCRATCH_DOUBLE_REG, i.input_uint8(3));
            }
            ArchOpcode::X64S16x8Blend => {
                let dst = i.output_simd128_register();
                let src = i.input_simd128_register(0);
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    rt::dcheck!(instr.input_at_mut(1).can_be_simd128_register());
                    self.masm().vpblendw(dst, src, i.input_simd128_register(1), i.input_uint8(2));
                } else if instr.input_at_mut(1).is_simd128_register() {
                    Assembler::pblendw_xmm_register(&*self.masm(), dst, i.input_simd128_register(1), i.input_uint8(2));
                } else {
                    Assembler::pblendw(&*self.masm(), dst, i.input_operand(1, 0), i.input_uint8(2));
                }
            }
            ArchOpcode::X64S16x8HalfShuffle1 => {
                let identity: u8 = 0xe4;
                let dst = i.output_simd128_register();
                let mask_lo = i.input_uint8(1);
                let mask_hi = i.input_uint8(2);
                if mask_hi == identity {
                    if instr.input_at_mut(0).can_be_simd128_register() {
                        self.masm().pshuflw::<XMMRegister>(dst, i.input_simd128_register(0), mask_lo);
                    } else {
                        self.masm().pshuflw::<Operand>(dst, i.input_operand(0, 0), mask_lo);
                    }
                } else if mask_lo == identity {
                    if instr.input_at_mut(0).can_be_simd128_register() {
                        self.masm().pshufhw::<XMMRegister>(dst, i.input_simd128_register(0), mask_hi);
                    } else {
                        self.masm().pshufhw::<Operand>(dst, i.input_operand(0, 0), mask_hi);
                    }
                } else {
                    self.assemble_byte_shuffle(instr);
                }
            }
            ArchOpcode::X64S8x16Alignr => {
                let dst = i.output_simd128_register();
                let src = i.input_simd128_register(0);
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    rt::dcheck!(instr.input_at_mut(1).can_be_simd128_register());
                    self.masm().vpalignr(dst, src, i.input_simd128_register(1), i.input_uint8(2));
                } else if instr.input_at_mut(1).is_simd128_register() {
                    Assembler::palignr_xmm_register(&*self.masm(), dst, i.input_simd128_register(1), i.input_uint8(2));
                } else {
                    Assembler::palignr(&*self.masm(), dst, i.input_operand(1, 0), i.input_uint8(2));
                }
            }
            ArchOpcode::X64S64x2UnpackHigh => {
                let dst = i.output_simd128_register();
                let input_index = if instr.input_count() == 2 { 1i32 } else { 0i32 } as u8;
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    rt::dcheck!(instr.input_at_mut(input_index as usize).can_be_simd128_register());
                    self.masm().vpunpckhqdq(
                        dst,
                        i.input_simd128_register(0),
                        i.input_simd128_register(input_index as usize),
                    );
                } else if instr.input_at_mut(input_index as usize).can_be_simd128_register() {
                    self.masm().punpckhqdq(dst, i.input_simd128_register(input_index as usize));
                } else {
                    self.masm().punpckhqdq_operand(dst, i.input_operand(input_index as usize, 0));
                }
            }
            ArchOpcode::X64S32x4UnpackHigh => {
                let dst = i.output_simd128_register();
                let input_index = if instr.input_count() == 2 { 1i32 } else { 0i32 } as u8;
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    rt::dcheck!(instr.input_at_mut(input_index as usize).can_be_simd128_register());
                    self.masm().vpunpckhdq(
                        dst,
                        i.input_simd128_register(0),
                        i.input_simd128_register(input_index as usize),
                    );
                } else if instr.input_at_mut(input_index as usize).can_be_simd128_register() {
                    self.masm().punpckhdq(dst, i.input_simd128_register(input_index as usize));
                } else {
                    self.masm().punpckhdq_operand(dst, i.input_operand(input_index as usize, 0));
                }
            }
            ArchOpcode::X64S32x8UnpackHigh => {
                let dst = i.output_simd256_register();
                self.masm().vpunpckhdq_ymm_register(dst, i.input_simd256_register(0), i.input_simd256_register(1));
            }
            ArchOpcode::X64S16x8UnpackHigh => {
                let dst = i.output_simd128_register();
                let input_index = if instr.input_count() == 2 { 1i32 } else { 0i32 } as u8;
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    rt::dcheck!(instr.input_at_mut(input_index as usize).can_be_simd128_register());
                    self.masm().vpunpckhwd(
                        dst,
                        i.input_simd128_register(0),
                        i.input_simd128_register(input_index as usize),
                    );
                } else if instr.input_at_mut(input_index as usize).can_be_simd128_register() {
                    self.masm().punpckhwd(dst, i.input_simd128_register(input_index as usize));
                } else {
                    self.masm().punpckhwd_operand(dst, i.input_operand(input_index as usize, 0));
                }
            }
            ArchOpcode::X64S8x16UnpackHigh => {
                let dst = i.output_simd128_register();
                let input_index = if instr.input_count() == 2 { 1i32 } else { 0i32 } as u8;
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    rt::dcheck!(instr.input_at_mut(input_index as usize).can_be_simd128_register());
                    self.masm().vpunpckhbw(
                        dst,
                        i.input_simd128_register(0),
                        i.input_simd128_register(input_index as usize),
                    );
                } else if instr.input_at_mut(input_index as usize).can_be_simd128_register() {
                    Assembler::punpckhbw(&*self.masm(), dst, i.input_simd128_register(input_index as usize));
                } else {
                    Assembler::punpckhbw_operand(&*self.masm(), dst, i.input_operand(input_index as usize, 0));
                }
            }
            ArchOpcode::X64S64x2UnpackLow => {
                let dst = i.output_simd128_register();
                let input_index = if instr.input_count() == 2 { 1i32 } else { 0i32 } as u8;
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    rt::dcheck!(instr.input_at_mut(input_index as usize).can_be_simd128_register());
                    self.masm().vpunpcklqdq(
                        dst,
                        i.input_simd128_register(0),
                        i.input_simd128_register(input_index as usize),
                    );
                } else if instr.input_at_mut(input_index as usize).can_be_simd128_register() {
                    Assembler::punpcklqdq(&*self.masm(), dst, i.input_simd128_register(input_index as usize));
                } else {
                    Assembler::punpcklqdq_operand(&*self.masm(), dst, i.input_operand(input_index as usize, 0));
                }
            }
            ArchOpcode::X64S32x4UnpackLow => {
                let dst = i.output_simd128_register();
                let input_index = if instr.input_count() == 2 { 1i32 } else { 0i32 } as u8;
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    rt::dcheck!(instr.input_at_mut(input_index as usize).can_be_simd128_register());
                    self.masm().vpunpckldq(
                        dst,
                        i.input_simd128_register(0),
                        i.input_simd128_register(input_index as usize),
                    );
                } else if instr.input_at_mut(input_index as usize).can_be_simd128_register() {
                    self.masm().punpckldq(dst, i.input_simd128_register(input_index as usize));
                } else {
                    self.masm().punpckldq_operand(dst, i.input_operand(input_index as usize, 0));
                }
            }
            ArchOpcode::X64S32x8UnpackLow => {
                let dst = i.output_simd256_register();
                self.masm().vpunpckldq_ymm_register(dst, i.input_simd256_register(0), i.input_simd256_register(1));
            }
            ArchOpcode::X64S16x8UnpackLow => {
                let dst = i.output_simd128_register();
                let input_index = if instr.input_count() == 2 { 1i32 } else { 0i32 } as u8;
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    rt::dcheck!(instr.input_at_mut(input_index as usize).can_be_simd128_register());
                    self.masm().vpunpcklwd(
                        dst,
                        i.input_simd128_register(0),
                        i.input_simd128_register(input_index as usize),
                    );
                } else if instr.input_at_mut(input_index as usize).can_be_simd128_register() {
                    self.masm().punpcklwd(dst, i.input_simd128_register(input_index as usize));
                } else {
                    self.masm().punpcklwd_operand(dst, i.input_operand(input_index as usize, 0));
                }
            }
            ArchOpcode::X64S8x16UnpackLow => {
                let dst = i.output_simd128_register();
                let input_index = if instr.input_count() == 2 { 1i32 } else { 0i32 } as u8;
                if CpuFeatures::is_supported(CpuFeature::AVX) {
                    rt::dcheck!(instr.input_at_mut(input_index as usize).can_be_simd128_register());
                    self.masm().vpunpcklbw(
                        dst,
                        i.input_simd128_register(0),
                        i.input_simd128_register(input_index as usize),
                    );
                } else if instr.input_at_mut(input_index as usize).can_be_simd128_register() {
                    Assembler::punpcklbw(&*self.masm(), dst, i.input_simd128_register(input_index as usize));
                } else {
                    Assembler::punpcklbw_operand(&*self.masm(), dst, i.input_operand(input_index as usize, 0));
                }
            }
            ArchOpcode::X64S16x8UnzipHigh => 'switch: {
                if instr.input_count() == 1 {
                    self.assemble_byte_shuffle(instr);
                    break 'switch;
                }
                let dst = i.output_simd128_register();
                // DCHECK_EQ(dst, i.input_simd128_register(0));
                if instr.input_at_mut(1).can_be_simd128_register() {
                    self.masm().movdqu::<XMMRegister, XMMRegister>(SCRATCH_DOUBLE_REG, i.input_simd128_register(1));
                } else {
                    self.masm().movdqu::<XMMRegister, Operand>(SCRATCH_DOUBLE_REG, i.input_operand(1, 0));
                }
                self.masm().psrld(SCRATCH_DOUBLE_REG, 16);
                self.masm().psrld(dst, 16);
                self.masm().packusdw(dst, SCRATCH_DOUBLE_REG);
            }
            ArchOpcode::X64S16x8UnzipLow => 'switch: {
                if instr.input_count() == 1 {
                    self.assemble_byte_shuffle(instr);
                    break 'switch;
                }
                let dst = i.output_simd128_register();
                // DCHECK_EQ(dst, i.input_simd128_register(0));
                self.masm().pxor(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                if instr.input_at_mut(1).can_be_simd128_register() {
                    self.masm().pblendw::<XMMRegister>(SCRATCH_DOUBLE_REG, i.input_simd128_register(1), 0x55);
                } else {
                    self.masm().pblendw::<Operand>(SCRATCH_DOUBLE_REG, i.input_operand(1, 0), 0x55);
                }
                self.masm().pblendw::<XMMRegister>(dst, SCRATCH_DOUBLE_REG, 0xaa);
                self.masm().packusdw(dst, SCRATCH_DOUBLE_REG);
            }
            ArchOpcode::X64S8x16UnzipHigh => 'switch: {
                if instr.input_count() == 1 {
                    self.assemble_byte_shuffle(instr);
                    break 'switch;
                }
                let dst = i.output_simd128_register();
                // DCHECK_EQ(dst, i.input_simd128_register(0));
                if instr.input_at_mut(1).can_be_simd128_register() {
                    self.masm().movdqu::<XMMRegister, XMMRegister>(SCRATCH_DOUBLE_REG, i.input_simd128_register(1));
                } else {
                    self.masm().movdqu::<XMMRegister, Operand>(SCRATCH_DOUBLE_REG, i.input_operand(1, 0));
                }
                self.masm().psrlw::<u8>(SCRATCH_DOUBLE_REG, 8);
                self.masm().psrlw::<u8>(dst, 8);
                self.masm().packuswb(dst, SCRATCH_DOUBLE_REG);
            }
            ArchOpcode::X64V128AnyTrue => {
                let dst = i.output_register(0);
                let src = i.input_simd128_register(0);
                if use_apx_setzucc() {
                    self.masm().ptest(src, src);
                    self.masm().setzucc(Condition::NotEqual, dst);
                } else {
                    self.masm().xorq_register::<Register>(dst, dst);
                    self.masm().ptest(src, src);
                    self.masm().setcc(Condition::NotEqual, dst);
                }
            }
            // Need to split up all the different lane structures because the
            // comparison instruction used matters, e.g. given 0xff00, pcmpeqb returns
            // 0x0011, pcmpeqw returns 0x0000, ptest will set ZF to 0 and 1
            // respectively.
            ArchOpcode::X64IAllTrue => {
                let lane_size = LaneSizeField::decode(opcode);
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    match lane_size {
                        LaneSize::L8 => {
                            // i8x16_all_true
                            let dst = i.output_register(0);
                            if use_apx_setzucc() {
                                self.masm().pxor(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().pcmpeqb(SCRATCH_DOUBLE_REG, i.input_simd128_register(0));
                                self.masm().ptest(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().setzucc(Condition::Equal, dst);
                            } else {
                                self.masm().xorq_register::<Register>(dst, dst);
                                self.masm().pxor(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().pcmpeqb(SCRATCH_DOUBLE_REG, i.input_simd128_register(0));
                                self.masm().ptest(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().setcc(Condition::Equal, dst);
                            }
                        }
                        LaneSize::L16 => {
                            // i16x8_all_true
                            let dst = i.output_register(0);
                            if use_apx_setzucc() {
                                self.masm().pxor(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().pcmpeqw(SCRATCH_DOUBLE_REG, i.input_simd128_register(0));
                                self.masm().ptest(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().setzucc(Condition::Equal, dst);
                            } else {
                                self.masm().xorq_register::<Register>(dst, dst);
                                self.masm().pxor(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().pcmpeqw(SCRATCH_DOUBLE_REG, i.input_simd128_register(0));
                                self.masm().ptest(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().setcc(Condition::Equal, dst);
                            }
                        }
                        LaneSize::L32 => {
                            // i32x4_all_true
                            let dst = i.output_register(0);
                            if use_apx_setzucc() {
                                self.masm().pxor(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().pcmpeqd(SCRATCH_DOUBLE_REG, i.input_simd128_register(0));
                                self.masm().ptest(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().setzucc(Condition::Equal, dst);
                            } else {
                                self.masm().xorq_register::<Register>(dst, dst);
                                self.masm().pxor(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().pcmpeqd(SCRATCH_DOUBLE_REG, i.input_simd128_register(0));
                                self.masm().ptest(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().setcc(Condition::Equal, dst);
                            }
                        }
                        LaneSize::L64 => {
                            // i64x2_all_true
                            let dst = i.output_register(0);
                            if use_apx_setzucc() {
                                self.masm().pxor(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().pcmpeqq(SCRATCH_DOUBLE_REG, i.input_simd128_register(0));
                                self.masm().ptest(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().setzucc(Condition::Equal, dst);
                            } else {
                                self.masm().xorq_register::<Register>(dst, dst);
                                self.masm().pxor(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().pcmpeqq(SCRATCH_DOUBLE_REG, i.input_simd128_register(0));
                                self.masm().ptest(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
                                self.masm().setcc(Condition::Equal, dst);
                            }
                        }
                    }
                } else {
                    unreachable!();
                }
            }
            ArchOpcode::X64Blendvpd => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    self.masm().blendvpd(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                        i.input_simd128_register(2),
                    );
                } else {
                    rt::dcheck!(matches!(vec_len, VectorLength::V256));
                    self.masm().vblendvpd_ymm_register(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                        i.input_simd256_register(2),
                    );
                }
            }
            ArchOpcode::X64Blendvps => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    self.masm().blendvps(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                        i.input_simd128_register(2),
                    );
                } else {
                    rt::dcheck!(matches!(vec_len, VectorLength::V256));
                    self.masm().vblendvps_ymm_register(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                        i.input_simd256_register(2),
                    );
                }
            }
            ArchOpcode::X64Pblendvb => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    self.masm().pblendvb(
                        i.output_simd128_register(),
                        i.input_simd128_register(0),
                        i.input_simd128_register(1),
                        i.input_simd128_register(2),
                    );
                } else {
                    rt::dcheck!(matches!(vec_len, VectorLength::V256));
                    self.masm().vpblendvb_ymm_register(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd256_register(1),
                        i.input_simd256_register(2),
                    );
                }
            }
            ArchOpcode::X64I32x4TruncF64x2UZero => {
                self.masm().i32x4_trunc_sat_f64x2_u_zero(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_DOUBLE_REG,
                    SCRATCH_REGISTER,
                );
            }
            ArchOpcode::X64I32x4TruncF32x4U => {
                self.masm().i32x4_trunc_f32x4_u(
                    i.output_simd128_register(),
                    i.input_simd128_register(0),
                    SCRATCH_DOUBLE_REG,
                    i.temp_simd128_register(0),
                );
            }
            ArchOpcode::X64I32x8TruncF32x8U => {
                self.masm().i32x8_trunc_f32x8_u(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    SCRATCH_SIMD256_REG,
                    i.temp_simd256_register(0),
                );
            }
            ArchOpcode::X64Cvttps2dq => {
                let vec_len = VectorLengthField::decode(opcode);
                if matches!(vec_len, VectorLength::V128) {
                    self.masm().cvttps2dq(i.output_simd128_register(), i.input_simd128_register(0));
                } else {
                    rt::dcheck!(matches!(vec_len, VectorLength::V256));
                    self.masm().vcvttps2dq_ymm_register(i.output_simd256_register(), i.input_simd256_register(0));
                }
            }
            ArchOpcode::X64Cvttpd2dq => {
                self.masm().cvttpd2dq(i.output_simd128_register(), i.input_simd128_register(0));
            }
            ArchOpcode::AtomicStoreWord8 => {
                assemble_atomic_store!(value, operand, order, self, MachineRepresentation::Word8, i, instr);
            }
            ArchOpcode::AtomicStoreWord16 => {
                assemble_atomic_store!(value, operand, order, self, MachineRepresentation::Word16, i, instr);
            }
            ArchOpcode::AtomicStoreWord32 => {
                assemble_atomic_store!(value, operand, order, self, MachineRepresentation::Word32, i, instr);
            }
            ArchOpcode::X64Word64AtomicStoreWord64 => {
                assemble_atomic_store!(value, operand, order, self, MachineRepresentation::Word64, i, instr);
            }
            ArchOpcode::AtomicExchangeInt8 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().xchgb(i.input_register(0), i.memory_operand_usize(1));
                self.masm().movsxbl(i.input_register(0), i.input_register(0));
            }
            ArchOpcode::AtomicExchangeUint8 => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().xchgb(i.input_register(0), i.memory_operand_usize(1));
                match AtomicWidthField::decode(opcode) {
                    AtomicWidth::Word32 => {
                        self.masm().movzxbl::<Register>(i.input_register(0), i.input_register(0));
                    }
                    AtomicWidth::Word64 => {
                        self.masm().movzxbq_register(i.input_register(0), i.input_register(0));
                    }
                }
            }
            ArchOpcode::AtomicExchangeInt16 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().xchgw(i.input_register(0), i.memory_operand_usize(1));
                self.masm().movsxwl(i.input_register(0), i.input_register(0));
            }
            ArchOpcode::AtomicExchangeUint16 => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().xchgw(i.input_register(0), i.memory_operand_usize(1));
                match AtomicWidthField::decode(opcode) {
                    AtomicWidth::Word32 => {
                        self.masm().movzxwl_register(i.input_register(0), i.input_register(0));
                    }
                    AtomicWidth::Word64 => {
                        self.masm().movzxwq::<Register>(i.input_register(0), i.input_register(0));
                    }
                }
            }
            ArchOpcode::AtomicExchangeWord32 => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().xchgl(i.input_register(0), i.memory_operand_usize(1));
            }
            ArchOpcode::AtomicExchangeWithWriteBarrier => 'switch: {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                // Perform exchange.
                let scratch0 = i.temp_register(0);
                let scratch1 = i.temp_register(1);
                let object = i.input_register(1);
                let written_value = i.temp_register(2);
                self.masm().movl::<Register, Register>(written_value, i.input_register(0));
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().xchgl(i.input_register(0), i.memory_operand_usize(1));
                // Decompress pointer.
                // DCHECK_EQ(i.input_register(0), i.output_register(0));
                self.masm().orq_register::<Register>(i.input_register(0), PTR_COMPR_CAGE_BASE_REGISTER);
                if FlagValues::DISABLE_WRITE_BARRIERS.to_value() {
                    break 'switch;
                }
                // Emit write barrier.
                let ool = self.zone().make_out_of_line_record_write(
                    self.p(),
                    object,
                    i.memory_operand_usize(1),
                    written_value,
                    scratch0,
                    scratch1,
                    RecordWriteMode::ValueIsAny,
                    self.determine_stub_call_mode(),
                    TRUSTED_POINTER_NULL_TAG,
                );
                self.masm().jump_if_smi(written_value, ool.exit(), LabelDistance::Far);
                self.masm().check_page_flag(
                    object,
                    scratch0,
                    MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
                    Condition::NOT_ZERO,
                    ool.entry(),
                    LabelDistance::Far,
                );
                self.masm().bind(ool.exit());
            }
            ArchOpcode::AtomicCompareExchangeInt8 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().lock();
                self.masm().cmpxchgb(i.memory_operand_usize(2), i.input_register(1));
                self.masm().movsxbl(RAX, RAX);
            }
            ArchOpcode::AtomicCompareExchangeUint8 => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().lock();
                self.masm().cmpxchgb(i.memory_operand_usize(2), i.input_register(1));
                match AtomicWidthField::decode(opcode) {
                    AtomicWidth::Word32 => {
                        self.masm().movzxbl::<Register>(RAX, RAX);
                    }
                    AtomicWidth::Word64 => {
                        self.masm().movzxbq_register(RAX, RAX);
                    }
                }
            }
            ArchOpcode::AtomicCompareExchangeInt16 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().lock();
                self.masm().cmpxchgw(i.memory_operand_usize(2), i.input_register(1));
                self.masm().movsxwl(RAX, RAX);
            }
            ArchOpcode::AtomicCompareExchangeUint16 => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().lock();
                self.masm().cmpxchgw(i.memory_operand_usize(2), i.input_register(1));
                match AtomicWidthField::decode(opcode) {
                    AtomicWidth::Word32 => {
                        self.masm().movzxwl_register(RAX, RAX);
                    }
                    AtomicWidth::Word64 => {
                        self.masm().movzxwq::<Register>(RAX, RAX);
                    }
                }
            }
            ArchOpcode::AtomicCompareExchangeWord32 => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().lock();
                self.masm().cmpxchgl(i.memory_operand_usize(2), i.input_register(1));
                if matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word64) {
                    // Zero-extend the 32 bit value to 64 bit.
                    self.masm().movl::<Register, Register>(RAX, RAX);
                }
            }
            ArchOpcode::AtomicCompareExchangeWithWriteBarrier => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                // DCHECK_EQ(i.input_register(0), i.output_register(0));
                // Perform compare-exchange.
                let scratch0 = i.temp_register(0);
                let scratch1 = i.temp_register(1);
                let object = i.input_register(2);
                let written_value = i.temp_register(2);
                self.masm().movl::<Register, Register>(written_value, i.input_register(1));
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().lock();
                self.masm().cmpxchgl(i.memory_operand_usize(2), i.input_register(1));
                // Emit write barrier.
                if !FlagValues::DISABLE_WRITE_BARRIERS.to_value() {
                    let ool = self.zone().make_out_of_line_record_write(
                        self.p(),
                        object,
                        i.memory_operand_usize(2),
                        written_value,
                        scratch0,
                        scratch1,
                        RecordWriteMode::ValueIsAny,
                        self.determine_stub_call_mode(),
                        TRUSTED_POINTER_NULL_TAG,
                    );
                    self.masm().j(Condition::NotEqual, ool.exit(), LabelDistance::Far);
                    self.masm().jump_if_smi(written_value, ool.exit(), LabelDistance::Far);
                    self.masm().check_page_flag(
                        object,
                        scratch0,
                        MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
                        Condition::NOT_ZERO,
                        ool.entry(),
                        LabelDistance::Far,
                    );
                    self.masm().bind(ool.exit());
                }
                // Decompress pointer if not yet decompressed. (It is already
                // decompressed if the compared value matches the memory location.)
                self.masm().orq_register::<Register>(i.output_register(0), PTR_COMPR_CAGE_BASE_REGISTER);
            }
            ArchOpcode::X64Word64AtomicExchangeUint64 => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().xchgq::<Operand>(i.input_register(0), i.memory_operand_usize(1));
            }
            ArchOpcode::X64Word64AtomicCompareExchangeUint64 => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().lock();
                self.masm().cmpxchgq(i.memory_operand_usize(2), i.input_register(1));
            }
            ArchOpcode::AtomicAddInt8 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().movb(RAX, i.memory_operand_usize(1));
                self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                self.masm().addl::<Register, Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                self.masm().movsxbl(RAX, RAX);
            }
            ArchOpcode::AtomicAddUint8 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movb(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().addl::<Register, Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxbl::<Register>(RAX, RAX);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movb(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().addq::<Register, Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxbq_register(RAX, RAX);
                }
            },
            ArchOpcode::AtomicAddInt16 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().movw(RAX, i.memory_operand_usize(1));
                self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                self.masm().addl::<Register, Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                self.masm().movsxwl(RAX, RAX);
            }
            ArchOpcode::AtomicAddUint16 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movw(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().addl::<Register, Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxwl_register(RAX, RAX);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movw(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().addq::<Register, Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxwq::<Register>(RAX, RAX);
                }
            },
            ArchOpcode::AtomicAddWord32 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movl::<Register, Operand>(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().addl::<Register, Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgl(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movl::<Register, Operand>(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().addq::<Register, Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgl(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                }
            },
            ArchOpcode::X64Word64AtomicAddUint64 => {
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                Assembler::movq::<Register, Operand>(&*self.masm(), RAX, i.memory_operand_usize(1));
                Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                self.masm().addq::<Register, Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgq(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
            }
            ArchOpcode::AtomicSubInt8 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().movb(RAX, i.memory_operand_usize(1));
                self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                self.masm().subl::<Register, Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                self.masm().movsxbl(RAX, RAX);
            }
            ArchOpcode::AtomicSubUint8 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movb(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().subl::<Register, Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxbl::<Register>(RAX, RAX);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movb(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().subq_ps::<Register, Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxbq_register(RAX, RAX);
                }
            },
            ArchOpcode::AtomicSubInt16 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().movw(RAX, i.memory_operand_usize(1));
                self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                self.masm().subl::<Register, Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                self.masm().movsxwl(RAX, RAX);
            }
            ArchOpcode::AtomicSubUint16 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movw(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().subl::<Register, Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxwl_register(RAX, RAX);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movw(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().subq_ps::<Register, Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxwq::<Register>(RAX, RAX);
                }
            },
            ArchOpcode::AtomicSubWord32 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movl::<Register, Operand>(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().subl::<Register, Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgl(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movl::<Register, Operand>(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().subq_ps::<Register, Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgl(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                }
            },
            ArchOpcode::X64Word64AtomicSubUint64 => {
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                Assembler::movq::<Register, Operand>(&*self.masm(), RAX, i.memory_operand_usize(1));
                Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                self.masm().subq_ps::<Register, Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgq(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
            }
            ArchOpcode::AtomicAndInt8 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().movb(RAX, i.memory_operand_usize(1));
                self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                self.masm().andl_register::<Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                self.masm().movsxbl(RAX, RAX);
            }
            ArchOpcode::AtomicAndUint8 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movb(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().andl_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxbl::<Register>(RAX, RAX);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movb(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().andq_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxbq_register(RAX, RAX);
                }
            },
            ArchOpcode::AtomicAndInt16 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().movw(RAX, i.memory_operand_usize(1));
                self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                self.masm().andl_register::<Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                self.masm().movsxwl(RAX, RAX);
            }
            ArchOpcode::AtomicAndUint16 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movw(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().andl_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxwl_register(RAX, RAX);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movw(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().andq_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxwq::<Register>(RAX, RAX);
                }
            },
            ArchOpcode::AtomicAndWord32 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movl::<Register, Operand>(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().andl_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgl(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movl::<Register, Operand>(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().andq_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgl(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                }
            },
            ArchOpcode::X64Word64AtomicAndUint64 => {
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                Assembler::movq::<Register, Operand>(&*self.masm(), RAX, i.memory_operand_usize(1));
                Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                self.masm().andq_register::<Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgq(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
            }
            ArchOpcode::AtomicOrInt8 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().movb(RAX, i.memory_operand_usize(1));
                self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                self.masm().orl_register::<Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                self.masm().movsxbl(RAX, RAX);
            }
            ArchOpcode::AtomicOrUint8 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movb(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().orl_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxbl::<Register>(RAX, RAX);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movb(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().orq_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxbq_register(RAX, RAX);
                }
            },
            ArchOpcode::AtomicOrInt16 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().movw(RAX, i.memory_operand_usize(1));
                self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                self.masm().orl_register::<Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                self.masm().movsxwl(RAX, RAX);
            }
            ArchOpcode::AtomicOrUint16 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movw(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().orl_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxwl_register(RAX, RAX);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movw(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().orq_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxwq::<Register>(RAX, RAX);
                }
            },
            ArchOpcode::AtomicOrWord32 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movl::<Register, Operand>(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().orl_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgl(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movl::<Register, Operand>(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().orq_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgl(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                }
            },
            ArchOpcode::X64Word64AtomicOrUint64 => {
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                Assembler::movq::<Register, Operand>(&*self.masm(), RAX, i.memory_operand_usize(1));
                Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                self.masm().orq_register::<Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgq(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
            }
            ArchOpcode::AtomicXorInt8 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().movb(RAX, i.memory_operand_usize(1));
                self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                self.masm().xorl_register::<Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                self.masm().movsxbl(RAX, RAX);
            }
            ArchOpcode::AtomicXorUint8 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movb(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().xorl_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxbl::<Register>(RAX, RAX);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movb(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().xorq_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgb(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxbq_register(RAX, RAX);
                }
            },
            ArchOpcode::AtomicXorInt16 => {
                rt::dcheck!(matches!(AtomicWidthField::decode(opcode), AtomicWidth::Word32));
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().movw(RAX, i.memory_operand_usize(1));
                self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                self.masm().xorl_register::<Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                self.masm().movsxwl(RAX, RAX);
            }
            ArchOpcode::AtomicXorUint16 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movw(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().xorl_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxwl_register(RAX, RAX);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movw(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().xorq_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgw(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                    self.masm().movzxwq::<Register>(RAX, RAX);
                }
            },
            ArchOpcode::AtomicXorWord32 => match AtomicWidthField::decode(opcode) {
                AtomicWidth::Word32 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movl::<Register, Operand>(RAX, i.memory_operand_usize(1));
                    self.masm().movl::<Register, Register>(i.temp_register(0), RAX);
                    self.masm().xorl_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgl(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                }
                AtomicWidth::Word64 => {
                    let mut binop = Label::new();
                    self.masm().bind(binop.p());
                    record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                    self.masm().movl::<Register, Operand>(RAX, i.memory_operand_usize(1));
                    Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                    self.masm().xorq_register::<Register>(i.temp_register(0), i.input_register(0));
                    self.masm().lock();
                    self.masm().cmpxchgl(i.memory_operand_usize(1), i.temp_register(0));
                    self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
                }
            },
            ArchOpcode::X64Word64AtomicXorUint64 => {
                let mut binop = Label::new();
                self.masm().bind(binop.p());
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                Assembler::movq::<Register, Operand>(&*self.masm(), RAX, i.memory_operand_usize(1));
                Assembler::movq::<Register, Register>(&*self.masm(), i.temp_register(0), RAX);
                self.masm().xorq_register::<Register>(i.temp_register(0), i.input_register(0));
                self.masm().lock();
                self.masm().cmpxchgq(i.memory_operand_usize(1), i.temp_register(0));
                self.masm().j(Condition::NotEqual, binop.p(), LabelDistance::Far);
            }
            ArchOpcode::AtomicLoadInt8
            | ArchOpcode::AtomicLoadUint8
            | ArchOpcode::AtomicLoadInt16
            | ArchOpcode::AtomicLoadUint16
            | ArchOpcode::AtomicLoadWord32 => {
                // Won't be generated by instruction selector.
                unreachable!();
            }
            ArchOpcode::X64I32x8DotI16x16S => {
                self.masm().vpmaddwd_ymm_register(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    i.input_simd256_register(1),
                );
            }
            ArchOpcode::X64S256Load8Splat => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().vpbroadcastb::<Operand>(i.output_simd256_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S256Load16Splat => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().vpbroadcastw::<Operand>(i.output_simd256_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S256Load32Splat => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().vbroadcastss_ymm_register(i.output_simd256_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S256Load64Splat => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().vbroadcastsd(i.output_simd256_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64Movdqu256 => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                if instr.has_output() {
                    self.masm().vmovdqu_ymm_register(i.output_simd256_register(), i.memory_operand_usize(0));
                } else {
                    let mut index: usize = 0;
                    let operand = i.memory_operand(index.p());
                    self.masm().vmovdqu_operand_ymm_register(operand, i.input_simd256_register(index));
                }
            }
            ArchOpcode::X64I16x16SConvertI32x8 => {
                let dst = i.output_simd256_register();
                self.masm().vpackssdw_ymm_register(dst, i.input_simd256_register(0), i.input_simd256_register(1));
            }
            ArchOpcode::X64I16x16UConvertI32x8 => {
                let dst = i.output_simd256_register();
                self.masm().vpackusdw_ymm_register(dst, i.input_simd256_register(0), i.input_simd256_register(1));
            }
            ArchOpcode::X64I8x32SConvertI16x16 => {
                let dst = i.output_simd256_register();
                self.masm().vpacksswb_ymm_register(dst, i.input_simd256_register(0), i.input_simd256_register(1));
            }
            ArchOpcode::X64I8x32UConvertI16x16 => {
                let dst = i.output_simd256_register();
                self.masm().vpackuswb_ymm_register(dst, i.input_simd256_register(0), i.input_simd256_register(1));
            }
            ArchOpcode::X64I64x4ExtMulI32x4S => {
                self.masm().i64x4_ext_mul(
                    i.output_simd256_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_SIMD256_REG,
                    /* is_signed= */ true,
                );
            }
            ArchOpcode::X64I64x4ExtMulI32x4U => {
                self.masm().i64x4_ext_mul(
                    i.output_simd256_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_SIMD256_REG,
                    /* is_signed= */ false,
                );
            }
            ArchOpcode::X64I64x4MulEvenI32x8S => {
                self.masm().vpmuldq_ymm_register(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    i.input_simd256_register(1),
                );
            }
            ArchOpcode::X64I64x4MulEvenI32x8U => {
                self.masm().vpmuludq_ymm_register(
                    i.output_simd256_register(),
                    i.input_simd256_register(0),
                    i.input_simd256_register(1),
                );
            }
            ArchOpcode::X64I32x8ExtMulI16x8S => {
                self.masm().i32x8_ext_mul(
                    i.output_simd256_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_SIMD256_REG,
                    /* is_signed= */ true,
                );
            }
            ArchOpcode::X64I32x8ExtMulI16x8U => {
                self.masm().i32x8_ext_mul(
                    i.output_simd256_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_SIMD256_REG,
                    /* is_signed= */ false,
                );
            }
            ArchOpcode::X64I16x16ExtMulI8x16S => {
                self.masm().i16x16_ext_mul(
                    i.output_simd256_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_SIMD256_REG,
                    /* is_signed= */ true,
                );
            }
            ArchOpcode::X64I16x16ExtMulI8x16U => {
                self.masm().i16x16_ext_mul(
                    i.output_simd256_register(),
                    i.input_simd128_register(0),
                    i.input_simd128_register(1),
                    SCRATCH_SIMD256_REG,
                    /* is_signed= */ false,
                );
            }
            ArchOpcode::X64S256Load8x16S => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().vpmovsxbw_ymm_register(i.output_simd256_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S256Load8x16U => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().vpmovzxbw_ymm_register(i.output_simd256_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S256Load8x8U => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().vpmovzxbd_ymm_register(i.output_simd256_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S256Load16x8S => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().vpmovsxwd_ymm_register(i.output_simd256_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S256Load16x8U => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().vpmovzxwd_ymm_register(i.output_simd256_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S256Load32x4S => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().vpmovsxdq_ymm_register(i.output_simd256_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S256Load32x4U => {
                record_trap_info_if_needed(self.zone(), self.p(), opcode, instr, self.masm().pc_offset());
                self.masm().vpmovzxdq_ymm_register(i.output_simd256_register(), i.memory_operand_usize(0));
            }
            ArchOpcode::X64S256Const => {
                // Emit code for generic constants as all zeros, or ones cases will be
                // handled separately by the selector.
                let value = rt::room!(array<usize, 4>);
                for j in 0..4i32 {
                    *value.index_mut(j as usize).m() =
                        make_uint64(i.input_uint32((2 * j + 1) as usize), i.input_uint32((2 * j) as usize));
                }
                self.masm().vmovdqa_ymm_register(
                    i.output_simd256_register(),
                    Operand::new(self.add_simd256_constant(value.p()), 0),
                );
            }
            ArchOpcode::X64ExtractF128 => {
                let lane = i.input_int8(1) as u8;
                self.masm().vextractf128(i.output_simd128_register(), i.input_simd256_register(0), lane);
            }
            ArchOpcode::X64InsertI128 => {
                let imm = i.input_int8(2) as u8;
                let input0 = instr.input_at_mut(0);
                if input0.is_simd128_register() {
                    self.masm().vinserti128(
                        i.output_simd256_register(),
                        YMMRegister::from_xmm(i.input_simd128_register(0)),
                        i.input_simd128_register(1),
                        imm,
                    );
                } else {
                    rt::dcheck!(instr.input_at_mut(0).is_simd256_register());
                    self.masm().vinserti128(
                        i.output_simd256_register(),
                        i.input_simd256_register(0),
                        i.input_simd128_register(1),
                        imm,
                    );
                }
            }
        }
        CodeGenResult::Success
    }
}

#[inline]
pub unsafe fn flags_condition_to_condition(condition: FlagsCondition) -> Condition {
    match condition {
        FlagsCondition::UnorderedEqual | FlagsCondition::Equal => return Condition::Equal,
        FlagsCondition::UnorderedNotEqual | FlagsCondition::NotEqual => return Condition::NotEqual,
        FlagsCondition::SignedLessThan => return Condition::Less,
        FlagsCondition::SignedGreaterThanOrEqual => return Condition::GreaterEqual,
        FlagsCondition::SignedLessThanOrEqual => return Condition::LessEqual,
        FlagsCondition::SignedGreaterThan => return Condition::Greater,
        FlagsCondition::UnsignedLessThan => return Condition::Below,
        FlagsCondition::UnsignedGreaterThanOrEqual => return Condition::AboveEqual,
        FlagsCondition::UnsignedLessThanOrEqual => return Condition::BelowEqual,
        FlagsCondition::UnsignedGreaterThan => return Condition::Above,
        FlagsCondition::Overflow => return Condition::Overflow,
        FlagsCondition::NotOverflow => return Condition::NoOverflow,
        FlagsCondition::IsNaN => return Condition::ParityEven,
        FlagsCondition::IsNotNaN => return Condition::ParityOdd,
        _ => {}
    }
    unreachable!()
}

impl CodeGenerator {
    /// Assembles branches after this instruction.
    pub unsafe fn assemble_arch_branch(&self, instr: Ptr<Instruction>, branch: Ptr<BranchInfo>) {
        let flabel_distance: LabelDistance = if branch.fallthru { LabelDistance::Near } else { LabelDistance::Far };
        let tlabel = branch.true_label;
        let flabel = branch.false_label;
        if CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION) {
            if matches!(branch.condition, FlagsCondition::UnorderedEqual) {
                self.masm().aligned_j(flags_condition_to_condition(FlagsCondition::IsNaN), flabel, flabel_distance);
            } else if matches!(branch.condition, FlagsCondition::UnorderedNotEqual) {
                self.masm().aligned_j(flags_condition_to_condition(FlagsCondition::IsNaN), tlabel, LabelDistance::Far);
            }
            self.masm().aligned_j(flags_condition_to_condition(branch.condition), tlabel, LabelDistance::Far);
            if !branch.fallthru {
                self.masm().aligned_jmp(flabel, flabel_distance);
            }
        } else {
            if matches!(branch.condition, FlagsCondition::UnorderedEqual) {
                self.masm().j(flags_condition_to_condition(FlagsCondition::IsNaN), flabel, flabel_distance);
            } else if matches!(branch.condition, FlagsCondition::UnorderedNotEqual) {
                self.masm().j(flags_condition_to_condition(FlagsCondition::IsNaN), tlabel, LabelDistance::Far);
            }
            self.masm().j(flags_condition_to_condition(branch.condition), tlabel, LabelDistance::Far);
            if !branch.fallthru {
                self.masm().jmp(flabel, flabel_distance);
            }
        }
    }

    /// Generates special branch for deoptimization condition.
    pub unsafe fn assemble_arch_deopt_branch(&self, instr: Ptr<Instruction>, branch: Ptr<BranchInfo>) {
        let flabel_distance: LabelDistance = if branch.fallthru { LabelDistance::Near } else { LabelDistance::Far };
        let mut tlabel = branch.true_label;
        let flabel = branch.false_label;
        let mut nodeopt = Label::new();
        if matches!(branch.condition, FlagsCondition::Overflow) && OutOfLineRestoreInput::is_needed(instr) {
            tlabel = self.zone().make_out_of_line_restore_input(self.p(), instr, tlabel).entry();
        }
        if CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION) {
            if matches!(branch.condition, FlagsCondition::UnorderedEqual) {
                self.masm().aligned_j(flags_condition_to_condition(FlagsCondition::IsNaN), flabel, flabel_distance);
            } else if matches!(branch.condition, FlagsCondition::UnorderedNotEqual) {
                self.masm().aligned_j(flags_condition_to_condition(FlagsCondition::IsNaN), tlabel, LabelDistance::Far);
            }
            self.masm().aligned_j(flags_condition_to_condition(branch.condition), tlabel, LabelDistance::Far);
        } else {
            if matches!(branch.condition, FlagsCondition::UnorderedEqual) {
                self.masm().j(flags_condition_to_condition(FlagsCondition::IsNaN), flabel, flabel_distance);
            } else if matches!(branch.condition, FlagsCondition::UnorderedNotEqual) {
                self.masm().j(flags_condition_to_condition(FlagsCondition::IsNaN), tlabel, LabelDistance::Far);
            }
            self.masm().j(flags_condition_to_condition(branch.condition), tlabel, LabelDistance::Far);
        }
        if V8_FLAGS.deopt_every_n_times.to_value() > 0 {
            let counter = ExternalReference::create(IsolateFieldId::StressDeoptCount);
            // pushfq / popfq to avoid modifying flags.
            self.masm().pushfq();
            self.masm().decl::<Operand>(
                self.masm().external_reference_as_operand_external_reference(counter, SCRATCH_REGISTER),
            );
            self.masm().j(Condition::NOT_ZERO, nodeopt.p(), LabelDistance::Near);
            self.masm().record_comment(
                string_view::of(c"--deopt-every-n-times hit, jump to eager deopt"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_871_VALUE.p() }),
            );
            self.masm().popfq();
            self.masm().movl::<Operand, Immediate>(
                self.masm().external_reference_as_operand_external_reference(counter, SCRATCH_REGISTER),
                Immediate::new(V8_FLAGS.deopt_every_n_times.value()),
            );
            self.masm().jmp(tlabel, LabelDistance::Far);
            self.masm().bind(nodeopt.p());
            self.masm().popfq();
        }
        if !branch.fallthru {
            if CpuFeatures::is_supported(CpuFeature::INTEL_JCC_ERRATUM_MITIGATION) {
                self.masm().aligned_jmp(flabel, flabel_distance);
            } else {
                self.masm().jmp(flabel, flabel_distance);
            }
        }
    }

    pub unsafe fn assemble_arch_jump_regardless_of_assembly_order(&self, target: RpoNumber) {
        self.masm().jmp(self.get_label(target), LabelDistance::Far);
    }

    pub unsafe fn assemble_arch_trap(&self, instr: Ptr<Instruction>, condition: FlagsCondition) {
        let ool = self.zone().make_wasm_out_of_line_trap(self.p(), instr);
        let tlabel = ool.entry();
        let mut end = Label::new();
        if matches!(condition, FlagsCondition::UnorderedEqual) {
            self.masm().j(flags_condition_to_condition(FlagsCondition::IsNaN), end.p(), LabelDistance::Near);
        } else if matches!(condition, FlagsCondition::UnorderedNotEqual) {
            self.masm().j(flags_condition_to_condition(FlagsCondition::IsNaN), tlabel, LabelDistance::Far);
        }
        self.masm().j(flags_condition_to_condition(condition), tlabel, LabelDistance::Far);
        self.masm().bind(end.p());
    }

    /// Assembles boolean materializations after this instruction.
    pub unsafe fn assemble_arch_boolean(&self, instr: Ptr<Instruction>, condition: FlagsCondition) {
        let i = X64OperandConverter::new(self.p(), instr);
        let mut done = Label::new();
        // Materialize a full 64-bit 1 or 0 value. The result register is always the
        // last output of the instruction.
        let mut check = Label::new();
        rt::dcheck!(0 != instr.output_count());
        let reg = i.output_register(instr.output_count().wrapping_sub(1));
        if matches!(condition, FlagsCondition::UnorderedEqual) {
            self.masm().j(Condition::ParityOdd, check.p(), LabelDistance::Near);
            self.masm().move_(reg, 0);
            self.masm().jmp(done.p(), LabelDistance::Near);
        } else if matches!(condition, FlagsCondition::UnorderedNotEqual) {
            self.masm().j(Condition::ParityOdd, check.p(), LabelDistance::Near);
            self.masm().move_(reg, 1);
            self.masm().jmp(done.p(), LabelDistance::Near);
        }
        self.masm().bind(check.p());
        if use_apx_setzucc() {
            self.masm().setzucc(flags_condition_to_condition(condition), reg);
        } else {
            self.masm().setcc(flags_condition_to_condition(condition), reg);
            if !should_clear_output_register_before_instruction(self.p(), instr) {
                self.masm().movzxbl::<Register>(reg, reg);
            }
        }
        self.masm().bind(done.p());
    }

    pub unsafe fn assemble_arch_conditional_trap(&self, instr: Ptr<Instruction>, condition: FlagsCondition) {
        unreachable!()
    }

    pub unsafe fn assemble_arch_conditional_branch(&self, instr: Ptr<Instruction>, branch: Ptr<BranchInfo>) {
        unreachable!()
    }

    pub unsafe fn assemble_arch_binary_search_switch_range(
        &self,
        input: Register,
        def_block: RpoNumber,
        mut begin: Ptr<pair<i32, Ptr<Label>>>,
        end: Ptr<pair<i32, Ptr<Label>>>,
        last_cmp_value: Ptr<optional_2<i32>>,
    ) {
        if rt::ptr_diff(end, begin) < Self::BINARY_SEARCH_SWITCH_MINIMAL_CASES as isize {
            if last_cmp_value.to_bool() && *(*last_cmp_value).deref_mut() == begin.first {
                // No need to do another repeat cmp.
                self.masm().j(Condition::Equal, begin.second, LabelDistance::Far);
                begin = begin.add(1);
            }
            while begin != end {
                self.masm().jump_if_equal(input, begin.first, begin.second);
                begin = begin.add(1);
            }
            self.assemble_arch_jump_regardless_of_assembly_order(def_block);
            return;
        }
        let middle = begin.offset(rt::ptr_diff(end, begin) / 2);
        let mut less_label = Label::new();
        self.masm().jump_if_less_than(input, middle.first, less_label.p());
        last_cmp_value.assign_move(Ptr::to(&mut optional_2::from_value_2(middle.first)));
        self.assemble_arch_binary_search_switch_range(input, def_block, middle, end, last_cmp_value);
        self.masm().bind(less_label.p());
        self.assemble_arch_binary_search_switch_range(input, def_block, begin, middle, last_cmp_value);
    }

    pub unsafe fn assemble_arch_binary_search_switch(&self, instr: Ptr<Instruction>) {
        let i = X64OperandConverter::new(self.p(), instr);
        let input = i.input_register(0);
        rt::scoped!(VectorI32PairLabel, cases = VectorI32PairLabel::new());
        let mut index: usize = 2;
        while index < instr.input_count() {
            cases.push_back_move(pair::with_u1(i.input_int32(index), self.get_label(i.input_rpo(index + 1))));
            index = index.wrapping_add(2);
        }
        let mut last_cmp_value = optional_2::<i32>::new();
        self.assemble_arch_binary_search_switch_range(
            input,
            i.input_rpo(1),
            cases.data_mut(),
            cases.data_mut().add(cases.size()),
            last_cmp_value.p(),
        );
    }

    pub unsafe fn assemble_arch_table_switch(&self, instr: Ptr<Instruction>) {
        let i = X64OperandConverter::new(self.p(), instr);
        let input = i.input_register(0);
        let case_count = instr.input_count().wrapping_sub(2) as i32;
        let cases = self.zone().allocate_vector::<Ptr<Label>>(case_count as usize);
        for index in 0..case_count {
            *cases.index(index as usize).m() = self.get_label(i.input_rpo(index.wrapping_add(2) as usize));
        }
        let table = self.add_jump_table(cases);
        self.masm().cmpl::<Register, Immediate>(input, Immediate::new(case_count));
        self.masm().j(Condition::AboveEqual, self.get_label(i.input_rpo(1)), LabelDistance::Far);
        self.masm().leaq(SCRATCH_REGISTER, Operand::new(table, 0));
        if Builtins::IsBuiltinId(self.masm.builtin()) {
            // For builtins, the value in the table is 'target_address - table_address'
            // (4 bytes) Load the value in the table with index.
            // value = [table +index*4]
            self.masm().movsxlq_operand(input, {
                rt::local!(v = Operand::construct_with_index(SCRATCH_REGISTER, input, ScaleFactor::Times4, 0));
                *v
            });
            // Calculate the absolute address of target:
            // target = table + (target - table)
            self.masm().addq::<Register, Register>(input, SCRATCH_REGISTER);
            // Jump to the target.

            // Add the notrack prefix to disable landing pad enforcement.
            self.masm().jmp_register(input, /* notrack= */ true);
        } else {
            // For non builtins, the value in the table is 'target_address' (8 bytes)
            // jmp [table + index*8]
            self.masm().jmp_operand(
                {
                    rt::local!(v = Operand::construct_with_index(SCRATCH_REGISTER, input, ScaleFactor::Times8, 0));
                    *v
                },
                /* notrack= */ true,
            );
        }
    }

    pub unsafe fn assemble_arch_select(&self, instr: Ptr<Instruction>, condition: FlagsCondition) {
        let i = X64OperandConverter::new(self.p(), instr);
        let rep = LocationOperand::cast_mut(instr.output_at_mut(0)).representation();
        let cc = flags_condition_to_condition(condition);
        let use_apx_cmovcc = assembler_x64::use_apx_cmovcc();
        let false_value_index = instr.input_count().wrapping_sub(2);
        let last_input = instr.input_count().wrapping_sub(1);
        // UnorderedNotEqual can be implemented more efficiently than
        // UnorderedEqual. As the OR of two flags, it can be done with just two
        // cmovs. If the condition was originally a UnorderedEqual, expect the
        // instruction selector to have inverted it and swapped the input.
        rt::dcheck!(!matches!(condition, FlagsCondition::UnorderedEqual));
        if matches!(rep, MachineRepresentation::Word32) {
            if has_register_input(instr, last_input) {
                if use_apx_cmovcc {
                    self.masm().cfcmovl_register(
                        cc,
                        i.output_register(0),
                        i.input_register(false_value_index),
                        i.input_register(last_input),
                    );
                    if matches!(condition, FlagsCondition::UnorderedNotEqual) {
                        self.masm().cfcmovl_register(
                            Condition::ParityEven,
                            i.output_register(0),
                            i.output_register(0),
                            i.input_register(last_input),
                        );
                    }
                } else {
                    self.masm().cmovl(cc, i.output_register(0), i.input_register(last_input));
                    if matches!(condition, FlagsCondition::UnorderedNotEqual) {
                        self.masm().cmovl(Condition::ParityEven, i.output_register(0), i.input_register(last_input));
                    }
                }
            } else if use_apx_cmovcc {
                self.masm().cfcmovl(
                    cc,
                    i.output_register(0),
                    i.input_register(false_value_index),
                    i.input_operand(last_input, 0),
                );
                if matches!(condition, FlagsCondition::UnorderedNotEqual) {
                    self.masm().cfcmovl(
                        Condition::ParityEven,
                        i.output_register(0),
                        i.output_register(0),
                        i.input_operand(last_input, 0),
                    );
                }
            } else {
                self.masm().cmovl_operand(cc, i.output_register(0), i.input_operand(last_input, 0));
                if matches!(condition, FlagsCondition::UnorderedNotEqual) {
                    self.masm().cmovl_operand(
                        Condition::ParityEven,
                        i.output_register(0),
                        i.input_operand(last_input, 0),
                    );
                }
            }
        } else if has_register_input(instr, last_input) {
            if use_apx_cmovcc {
                self.masm().cfcmovq_register(
                    cc,
                    i.output_register(0),
                    i.input_register(false_value_index),
                    i.input_register(last_input),
                );
                if matches!(condition, FlagsCondition::UnorderedNotEqual) {
                    self.masm().cfcmovq_register(
                        Condition::ParityEven,
                        i.output_register(0),
                        i.input_register(false_value_index),
                        i.input_register(last_input),
                    );
                }
            } else {
                self.masm().cmovq(cc, i.output_register(0), i.input_register(last_input));
                if matches!(condition, FlagsCondition::UnorderedNotEqual) {
                    self.masm().cmovq(Condition::ParityEven, i.output_register(0), i.input_register(last_input));
                }
            }
        } else if use_apx_cmovcc {
            self.masm().cfcmovq(
                cc,
                i.output_register(0),
                i.input_register(false_value_index),
                i.input_operand(last_input, 0),
            );
            if matches!(condition, FlagsCondition::UnorderedNotEqual) {
                self.masm().cfcmovq(
                    Condition::ParityEven,
                    i.output_register(0),
                    i.input_register(false_value_index),
                    i.input_operand(last_input, 0),
                );
            }
        } else {
            self.masm().cmovq_operand(cc, i.output_register(0), i.input_operand(last_input, 0));
            if matches!(condition, FlagsCondition::UnorderedNotEqual) {
                self.masm().cmovq_operand(Condition::ParityEven, i.output_register(0), i.input_operand(last_input, 0));
            }
        }
    }
}

pub const QUAD_WORD_SIZE: i32 = 16;

impl CodeGenerator {
    /// Architecture - specific frame finalization.
    pub unsafe fn finish_frame(&self, frame: Ptr<Frame>) {
        let call_descriptor = self.linkage().get_incoming_descriptor();
        let saves_fp = call_descriptor.callee_saved_fp_registers();
        if !saves_fp.is_empty() {
            // Save callee-saved XMM registers.
            frame.align_saved_callee_register_slots(DOUBLE_SIZE);
            let saves_fp_count = saves_fp.count();
            frame.allocate_saved_callee_register_slots(
                (saves_fp_count as i32).wrapping_mul(QUAD_WORD_SIZE / SYSTEM_POINTER_SIZE),
            );
        }
        let saves = call_descriptor.callee_saved_registers();
        if !saves.is_empty() {
            // Save callee-saved registers.
            frame.allocate_saved_callee_register_slots(saves.count() as i32);
        }
    }

    /// Generates an architecture-specific, descriptor-specific prologue
    /// to set up a stack frame.
    pub unsafe fn assemble_construct_frame(&self) {
        rt::dcheck!(self.frame_access_state().has_frame());
        let call_descriptor = self.linkage().get_incoming_descriptor();
        let pc_base = self.masm().pc_offset();
        if call_descriptor.is_c_function_call() {
            self.masm().pushq(RBP);
            Assembler::movq::<Register, Register>(&*self.masm(), RBP, RSP);
            if self.info().get_output_stack_frame_type() == StackFrame::C_WASM_ENTRY {
                self.masm().push_immediate(Immediate::new(StackFrame::type_to_marker(StackFrame::C_WASM_ENTRY)));
                // Reserve stack space for saving the c_entry_fp later.
                self.masm().allocate_stack_space_i32(SYSTEM_POINTER_SIZE);
            }
        } else if call_descriptor.is_js_function_call() {
            self.masm().prologue();
        } else {
            self.masm().stub_prologue(self.info().get_output_stack_frame_type());
            if call_descriptor.is_any_wasm_function_call()
                || call_descriptor.is_wasm_import_wrapper()
                || call_descriptor.is_wasm_capi_function()
            {
                // For import wrappers and C-API functions, this stack slot is only used
                // for printing stack traces in V8. Also, it holds a WasmImportData
                // instead of the trusted instance data, which is taken care of in the
                // frames accessors.
                self.masm().pushq(WASM_IMPLICIT_ARG_REGISTER);
            }
            if call_descriptor.is_wasm_capi_function() {
                // Reserve space for saving the PC later.
                self.masm().allocate_stack_space_i32(SYSTEM_POINTER_SIZE);
            }
        }
        self.unwinding_info_writer.mark_frame_constructed(pc_base);
        let mut required_slots =
            self.frame().get_total_frame_slot_count().wrapping_sub(self.frame().get_fixed_slot_count());
        if self.info().is_osr() {
            // TurboFan OSR-compiled functions cannot be entered directly.
            self.masm().abort(AbortReason::ShouldNotDirectlyEnterOsrFunction);
            // Unoptimized code jumps directly to this entrypoint while the unoptimized
            // frame is still on the stack. Optimized code uses OSR values directly from
            // the unoptimized frame. Thus, all that needs to be done is to allocate the
            // remaining stack slots.
            self.masm().record_comment(
                string_view::of(c"-- OSR entrypoint --"),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_739_VALUE.p() }),
            );
            self.m().osr_pc_offset = self.masm().pc_offset();
            let expected_frame_size = (self.osr_helper().unoptimized_frame_slots() as u32)
                .wrapping_mul(SYSTEM_POINTER_SIZE as u32)
                .wrapping_add(StandardFrameConstants::FIXED_FRAME_SIZE_FROM_FP as u32);
            self.masm().leaq(SCRATCH_REGISTER, {
                rt::local!(v = Operand::construct(RSP, expected_frame_size as i32));
                *v
            });
            Assembler::cmpq::<Register, Register>(&*self.masm(), SCRATCH_REGISTER, RBP);
            self.masm().sbx_check(Condition::Equal, AbortReason::OsrUnexpectedStackSize);
            required_slots = required_slots.wrapping_sub(self.osr_helper().unoptimized_frame_slots() as i32);
        }
        let saves = call_descriptor.callee_saved_registers();
        let saves_fp = call_descriptor.callee_saved_fp_registers();
        let is_js_to_wasm = matches!(self.code_kind(), CodeKind::JS_TO_WASM_FUNCTION);
        rt::dcheck!(required_slots >= 0);
        let stack_space = (required_slots as usize)
            .wrapping_mul(SYSTEM_POINTER_SIZE as usize)
            .wrapping_add(self.get_stack_check_offset() as usize);
        if is_js_to_wasm || (self.info().is_wasm() && stack_space > (4 * KB) as usize) {
            // For WebAssembly functions with big frames we have to do the stack
            // overflow check before we allocate the frame slots. Otherwise we may not
            // have enough space on the stack to call the runtime for the stack
            // overflow.
            // For compiled JS-to-Wasm wrappers, we unconditionally emit a stack check
            // here because they are entered directly from JavaScript without an
            // Ignition bytecode stack check, and may be invoked near stack exhaustion.
            let mut done = Label::new();
            // If the frame is bigger than the stack, we throw the stack overflow
            // exception unconditionally. Thereby we can avoid the integer overflow
            // check in the condition code.
            if stack_space < (V8_FLAGS.stack_size.to_value() as usize).wrapping_mul(KB as usize) {
                if stack_space == 0 {
                    Assembler::cmpq::<Register, Operand>(
                        &*self.masm(),
                        RSP,
                        self.masm().stack_limit_as_operand(StackLimitKind::RealStackLimit),
                    );
                } else {
                    Assembler::movq::<Register, Operand>(
                        &*self.masm(),
                        SCRATCH_REGISTER,
                        self.masm().stack_limit_as_operand(StackLimitKind::RealStackLimit),
                    );
                    self.masm().addq::<Register, Immediate>(SCRATCH_REGISTER, Immediate::new(stack_space as i32));
                    Assembler::cmpq::<Register, Register>(&*self.masm(), RSP, SCRATCH_REGISTER);
                }
                // With 16-byte stack alignment, the slow path below may be a few bytes
                // longer (padding around the calls), so don't rely on a near jump.
                self.masm().j(Condition::AboveEqual, done.p(), LabelDistance::Near);
            }
            // rsp is only aligned here if the fixed frame header below rbp
            // that the prologue pushed above has an even number of slots. That is the
            // case for wasm frames,  but not for JS-to-wasm wrappers, which use the JS
            // frame header. Push a padding slot for the calls below in that case.
            let pad_for_stack_check_call = false;
            if pad_for_stack_check_call {
                self.masm().allocate_stack_space_i32(SYSTEM_POINTER_SIZE);
            }
            if is_js_to_wasm {
                self.masm().call_runtime(FunctionId::ThrowStackOverflow);
                // record_safepoint_without_tagged_slots is safe here because no tagged spill
                // slots or parameters have been allocated on the stack frame yet.
                self.record_safepoint_without_tagged_slots();
            } else if V8_FLAGS.wasm_growable_stacks.to_value() {
                let regs_to_save = RegListBase::<Register>::new();
                regs_to_save.set(WasmHandleStackOverflowDescriptor::gap_register());
                regs_to_save.set(WasmHandleStackOverflowDescriptor::frame_base_register());
                regs_to_save.set(WasmHandleStackOverflowDescriptor::parameter_slots_size_register());
                for reg in rt::values_in(GP_PARAM_REGISTERS.p()) {
                    regs_to_save.set(reg);
                }
                self.masm().push_all(regs_to_save);
                let fp_regs_to_save = RegListBase::<XMMRegister>::new();
                for reg in rt::values_in(FP_PARAM_REGISTERS.p()) {
                    fp_regs_to_save.set(reg);
                }
                self.masm().push_all_xmm_register(fp_regs_to_save, STACK_SAVED_SAVED_FP_SIZE);
                Assembler::movq::<Register, Immediate>(
                    &*self.masm(),
                    WasmHandleStackOverflowDescriptor::gap_register(),
                    Immediate::new(stack_space as i32),
                );
                Assembler::movq::<Register, Register>(
                    &*self.masm(),
                    WasmHandleStackOverflowDescriptor::frame_base_register(),
                    RBP,
                );
                self.masm().addq::<Register, Immediate>(
                    WasmHandleStackOverflowDescriptor::frame_base_register(),
                    Immediate::new(
                        (call_descriptor.parameter_slot_count() as i32)
                            .wrapping_add(call_descriptor.return_slot_count() as i32)
                            .wrapping_mul(SYSTEM_POINTER_SIZE)
                            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP),
                    ),
                );
                Assembler::movq::<Register, Immediate>(
                    &*self.masm(),
                    WasmHandleStackOverflowDescriptor::parameter_slots_size_register(),
                    Immediate::new((call_descriptor.parameter_slot_count() as i32).wrapping_mul(SYSTEM_POINTER_SIZE)),
                );
                self.masm().near_call(builtin::WasmHandleStackOverflow as isize, RelocInfoMode::WASM_STUB_CALL);
                // If the call successfully grew the stack, we don't expect it to have
                // allocated any heap objects or otherwise triggered any GC.
                // If it was not able to grow the stack, it may have triggered a GC when
                // allocating the stack overflow exception object, but the call did not
                // return in this case.
                // So either way, we can just record an empty safepoint here.
                self.record_safepoint_without_tagged_slots();
                self.masm().pop_all_xmm_register(fp_regs_to_save, STACK_SAVED_SAVED_FP_SIZE);
                self.masm().pop_all(regs_to_save);
                if pad_for_stack_check_call {
                    self.masm().addq::<Register, Immediate>(RSP, Immediate::new(SYSTEM_POINTER_SIZE));
                }
            } else {
                self.masm().near_call(builtin::WasmStackOverflow as isize, RelocInfoMode::WASM_STUB_CALL);
                // The call does not return, hence we can ignore any references and just
                // define an empty safepoint.
                self.record_safepoint_without_tagged_slots();
            }
            self.masm().bind(done.p());
        }
        // Skip callee-saved and return slots, which are created below.
        required_slots = required_slots.wrapping_sub(saves.count() as i32);
        required_slots =
            required_slots.wrapping_sub((saves_fp.count() as i32).wrapping_mul(QUAD_WORD_SIZE / SYSTEM_POINTER_SIZE));
        required_slots = required_slots.wrapping_sub(self.frame().get_return_slot_count());
        if required_slots > 0 {
            self.masm().allocate_stack_space_i32(required_slots.wrapping_mul(SYSTEM_POINTER_SIZE));
        }
        if !saves_fp.is_empty() {
            // Save callee-saved XMM registers.
            let saves_fp_count = saves_fp.count();
            let stack_size = (saves_fp_count as i32).wrapping_mul(QUAD_WORD_SIZE);
            // Adjust the stack pointer.
            self.masm().allocate_stack_space_i32(stack_size);
            // Store the registers on the stack.
            let mut slot_idx: i32 = 0;
            let begin = saves_fp.begin();
            let end = saves_fp.end();
            while begin.ne(end) {
                let reg = begin.deref();
                self.masm().movdqu::<Operand, XMMRegister>(
                    {
                        rt::local!(v = Operand::construct(RSP, QUAD_WORD_SIZE.wrapping_mul(slot_idx)));
                        *v
                    },
                    reg,
                );
                slot_idx = slot_idx.wrapping_add(1);
                begin.inc();
            }
        }
        if !saves.is_empty() {
            // Save callee-saved registers.
            let range = reversed(saves);
            let begin = range.begin_2();
            let end = range.end_2();
            while begin.ne(end) {
                let reg = begin.deref();
                self.masm().pushq(reg);
                begin.inc();
            }
        }
        // Allocate return slots (located after callee-saved).
        if self.frame().get_return_slot_count() > 0 {
            self.masm()
                .allocate_stack_space_i32(self.frame().get_return_slot_count().wrapping_mul(SYSTEM_POINTER_SIZE));
        }
        let range = self.frame().tagged_slots();
        let begin = range.begin();
        let end = range.end();
        while !begin.eq(end.base.p()) {
            let spill_slot = begin.deref();
            let offset = self.frame_access_state().get_frame_offset(spill_slot);
            // DCHECK(offset.from_frame_pointer());
            Assembler::movq::<Operand, Immediate>(
                &*self.masm(),
                {
                    rt::local!(v = Operand::construct(RBP, offset.offset()));
                    *v
                },
                Immediate::new(0),
            );
            begin.inc();
        }
    }

    /// Generates an architecture-specific, descriptor-specific return sequence
    /// to tear down a stack frame.
    pub unsafe fn assemble_return(&self, additional_pop_count: Ptr<InstructionOperand>) {
        let call_descriptor = self.linkage().get_incoming_descriptor();
        clear_upper_halves_if_needed(self.p());
        // Restore registers.
        let saves = call_descriptor.callee_saved_registers();
        if !saves.is_empty() {
            let returns = self.frame().get_return_slot_count();
            if returns != 0 {
                self.masm().addq::<Register, Immediate>(RSP, Immediate::new(returns.wrapping_mul(SYSTEM_POINTER_SIZE)));
            }
            let begin = saves.begin();
            let end = saves.end();
            while begin.ne(end) {
                let reg = begin.deref();
                self.masm().popq(reg);
                begin.inc();
            }
        }
        let saves_fp = call_descriptor.callee_saved_fp_registers();
        if !saves_fp.is_empty() {
            let saves_fp_count = saves_fp.count();
            let stack_size = (saves_fp_count as i32).wrapping_mul(QUAD_WORD_SIZE);
            // Load the registers from the stack.
            let mut slot_idx: i32 = 0;
            let begin = saves_fp.begin();
            let end = saves_fp.end();
            while begin.ne(end) {
                let reg = begin.deref();
                self.masm().movdqu::<XMMRegister, Operand>(reg, {
                    rt::local!(v = Operand::construct(RSP, QUAD_WORD_SIZE.wrapping_mul(slot_idx)));
                    *v
                });
                slot_idx = slot_idx.wrapping_add(1);
                begin.inc();
            }
            // Adjust the stack pointer.
            self.masm().addq::<Register, Immediate>(RSP, Immediate::new(stack_size));
        }
        self.unwinding_info_writer.mark_block_will_exit();
        let g = X64OperandConverter::new(self.p(), Ptr::null());
        let parameter_slots = call_descriptor.parameter_slot_count() as i32;
        // {aditional_pop_count} is only greater than zero if {parameter_slots = 0}.
        // Check RawMachineAssembler::pop_and_return.
        if parameter_slots != 0 {
            // DCHECK_EQ(g.to_constant(additional_pop_count).to_int32(), 0);
            if !additional_pop_count.is_immediate() {
                if FlagValues::DEBUG_CODE.to_value() {
                    Assembler::cmpq::<Register, Immediate>(
                        &*self.masm(),
                        g.to_register(additional_pop_count),
                        Immediate::new(0),
                    );
                }
            }
        }
        // Functions with JS linkage have at least one parameter (the receiver).
        // If {parameter_slots} == 0, it means it is a builtin with
        // kDontAdaptArgumentsSentinel, which takes care of JS arguments popping
        // itself.
        let drop_jsargs =
            parameter_slots != 0 && self.frame_access_state().has_frame() && call_descriptor.is_js_function_call();
        let mut mismatch_return = Label::new();
        if call_descriptor.is_c_function_call() {
            self.assemble_deconstruct_frame();
        } else if self.frame_access_state().has_frame() {
            if additional_pop_count.is_immediate() && g.to_constant(additional_pop_count).to_int32() == 0 {
                // Canonicalize JSFunction return sites for now.
                if self.return_label.is_bound() {
                    // Emit a far jump here can't save code size but may bring some
                    // regression, so we just forward when it is a near jump.
                    let is_near_jump = is_int8(self.return_label.pos().wrapping_sub(self.masm().pc_offset()) as isize);
                    if drop_jsargs || is_near_jump {
                        self.masm().jmp(self.return_label.p(), LabelDistance::Far);
                        return;
                    }
                } else {
                    self.masm().bind(self.return_label.p());
                }
            }
            if drop_jsargs {
                // Compare with the actual argument count while the frame still exists, so
                // that the common case doesn't have to load it.
                Assembler::cmpq::<Operand, Immediate>(
                    &*self.masm(),
                    {
                        rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
                        *v
                    },
                    Immediate::new(parameter_slots),
                );
                self.masm().j(Condition::Greater, mismatch_return.p(), LabelDistance::Near);
            }
            self.assemble_deconstruct_frame();
        }
        if drop_jsargs {
            // We must pop all arguments from the stack (including the receiver).
            // The number of arguments without the receiver is
            // max(argc_reg, parameter_slots-1), and the receiver is added in
            // drop_arguments().
            let argc_reg = RCX;
            let scratch_reg = R10;
            // DCHECK_NE(argc_reg, scratch_reg);
            rt::dcheck!(!call_descriptor.callee_saved_registers().has(scratch_reg));
            rt::dcheck!(!call_descriptor.callee_saved_registers().has(argc_reg));
            // With 16-byte stack alignment, also drop the caller's padding slot (like
            // drop_arguments below and like arm64).
            self.masm().ret_with_bytes_dropped(
                add_argument_padding_slots(parameter_slots).wrapping_mul(SYSTEM_POINTER_SIZE),
                scratch_reg,
            );
            self.masm().bind(mismatch_return.p());
            Assembler::movq::<Register, Operand>(&*self.masm(), argc_reg, {
                rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
                *v
            });
            // Not {assemble_deconstruct_frame}, which would tell the unwinding info again
            // that the frame has gone.
            Assembler::movq::<Register, Register>(&*self.masm(), RSP, RBP);
            self.masm().popq(RBP);
            self.masm().drop_arguments_with_scratch(argc_reg, scratch_reg);
            // We use a return instead of a jump for better return address prediction.
            self.masm().ret();
        } else if additional_pop_count.is_immediate() {
            let scratch_reg = R10;
            rt::dcheck!(!call_descriptor.callee_saved_registers().has(scratch_reg));
            let additional_count = g.to_constant(additional_pop_count).to_int32();
            // With 16-byte stack alignment, the caller pushed a padding slot above an
            // odd number of stack arguments. Like on arm64, the callee drops it.
            let pop_size = add_argument_padding_slots(parameter_slots.wrapping_add(additional_count))
                .wrapping_mul(SYSTEM_POINTER_SIZE) as usize;
            check_le!(pop_size, i32::MAX as usize, c"pop_size <= static_cast<size_t>(std::numeric_limits<int>::max())");
            self.masm().ret_with_bytes_dropped(pop_size as i32, scratch_reg);
        } else {
            let pop_reg = g.to_register(additional_pop_count);
            let scratch_reg: Register = if pop_reg.eq(R10.base) { RCX } else { R10 };
            rt::dcheck!(!call_descriptor.callee_saved_registers().has(scratch_reg));
            rt::dcheck!(!call_descriptor.callee_saved_registers().has(pop_reg));
            let pop_size = parameter_slots.wrapping_mul(SYSTEM_POINTER_SIZE);
            self.masm().pop_return_address_to(scratch_reg);
            self.masm().leaq(RSP, {
                rt::local!(
                    v = Operand::construct_with_index(RSP, pop_reg, ScaleFactor::TIMES_SYSTEM_POINTER_SIZE, pop_size)
                );
                *v
            });
            self.masm().push_return_address_from(scratch_reg);
            self.masm().ret();
        }
    }

    pub unsafe fn finish_code(&self) {
        self.masm().patch_const_pool();
        self.assemble_simd_constants();
    }

    pub unsafe fn prepare_for_deoptimization_exits(&self, exits: Ptr<ZoneDeque<Ptr<DeoptimizationExit>>>) {}

    pub unsafe fn increment_stack_access_counter(
        &self,
        source: Ptr<InstructionOperand>,
        destination: Ptr<InstructionOperand>,
    ) {
        // DCHECK(v8_flags.trace_turbo_stack_accesses);
        if !self.info().is_optimizing() {
            if !self.info().is_wasm() {
                return;
            }
        }
        rt::dcheck!(!self.debug_name.is_null());
        let increment_counter = move |counter: ExternalReference| {
            self.masm().incl::<Operand>(
                self.masm().external_reference_as_operand_external_reference(counter, SCRATCH_REGISTER),
            );
        };
        if source.is_any_stack_slot() {
            increment_counter(ExternalReference::address_of_load_from_stack_count(self.debug_name));
        }
        if destination.is_any_stack_slot() {
            increment_counter(ExternalReference::address_of_store_to_stack_count(self.debug_name));
        }
    }

    pub unsafe fn push(&self, source: Ptr<InstructionOperand>) -> AllocatedOperand {
        let rep = LocationOperand::cast_mut(source).representation();
        let new_slots = element_size_in_pointers(rep);
        let g = X64OperandConverter::new(self.p(), Ptr::null());
        let slot_id = self.frame_access_state().get_sp_slot_count().wrapping_sub(1).wrapping_add(new_slots);
        let mut stack_slot = AllocatedOperand::new(LocationKind::STACK_SLOT, rep, slot_id);
        if source.is_register() {
            self.masm().pushq(g.to_register(source));
            self.frame_access_state().increase_sp_delta(new_slots);
        } else if source.is_stack_slot() || source.is_float_stack_slot() || source.is_double_stack_slot() {
            self.masm().pushq_operand(g.to_operand(source, 0));
            self.frame_access_state().increase_sp_delta(new_slots);
        } else {
            // No push instruction for xmm registers / 128-bit memory operands. Bump
            // the stack pointer and assemble the move.
            self.masm()
                .subq_ps::<Register, Immediate>(RSP, Immediate::new(new_slots.wrapping_mul(SYSTEM_POINTER_SIZE)));
            self.frame_access_state().increase_sp_delta(new_slots);
            self.assemble_move(source, stack_slot.base.base.p());
        }
        self.m().temp_slots = self.temp_slots.wrapping_add(new_slots);
        stack_slot
    }

    pub unsafe fn pop(&self, dest: Ptr<InstructionOperand>, rep: MachineRepresentation) {
        let g = X64OperandConverter::new(self.p(), Ptr::null());
        let dropped_slots = element_size_in_pointers(rep);
        if dest.is_register() {
            self.frame_access_state().increase_sp_delta(dropped_slots.wrapping_neg());
            self.masm().popq(g.to_register(dest));
        } else if (dest.is_stack_slot() || dest.is_float_stack_slot() || dest.is_double_stack_slot())
            && dropped_slots == 1
        {
            self.frame_access_state().increase_sp_delta(-dropped_slots);
            self.masm().popq_operand(g.to_operand(dest, 0));
        } else {
            let slot_id = self.frame_access_state().get_sp_slot_count().wrapping_sub(1);
            let mut stack_slot = AllocatedOperand::new(LocationKind::STACK_SLOT, rep, slot_id);
            self.assemble_move(stack_slot.base.base.p(), dest);
            self.frame_access_state().increase_sp_delta(dropped_slots.wrapping_neg());
            self.masm()
                .addq::<Register, Immediate>(RSP, Immediate::new(dropped_slots.wrapping_mul(SYSTEM_POINTER_SIZE)));
        }
        self.m().temp_slots = self.temp_slots.wrapping_sub(dropped_slots);
        rt::dcheck!(self.temp_slots >= 0);
    }

    pub unsafe fn pop_temp_stack_slots(&self) {
        if self.temp_slots > 0 {
            self.frame_access_state().increase_sp_delta(self.temp_slots.wrapping_neg());
            self.masm()
                .addq::<Register, Immediate>(RSP, Immediate::new(self.temp_slots.wrapping_mul(SYSTEM_POINTER_SIZE)));
            self.m().temp_slots = 0;
        }
    }

    pub unsafe fn move_to_temp_location(&self, source: Ptr<InstructionOperand>, rep: MachineRepresentation) {
        // Must be kept in sync with {move_temp_location_to}.
        rt::dcheck!(!source.is_immediate());
        if (is_floating_point(rep) && !self.move_cycle.pending_double_scratch_register_use)
            || (!is_floating_point(rep) && !self.move_cycle.pending_scratch_register_use)
        {
            // The scratch register for this rep is available.
            let scratch_reg_code =
                if !is_floating_point(rep) { SCRATCH_REGISTER.code() } else { SCRATCH_DOUBLE_REG.code() } as i32;
            let mut scratch = AllocatedOperand::new(LocationKind::REGISTER, rep, scratch_reg_code);
            self.assemble_move(source, scratch.base.base.p());
        } else {
            // The scratch register is blocked by pending moves. Use the stack instead.
            self.push(source);
        }
    }

    pub unsafe fn move_temp_location_to(&self, dest: Ptr<InstructionOperand>, rep: MachineRepresentation) {
        if (is_floating_point(rep) && !self.move_cycle.pending_double_scratch_register_use)
            || (!is_floating_point(rep) && !self.move_cycle.pending_scratch_register_use)
        {
            let scratch_reg_code =
                if !is_floating_point(rep) { SCRATCH_REGISTER.code() } else { SCRATCH_DOUBLE_REG.code() } as i32;
            let mut scratch = AllocatedOperand::new(LocationKind::REGISTER, rep, scratch_reg_code);
            self.assemble_move(scratch.base.base.p(), dest);
        } else {
            self.pop(dest, rep);
        }
        self.m().move_cycle = MoveCycleState::new();
    }

    pub unsafe fn set_pending_move(&self, move_: Ptr<MoveOperands>) {
        let move_type = MoveType::infer_move(move_.source_mut(), move_.destination_mut());
        if matches!(move_type, MoveTypeType::ConstantToStack) {
            let g = X64OperandConverter::new(self.p(), Ptr::null());
            let src = g.to_constant(move_.source_mut());
            if move_.destination_mut().is_stack_slot()
                && (!RelocInfo::is_no_info(src.rmode())
                    || (!matches!(src.type_(), ConstantType::Int32) && !matches!(src.type_(), ConstantType::Int64)))
            {
                self.m().move_cycle.pending_scratch_register_use = true;
            }
        } else if matches!(move_type, MoveTypeType::StackToStack) {
            if move_.source_mut().is_fp_location_operand() {
                self.m().move_cycle.pending_double_scratch_register_use = true;
            } else {
                self.m().move_cycle.pending_scratch_register_use = true;
            }
        }
    }
}

/// When we need only 32 bits, move only 32 bits. Benefits:
/// - Save a byte here and there (depending on the destination
///   register; "movl eax, ..." is smaller than "movq rax, ...").
/// - Safeguard against accidental decompression of compressed slots.
/// We must check both {source} and {destination} to be 32-bit values,
/// because treating 32-bit sources as 64-bit values can be perfectly
/// fine as a result of virtual register renaming (to avoid redundant
/// explicit zero-extensions that also happen implicitly).
pub unsafe fn use32_bit_move(source: Ptr<InstructionOperand>, destination: Ptr<InstructionOperand>) -> bool {
    is32_bit_operand_ptr(source) && is32_bit_operand_ptr(destination)
}

impl CodeGenerator {
    /// Makes the code refer to {object}, like an instruction that has the object
    /// as an operand.
    pub unsafe fn retain_constant(&self, object: Handle_2<HeapObject>) {
        for retained in rt::values(self.retained_constants.begin_mut(), self.retained_constants.end_mut()) {
            if retained.base.is_identical_to_handle_base(object.base) {
                return;
            }
        }
        self.retained_constants.push_back_copy(object.p());
    }

    pub unsafe fn assemble_retained_constants(&self) {
        for object in rt::values(self.retained_constants.begin_mut(), self.retained_constants.end_mut()) {
            self.masm().embed_object(object);
        }
    }

    // ===========================================================================
    // ============== Architecture-specific gap resolver methods. ================
    // ===========================================================================

    /// Interface used by the gap resolver to emit moves and swaps.
    pub unsafe fn assemble_move(&self, source: Ptr<InstructionOperand>, destination: Ptr<InstructionOperand>) {
        let g = X64OperandConverter::new(self.p(), Ptr::null());
        // Helper function to write the given constant to the dst register.
        // If a move type needs the scratch register, this also needs to be recorded
        // in {set_pending_move} to avoid conflicts with the gap resolver.
        let move_constant_to_register = move |dst: Register, src: Constant| {
            match src.type_() {
                ConstantType::Int32 => {
                    let value = src.to_int32();
                    if value == 0 && RelocInfo::is_no_info(src.rmode()) {
                        self.masm().xorl_register::<Register>(dst, dst);
                    } else {
                        self.masm().movl::<Register, Immediate>(dst, Immediate::with_rmode(value, src.rmode()));
                    }
                }
                ConstantType::Int64 => {
                    if RelocInfo::is_no_info(src.rmode()) {
                        self.masm().move_(dst, src.to_int64());
                    } else {
                        Assembler::movq::<Register, Immediate64>(
                            &*self.masm(),
                            dst,
                            Immediate64::with_rmode(src.to_int64(), src.rmode()),
                        );
                    }
                }
                ConstantType::Float32 => {
                    self.masm().move_number(dst, src.to_float32() as f64);
                }
                ConstantType::Float64 => {
                    self.masm().move_number(dst, src.to_float64().value());
                }
                ConstantType::ExternalReference => {
                    self.masm().move_external_reference(dst, src.to_external_reference());
                }
                ConstantType::HeapObject => {
                    let src_object = src.to_heap_object();
                    let mut index = RootIndex::UndefinedValue;
                    if self.is_materializable_from_root(src_object, index.p()) {
                        self.masm().load_root(dst, index);
                    } else {
                        self.masm().move_heap_object(dst, src_object, RelocInfoMode::FULL_EMBEDDED_OBJECT);
                    }
                }
                ConstantType::CompressedHeapObject => {
                    let src_object = src.to_heap_object();
                    let mut index = RootIndex::UndefinedValue;
                    if self.is_materializable_from_root(src_object, index.p()) {
                        self.masm().load_tagged_root(dst, index);
                    } else {
                        self.masm().move_heap_object(dst, src_object, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT);
                    }
                }
                ConstantType::RpoNumber => {
                    // TODO(dcarney): load of labels on x64.
                    unreachable!();
                }
            }
        };
        // Helper function to write the given constant to the stack.
        let move_constant_to_slot = move |dst: Operand, src: Constant| {
            if RelocInfo::is_no_info(src.rmode()) {
                match src.type_() {
                    ConstantType::Int32 => {
                        self.masm().move_operand_isize(dst, src.to_int32() as isize);
                        return;
                    }
                    ConstantType::Int64 => {
                        self.masm().move_operand_isize(dst, src.to_int64());
                        return;
                    }
                    _ => {}
                }
            }
            move_constant_to_register(SCRATCH_REGISTER, src);
            Assembler::movq::<Operand, Register>(&*self.masm(), dst, SCRATCH_REGISTER);
        };
        if V8_FLAGS.trace_turbo_stack_accesses.to_value() {
            self.increment_stack_access_counter(source, destination);
        }
        // Dispatch on the source and destination operand kinds.
        match MoveType::infer_move(source, destination) {
            MoveTypeType::RegisterToRegister => {
                if source.is_register() {
                    rt::dcheck!(destination.is_register());
                    if use32_bit_move(source, destination) {
                        self.masm().movl::<Register, Register>(g.to_register(destination), g.to_register(source));
                    } else {
                        Assembler::movq::<Register, Register>(
                            &*self.masm(),
                            g.to_register(destination),
                            g.to_register(source),
                        );
                    }
                } else {
                    rt::dcheck!(source.is_fp_register());
                    let rep = LocationOperand::cast_mut(source).representation();
                    if matches!(rep, MachineRepresentation::Simd256) {
                        // Whether the ymm source should be used as a xmm.
                        if source.is_simd256_register() && destination.is_simd128_register() {
                            self.masm().vmovapd(g.to_simd128_register(destination), g.to_simd128_register(source));
                        } else {
                            self.masm().vmovapd_ymm_register(
                                g.to_simd256_register(destination),
                                g.to_simd256_register(source),
                            );
                        }
                    } else {
                        self.masm().movapd(g.to_double_register(destination), g.to_double_register(source));
                    }
                }
            }
            MoveTypeType::RegisterToStack => {
                let dst = g.to_operand(destination, 0);
                if source.is_register() {
                    Assembler::movq::<Operand, Register>(&*self.masm(), dst, g.to_register(source));
                } else {
                    rt::dcheck!(source.is_fp_register());
                    let src = g.to_double_register(source);
                    let src_rep = LocationOperand::cast_mut(source).representation();
                    let dst_rep = LocationOperand::cast_mut(destination).representation();
                    let rep: MachineRepresentation =
                        if element_size_in_bytes(dst_rep) < element_size_in_bytes(src_rep) { dst_rep } else { src_rep };
                    if matches!(rep, MachineRepresentation::Simd128) {
                        self.masm().movups::<Operand, XMMRegister>(dst, src);
                    } else if matches!(rep, MachineRepresentation::Simd256) {
                        self.masm().vmovups_operand_operand_ymm_register(dst, g.to_simd256_register(source));
                    } else {
                        self.masm().movsd::<Operand, XMMRegister>(dst, src);
                    }
                }
            }
            MoveTypeType::StackToRegister => {
                let src = g.to_operand(source, 0);
                if source.is_stack_slot() {
                    if use32_bit_move(source, destination) {
                        self.masm().movl::<Register, Operand>(g.to_register(destination), src);
                    } else {
                        Assembler::movq::<Register, Operand>(&*self.masm(), g.to_register(destination), src);
                    }
                } else {
                    rt::dcheck!(source.is_fp_stack_slot());
                    let dst = g.to_double_register(destination);
                    let rep = LocationOperand::cast_mut(source).representation();
                    if matches!(rep, MachineRepresentation::Simd128) {
                        self.masm().movups::<XMMRegister, Operand>(dst, src);
                    } else if matches!(rep, MachineRepresentation::Simd256) {
                        if source.is_simd256_stack_slot() && destination.is_simd128_register() {
                            self.masm().vmovups_operand(g.to_simd128_register(destination), src);
                        } else {
                            self.masm().vmovups_ymm_register_operand(g.to_simd256_register(destination), src);
                        }
                    } else {
                        self.masm().movsd::<XMMRegister, Operand>(dst, src);
                    }
                }
            }
            MoveTypeType::StackToStack => {
                let src = g.to_operand(source, 0);
                let dst = g.to_operand(destination, 0);
                if source.is_stack_slot() {
                    // Spill on demand to use a temporary register for memory-to-memory
                    // moves.
                    if use32_bit_move(source, destination) {
                        self.masm().movl::<Register, Operand>(SCRATCH_REGISTER, src);
                    } else {
                        Assembler::movq::<Register, Operand>(&*self.masm(), SCRATCH_REGISTER, src);
                    }
                    // Always write the full 64-bit to avoid leaving stale bits in the upper
                    // 32-bit on the stack.
                    Assembler::movq::<Operand, Register>(&*self.masm(), dst, SCRATCH_REGISTER);
                } else {
                    let src_rep = LocationOperand::cast_mut(source).representation();
                    let dst_rep = LocationOperand::cast_mut(destination).representation();
                    let rep: MachineRepresentation =
                        if element_size_in_bytes(dst_rep) < element_size_in_bytes(src_rep) { dst_rep } else { src_rep };
                    if matches!(rep, MachineRepresentation::Simd128) {
                        self.masm().movups::<XMMRegister, Operand>(SCRATCH_DOUBLE_REG, src);
                        self.masm().movups::<Operand, XMMRegister>(dst, SCRATCH_DOUBLE_REG);
                    } else if matches!(rep, MachineRepresentation::Simd256) {
                        self.masm().vmovups_ymm_register_operand(SCRATCH_SIMD256_REG, src);
                        self.masm().vmovups_operand_operand_ymm_register(dst, SCRATCH_SIMD256_REG);
                    } else {
                        self.masm().movsd::<XMMRegister, Operand>(SCRATCH_DOUBLE_REG, src);
                        self.masm().movsd::<Operand, XMMRegister>(dst, SCRATCH_DOUBLE_REG);
                    }
                }
            }
            MoveTypeType::ConstantToRegister => {
                let src = g.to_constant(source);
                if destination.is_register() {
                    move_constant_to_register(g.to_register(destination), src);
                } else {
                    rt::dcheck!(destination.is_fp_register());
                    let dst = g.to_double_register(destination);
                    if matches!(src.type_(), ConstantType::Float32) {
                        // TODO(turbofan): Can we do better here?
                        self.masm().move_xmm_register_u32(dst, bit_cast::<u32, _>(Ptr::to(&mut src.to_float32())));
                    } else {
                        rt::dcheck!(matches!(src.type_(), ConstantType::Float64));
                        self.masm().move_xmm_register_usize(dst, src.to_float64().as_uint64());
                    }
                }
            }
            MoveTypeType::ConstantToStack => {
                let src = g.to_constant(source);
                let dst = g.to_operand(destination, 0);
                if destination.is_stack_slot() {
                    move_constant_to_slot(dst, src);
                } else if matches!(src.type_(), ConstantType::Float32) {
                    self.masm().movl::<Operand, Immediate>(
                        dst,
                        Immediate::new(bit_cast::<u32, _>(Ptr::to(&mut src.to_float32())) as i32),
                    );
                } else {
                    rt::dcheck!(matches!(src.type_(), ConstantType::Float64));
                    self.masm().move_operand_isize(dst, src.to_float64().as_uint64() as isize);
                }
            }
        }
    }

    pub unsafe fn assemble_swap(&self, source: Ptr<InstructionOperand>, destination: Ptr<InstructionOperand>) {
        if V8_FLAGS.trace_turbo_stack_accesses.to_value() {
            self.increment_stack_access_counter(source, destination);
            self.increment_stack_access_counter(destination, source);
        }
        let g = X64OperandConverter::new(self.p(), Ptr::null());
        // Dispatch on the source and destination operand kinds.  Not all
        // combinations are possible.
        match MoveType::infer_swap(source, destination) {
            MoveTypeType::RegisterToRegister => {
                if source.is_register() {
                    let src = g.to_register(source);
                    let dst = g.to_register(destination);
                    if use32_bit_move(source, destination) {
                        self.masm().movl::<Register, Register>(SCRATCH_REGISTER, src);
                        self.masm().movl::<Register, Register>(src, dst);
                        self.masm().movl::<Register, Register>(dst, SCRATCH_REGISTER);
                    } else {
                        Assembler::movq::<Register, Register>(&*self.masm(), SCRATCH_REGISTER, src);
                        Assembler::movq::<Register, Register>(&*self.masm(), src, dst);
                        Assembler::movq::<Register, Register>(&*self.masm(), dst, SCRATCH_REGISTER);
                    }
                } else {
                    rt::dcheck!(source.is_fp_register());
                    let rep = LocationOperand::cast_mut(source).representation();
                    if matches!(rep, MachineRepresentation::Simd256) {
                        let src = g.to_simd256_register(source);
                        let dst = g.to_simd256_register(destination);
                        self.masm().vmovapd_ymm_register(SCRATCH_SIMD256_REG, src);
                        self.masm().vmovapd_ymm_register(src, dst);
                        self.masm().vmovapd_ymm_register(dst, SCRATCH_SIMD256_REG);
                    } else {
                        let src = g.to_double_register(source);
                        let dst = g.to_double_register(destination);
                        self.masm().movapd(SCRATCH_DOUBLE_REG, src);
                        self.masm().movapd(src, dst);
                        self.masm().movapd(dst, SCRATCH_DOUBLE_REG);
                    }
                }
            }
            MoveTypeType::RegisterToStack => {
                if source.is_register() {
                    let src = g.to_register(source);
                    let dst = g.to_operand(destination, 0);
                    Assembler::movq::<Register, Register>(&*self.masm(), SCRATCH_REGISTER, src);
                    Assembler::movq::<Register, Operand>(&*self.masm(), src, dst);
                    Assembler::movq::<Operand, Register>(&*self.masm(), dst, SCRATCH_REGISTER);
                } else {
                    rt::dcheck!(source.is_fp_register());
                    let dst = g.to_operand(destination, 0);
                    let rep = LocationOperand::cast_mut(source).representation();
                    if matches!(rep, MachineRepresentation::Simd128) {
                        let src = g.to_double_register(source);
                        self.masm().movups::<XMMRegister, XMMRegister>(SCRATCH_DOUBLE_REG, src);
                        self.masm().movups::<XMMRegister, Operand>(src, dst);
                        self.masm().movups::<Operand, XMMRegister>(dst, SCRATCH_DOUBLE_REG);
                    } else if matches!(rep, MachineRepresentation::Simd256) {
                        let src = g.to_simd256_register(source);
                        self.masm().vmovups_ymm_register(SCRATCH_SIMD256_REG, src);
                        self.masm().vmovups_ymm_register_operand(src, dst);
                        self.masm().vmovups_operand_operand_ymm_register(dst, SCRATCH_SIMD256_REG);
                    } else {
                        let src = g.to_double_register(source);
                        self.masm().movsd_xmm_register(SCRATCH_DOUBLE_REG, src);
                        self.masm().movsd::<XMMRegister, Operand>(src, dst);
                        self.masm().movsd::<Operand, XMMRegister>(dst, SCRATCH_DOUBLE_REG);
                    }
                }
            }
            MoveTypeType::StackToStack => {
                let src = g.to_operand(source, 0);
                let dst = g.to_operand(destination, 0);
                let rep = LocationOperand::cast_mut(source).representation();
                if matches!(rep, MachineRepresentation::Simd128) {
                    // Without AVX, misaligned reads and writes will trap. Move using the
                    // stack, in two parts.
                    // The XOR trick can be used if AVX is supported, but it needs more
                    // instructions, and may introduce performance penalty if the memory
                    // reference splits a cache line.
                    Assembler::movups_operand(&*self.masm(), SCRATCH_DOUBLE_REG, dst); // Save dst in scratch register.
                    self.masm().pushq_operand(src); // Then use stack to copy src to destination.
                    self.unwinding_info_writer
                        .maybe_increase_base_offset_at(self.masm().pc_offset(), SYSTEM_POINTER_SIZE);
                    self.masm().popq_operand(dst);
                    self.unwinding_info_writer
                        .maybe_increase_base_offset_at(self.masm().pc_offset(), -SYSTEM_POINTER_SIZE);
                    self.masm().pushq_operand(g.to_operand(source, SYSTEM_POINTER_SIZE));
                    self.unwinding_info_writer
                        .maybe_increase_base_offset_at(self.masm().pc_offset(), SYSTEM_POINTER_SIZE);
                    self.masm().popq_operand(g.to_operand(destination, SYSTEM_POINTER_SIZE));
                    self.unwinding_info_writer
                        .maybe_increase_base_offset_at(self.masm().pc_offset(), -SYSTEM_POINTER_SIZE);
                    Assembler::movups_operand_operand(&*self.masm(), src, SCRATCH_DOUBLE_REG);
                } else if matches!(rep, MachineRepresentation::Simd256) {
                    // Use the XOR trick to swap without a temporary. The xorps may read
                    // from unaligned address, causing a slowdown, but swaps
                    // between slots should be rare.
                    self.masm().vmovups_ymm_register_operand(SCRATCH_SIMD256_REG, src);
                    self.masm().vxorps_ymm_register_operand(SCRATCH_SIMD256_REG, SCRATCH_SIMD256_REG, dst); // scratch contains src ^ dst.
                    self.masm().vmovups_operand_operand_ymm_register(src, SCRATCH_SIMD256_REG);
                    self.masm().vxorps_ymm_register_operand(SCRATCH_SIMD256_REG, SCRATCH_SIMD256_REG, dst); // scratch contains src.
                    self.masm().vmovups_operand_operand_ymm_register(dst, SCRATCH_SIMD256_REG);
                    self.masm().vxorps_ymm_register_operand(SCRATCH_SIMD256_REG, SCRATCH_SIMD256_REG, src); // scratch contains dst.
                    self.masm().vmovups_operand_operand_ymm_register(src, SCRATCH_SIMD256_REG);
                } else {
                    let tmp = SCRATCH_REGISTER;
                    Assembler::movq::<Register, Operand>(&*self.masm(), tmp, dst);
                    self.masm().pushq_operand(src); // Then use stack to copy src to destination.
                    self.unwinding_info_writer
                        .maybe_increase_base_offset_at(self.masm().pc_offset(), SYSTEM_POINTER_SIZE);
                    self.masm().popq_operand(dst);
                    self.unwinding_info_writer
                        .maybe_increase_base_offset_at(self.masm().pc_offset(), -SYSTEM_POINTER_SIZE);
                    Assembler::movq::<Operand, Register>(&*self.masm(), src, tmp);
                }
            }
            _ => {
                unreachable!();
            }
        }
    }
}

/// Returns the bytes that a shuffle takes: 0 to 15 are those of the first input,
/// 16 to 31 those of the second one.
pub unsafe fn get_byte_shuffle(i: Ptr<X64OperandConverter>, instr: Ptr<Instruction>) -> array<u8, 16> {
    rt::local!(shuffle, array<u8, 16>);
    // Fills the shuffle from one that takes words.
    let set_word = move |index: i32, word: i32| {
        *shuffle.index_mut(2i32.wrapping_mul(index) as usize).m() = 2i32.wrapping_mul(word) as u8;
        *shuffle.index_mut(2i32.wrapping_mul(index).wrapping_add(1) as usize).m() =
            2i32.wrapping_mul(word).wrapping_add(1) as u8;
    };
    match instr.arch_opcode() {
        ArchOpcode::X64I8x16Shuffle => {
            // The last four inputs have four bytes each.
            let first = (instr.input_count() as i32).wrapping_sub(4);
            for j in 0..SIMD128_SIZE {
                *shuffle.index_mut(j as usize).m() =
                    i.input_uint32(first.wrapping_add(j / 4) as usize).wrapping_shr((8 * (j % 4)) as u32) as u8;
            }
        }
        ArchOpcode::X64S16x8HalfShuffle1 | ArchOpcode::X64S16x8HalfShuffle2 => {
            let two_inputs = matches!(instr.arch_opcode(), ArchOpcode::X64S16x8HalfShuffle2);
            let first: i32 = if two_inputs { 2 } else { 1 };
            let mask_lo = i.input_uint8(first as usize);
            let mask_hi = i.input_uint8((first + 1) as usize);
            let blend_mask = if two_inputs { i.input_uint8((first + 2) as usize) as i32 } else { 0i32 } as u8;
            for j in 0..8i32 {
                let word: i32 = if j < 4 {
                    (mask_lo as i32).wrapping_shr((2 * j) as u32) & 3
                } else {
                    4 + ((mask_hi as i32).wrapping_shr((2 * (j - 4)) as u32) & 3)
                };
                set_word(j, word + ((blend_mask as i32 >> j) & 1) * 8);
            }
        }
        ArchOpcode::X64S16x8Dup => {
            for j in 0..8i32 {
                set_word(j, (i.input_int8(1) & 7) as i32);
            }
        }
        ArchOpcode::X64S8x16Dup => {
            shuffle.fill(Ptr::to(&mut ((i.input_int8(1) & 0xf) as u8)));
        }
        _ => {
            let two_inputs = instr.input_count() == 2;
            for entry in rt::each_in(ARCH_SHUFFLES128.p()) {
                if entry.opcode != instr.arch_opcode() {
                    continue;
                }
                for j in 0..SIMD128_SIZE {
                    *shuffle.index_mut(j as usize).m() = *entry.shuffle.p().cast::<u8>().offset(j as isize)
                        & if two_inputs { 0x1fi32 } else { 0x0fi32 } as u8;
                }
                return *shuffle;
            }
            unreachable!();
        }
    }
    *shuffle
}

impl CodeGenerator {
    /// Emits a shuffle as one pshufb for each input, with its mask in memory.
    pub unsafe fn assemble_byte_shuffle(&self, instr: Ptr<Instruction>) {
        let mut i = X64OperandConverter::new(self.p(), instr);
        let shuffle = get_byte_shuffle(i.p(), instr);
        // The lower half of a 256-bit register can be an input, too.
        let two_inputs = instr.input_count() > 1 && instr.input_at_mut(1).can_be_simd128_register();
        // The masks for the two inputs. A byte with its top bit set gives a zero.
        let mut mask0: [usize; 2] = [0; 2];
        let mut mask1: [usize; 2] = [0; 2];
        for j in 0..SIMD128_SIZE {
            let is_first = (*shuffle.index(j as usize) as i32) < SIMD128_SIZE;
            let lane0 = if is_first { *shuffle.index(j as usize) as i32 } else { 0x80i32 } as usize;
            let lane1 = if is_first { 0x80i32 } else { (*shuffle.index(j as usize) & 0x0f) as i32 } as usize;
            *mask0.p().cast::<usize>().offset((j / 8) as isize).m() |= lane0.wrapping_shl((8 * (j % 8)) as u32);
            *mask1.p().cast::<usize>().offset((j / 8) as isize).m() |= lane1.wrapping_shl((8 * (j % 8)) as u32);
        }
        let dst = i.output_simd128_register();
        let src0 = i.input_simd128_register(0);
        let mask0_operand = Operand::new(self.add_simd128_constant(mask0[1], mask0[0]), 0);
        if !two_inputs {
            self.masm().pshufb_with_mask::<Operand>(dst, src0, mask0_operand);
            return;
        }
        let src1 = i.input_simd128_register(1);
        self.masm().pshufb_with_mask::<Operand>(SCRATCH_DOUBLE_REG, src0, mask0_operand);
        self.masm().pshufb_with_mask::<Operand>(
            dst,
            src1,
            Operand::new(self.add_simd128_constant(mask1[1], mask1[0]), 0),
        );
        self.masm().por(dst, SCRATCH_DOUBLE_REG);
    }

    /// Returns the label of a 128-bit constant that is emitted after the actual
    /// code, 16-byte aligned. Instructions with an immediate can't use it as an
    /// operand, since its position isn't known yet when they are emitted.
    pub unsafe fn add_simd128_constant(&self, high: usize, low: usize) -> Ptr<Label> {
        self.simd128_constants.index(Ptr::to(&mut pair::with_u1(high, low)))
    }

    /// The same for 256 bits, 32-byte aligned. The lowest 64 bits come first.
    pub unsafe fn add_simd256_constant(&self, value: Ptr<array<usize, 4>>) -> Ptr<Label> {
        MapLabelArray::index_copy(&self.simd256_constants, value)
    }

    /// Emits these constants.
    pub unsafe fn assemble_simd_constants(&self) {
        const { assert!(CODE_ALIGNMENT % SIMD256_SIZE as isize == 0) };
        if !MapLabelArray::empty(&self.simd256_constants) {
            self.masm().align(SIMD256_SIZE);
        }
        let begin = MapLabelArray::begin_mut(&self.simd256_constants);
        let end = MapLabelArray::end_mut(&self.simd256_constants);
        while ne(begin, end) {
            let parts = begin.deref();
            let value = parts.first.p();
            let label = parts.second.p();
            self.masm().bind(label);
            for part in rt::values(value.begin().__i, value.end().__i) {
                self.masm().dq_usize(part, RelocInfoMode::NO_INFO);
            }
            begin.inc();
        }
        if !self.simd128_constants.empty() {
            self.masm().align(SIMD128_SIZE);
        }
        let begin_2 = self.simd128_constants.begin_mut();
        let end_2 = self.simd128_constants.end_mut();
        while ne(begin_2, end_2) {
            let parts = begin_2.deref();
            let value = parts.first.p();
            let label = parts.second.p();
            self.masm().bind(label);
            self.masm().dq_usize(value.second, RelocInfoMode::NO_INFO);
            self.masm().dq_usize(value.first, RelocInfoMode::NO_INFO);
            begin_2.inc();
        }
    }

    /// Emits a jump table.
    pub unsafe fn assemble_jump_table(&self, targets: Vector<Ptr<Label>>) {
        // For builtins, the value in table is `target_address - table_address`.
        // The reason is that the builtins code position may be changed so the table
        // value should be position independent.
        if Builtins::IsBuiltinId(self.masm.builtin()) {
            let table_pos = self.masm().pc_offset();
            for target in rt::values(targets.begin(), targets.end()) {
                self.masm().write_builtin_jump_table_entry(target, table_pos);
            }
            return;
        }
        // For non-builtins, the value in table is just the target absolute address,
        // it's position dependent.
        let mut index: usize = 0;
        while index < targets.size() {
            self.masm().dq(*targets.index(index));
            index += 1;
        }
    }
}
