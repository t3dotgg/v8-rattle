// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/x64/liftoff-assembler-x64-inl.h

use std::marker::PhantomData;
use crate::builtin_definitions::builtin;
use crate::copies::src::base::overflowing_math::negate_with_wraparound;
use crate::include::v8_internal::{CppHeapPointerTagRange, KB, SMI_TAG_MASK};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalCpuFeatureScope, optional_2};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_740_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::variant::{VariantRegister, get_if_mut_2, get_mut_i32_2};
use crate::src::base::bits::is_power_of_two_i32;
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::base::macros::make_uint64;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode, external_assembler_buffer};
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::WasmHandleStackOverflowDescriptor;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::macro_assembler::SetIsolateDataSlots;
use crate::src::codegen::register::add_argument_padding_slots;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::safepoint_table::{SafepointTableBuilder, SafepointTableBuilderSafepoint};
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    SharedMacroAssembler, SharedMacroAssemblerBase,
};
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, Immediate, Immediate64, MemoryOperand, Operand, RoundingMode, ScaleFactor, use_apx_cmovcc,
    use_apx_setzucc, use_avx10_1,
};
use crate::src::codegen::x64::macro_assembler_x64::{MacroAssembler, StackLimitKind, field_mem_operand};
use crate::src::codegen::x64::register_x64::{
    C_ARG_REGS, NO_REG, PTR_COMPR_CAGE_BASE_REGISTER, R11, RAX, RBP, RCX, RDI, RDX, RSP, Register, SCRATCH_DOUBLE_REG,
    SCRATCH_REGISTER, SCRATCH_SIMD256_REG, XMM14, XMMRegister, YMMRegister,
};
use crate::src::common::globals::{
    CallJumpMode, INT32_SIZE, SIMD128_SIZE, SYSTEM_POINTER_SIZE, SaveFPRegsMode, StubCallMode,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::backend::simd_shuffle::SimdShuffle;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::bits::which_power_of_two_i32;
use crate::src::copies::base::macros::round_up_value_i32;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::smi::Smi;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::utils::{is_int32, is_uint31, is_uint32_isize};
use crate::src::wasm::baseline::liftoff_assembler::{FreezeCacheState, LiftoffAssembler, LiftoffStackSlots, SmiCheckMode};
use crate::src::wasm::baseline::liftoff_assembler_defs::LIFTOFF_FRAME_SETUP_FUNCTION_REG;
use crate::src::wasm::baseline::liftoff_bailout_reasons::LiftoffBailoutReason;
use crate::src::wasm::baseline::liftoff_register::{
    FP_CACHE_REG_LIST, GP_CACHE_REG_LIST, LiftoffRegList, LiftoffRegister, RegClass, RegPairHalf,
};
use crate::src::wasm::baseline::liftoff_varstate::{LiftoffVarState, LiftoffVarStateLocation};
use crate::src::wasm::baseline::parallel_move::ParallelMove;
use crate::src::wasm::function_body_decoder::LoadTransformationKind;
use crate::src::wasm::value_type::{
    LoadType, LoadTypeValue, StoreType, StoreTypeValue, ValueKind, is_reference, value_kind_full_size, value_kind_size,
};
use crate::src::wasm::wasm_constants::OSR_TARGET_OFFSET;
use crate::src::wasm::wasm_linkage::{FP_PARAM_REGISTERS, GP_PARAM_REGISTERS};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_opcodes::{
    EXPR_F32_CONVERT_F64, EXPR_F32_REINTERPRET_I32, EXPR_F32_S_CONVERT_I32, EXPR_F32_S_CONVERT_I64,
    EXPR_F32_U_CONVERT_I32, EXPR_F32_U_CONVERT_I64, EXPR_F64_CONVERT_F32, EXPR_F64_REINTERPRET_I64,
    EXPR_F64_S_CONVERT_I32, EXPR_F64_S_CONVERT_I64, EXPR_F64_U_CONVERT_I32, EXPR_F64_U_CONVERT_I64,
    EXPR_I32_CONVERT_I64, EXPR_I32_REINTERPRET_F32, EXPR_I32_S_CONVERT_F32, EXPR_I32_S_CONVERT_F64,
    EXPR_I32_S_CONVERT_SAT_F32, EXPR_I32_S_CONVERT_SAT_F64, EXPR_I32_U_CONVERT_F32, EXPR_I32_U_CONVERT_F64,
    EXPR_I32_U_CONVERT_SAT_F32, EXPR_I32_U_CONVERT_SAT_F64, EXPR_I64_REINTERPRET_F64, EXPR_I64_S_CONVERT_F32,
    EXPR_I64_S_CONVERT_F64, EXPR_I64_S_CONVERT_I32, EXPR_I64_S_CONVERT_SAT_F32, EXPR_I64_S_CONVERT_SAT_F64,
    EXPR_I64_U_CONVERT_F32, EXPR_I64_U_CONVERT_F64, EXPR_I64_U_CONVERT_I32, EXPR_I64_U_CONVERT_SAT_F32,
    EXPR_I64_U_CONVERT_SAT_F64, WasmOpcode,
};
use crate::src::wasm::wasm_value::WasmValue;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::codegen::assembler::AssemblerBase};

pub const SCRATCH_REGISTER2: Register = R11;

pub const SCRATCH_DOUBLE_REG2: XMMRegister = XMM14;

#[inline]
pub unsafe fn get_stack_slot(offset: i32) -> Operand {
    rt::local!(v = Operand::construct(RBP, offset.wrapping_neg()));
    *v
}

pub static INSTANCE_DATA_OPERAND: rt::Const<Operand> = rt::Const::new(Operand {
    memory: MemoryOperand { is_label_operand: false, rex: 0, buf: [69, 240, 0, 0, 0, 0], len: 2 },
});

pub static OSR_TARGET_SLOT: rt::Const<Operand> = rt::Const::new(Operand {
    memory: MemoryOperand { is_label_operand: false, rex: 0, buf: [69, 224, 0, 0, 0, 0], len: 2 },
});

/// Note: The returned Operand might contain {SCRATCH_REGISTER2}; make sure not
/// to clobber that until after the last use of the Operand.
#[inline]
pub unsafe fn get_mem_op(
    assm: Ptr<LiftoffAssembler>,
    addr: Register,
    offset_reg: Register,
    offset_imm: usize,
    scale_factor: ScaleFactor,
) -> Operand {
    if is_uint31(offset_imm) {
        let offset_imm32 = offset_imm as i32;
        return if offset_reg.eq(NO_REG.base) {
            rt::local!(v = Operand::construct(addr, offset_imm32));
            *v
        } else {
            rt::local!(v = Operand::construct_with_index(addr, offset_reg, scale_factor, offset_imm32));
            *v
        };
    }
    // Offset immediate does not fit in 31 bits.
    let scratch = SCRATCH_REGISTER2;
    assm.cast::<MacroAssembler>().move_(scratch, offset_imm as isize);
    if offset_reg.ne(NO_REG.base) {
        assm.addq::<Register, Register>(scratch, offset_reg);
    }
    rt::local!(v = Operand::construct_with_index(addr, scratch, scale_factor, 0));
    *v
}

#[inline]
pub unsafe fn load_from_stack(assm: Ptr<LiftoffAssembler>, dst: LiftoffRegister, src: Operand, kind: ValueKind) {
    match kind {
        ValueKind::I16 => {
            assm.movw(dst.gp(), src);
        }
        ValueKind::I32 => {
            assm.movl::<Register, Operand>(dst.gp(), src);
        }
        ValueKind::I64 | ValueKind::RefNull | ValueKind::Ref => {
            // Stack slots are uncompressed even when heap pointers are compressed.
            assm.movq::<Register, Operand>(dst.gp(), src);
        }
        ValueKind::F32 => {
            assm.cast::<SharedMacroAssemblerBase>().movss(dst.fp(), src);
        }
        ValueKind::F64 => {
            assm.cast::<SharedMacroAssemblerBase>().movsd(dst.fp(), src);
        }
        ValueKind::S128 => {
            assm.cast::<SharedMacroAssemblerBase>().movdqu(dst.fp(), src);
        }
        _ => {
            unreachable!();
        }
    }
}

#[inline]
pub unsafe fn store_to_memory_liftoff_register(
    assm: Ptr<LiftoffAssembler>,
    dst: Operand,
    src: LiftoffRegister,
    kind: ValueKind,
) {
    match kind {
        ValueKind::I16 => {
            assm.movw_operand(dst, src.gp());
        }
        ValueKind::I32 => {
            assm.movl::<Operand, Register>(dst, src.gp());
        }
        ValueKind::I64 | ValueKind::RefNull | ValueKind::Ref => {
            // Stack slots are uncompressed even when heap pointers are compressed.
            assm.movq::<Operand, Register>(dst, src.gp());
        }
        ValueKind::F32 => {
            assm.cast::<SharedMacroAssemblerBase>().movss(dst, src.fp());
        }
        ValueKind::F64 => {
            assm.cast::<SharedMacroAssemblerBase>().movsd(dst, src.fp());
        }
        ValueKind::S128 => {
            assm.cast::<SharedMacroAssemblerBase>().movdqu(dst, src.fp());
        }
        _ => {
            unreachable!();
        }
    }
}

#[inline]
pub unsafe fn store_to_memory(assm: Ptr<LiftoffAssembler>, dst: Operand, src: LiftoffVarState) {
    if src.is_reg() {
        store_to_memory_liftoff_register(assm, dst, src.reg(), src.kind());
    } else if src.is_const() {
        if matches!(src.kind(), ValueKind::I32) || matches!(src.kind(), ValueKind::F32) {
            assm.movl::<Operand, Immediate>(dst, Immediate::new(src.i32_const()));
        } else {
            assm.cast::<MacroAssembler>().move_operand_isize(dst, src.i32_const() as isize);
        }
    } else if value_kind_size(src.kind()) == 4 {
        rt::dcheck!(src.is_stack());
        assm.movl::<Register, Operand>(SCRATCH_REGISTER, get_stack_slot(src.offset()));
        assm.movl::<Operand, Register>(dst, SCRATCH_REGISTER);
    } else {
        rt::dcheck!(src.is_stack());
        rt::dcheck!(8 == value_kind_size(src.kind()));
        assm.movq::<Register, Operand>(SCRATCH_REGISTER, get_stack_slot(src.offset()));
        assm.movq::<Operand, Register>(dst, SCRATCH_REGISTER);
    }
}

#[inline]
pub unsafe fn push(assm: Ptr<LiftoffAssembler>, reg: LiftoffRegister, kind: ValueKind, padding: i32) {
    match kind {
        ValueKind::I32 | ValueKind::I64 | ValueKind::Ref | ValueKind::RefNull => {
            assm.cast::<MacroAssembler>().allocate_stack_space_i32(padding);
            assm.pushq(reg.gp());
        }
        ValueKind::F32 => {
            assm.cast::<MacroAssembler>().allocate_stack_space_i32(SYSTEM_POINTER_SIZE.wrapping_add(padding));
            assm.cast::<SharedMacroAssemblerBase>().movss::<Operand, _>(
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                reg.fp(),
            );
        }
        ValueKind::F64 => {
            assm.cast::<MacroAssembler>().allocate_stack_space_i32(SYSTEM_POINTER_SIZE.wrapping_add(padding));
            assm.cast::<SharedMacroAssemblerBase>().movsd::<Operand, _>(
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                reg.fp(),
            );
        }
        ValueKind::S128 => {
            assm.cast::<MacroAssembler>().allocate_stack_space_i32((SYSTEM_POINTER_SIZE * 2).wrapping_add(padding));
            assm.cast::<SharedMacroAssemblerBase>().movdqu::<Operand, _>(
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                reg.fp(),
            );
        }
        _ => {
            unreachable!();
        }
    }
}

/// 7 bytes for "subq rsp, <imm32>"
pub const SUB_SP_SIZE: i32 = 7;

impl LiftoffAssembler {
    //
    // Platform-specific part.        //

    /// This function emits machine code to prepare the stack frame, before the
    /// size of the stack frame is known. It returns an offset in the machine code
    /// which can later be patched (via {patch_prepare_stack_frame)} when the size of
    /// the frame is known.
    #[inline]
    pub unsafe fn prepare_stack_frame(&self) -> i32 {
        let offset = self.pc_offset();
        // Next we reserve the memory for the whole stack frame. We do not know yet
        // how big the stack frame will be so we just emit a placeholder instruction.
        // patch_prepare_stack_frame will patch this in order to increase the stack
        // appropriately.
        self.sub_sp_32(0);
        rt::dcheck!(SUB_SP_SIZE == AssemblerBase::pc_offset(self).wrapping_sub(offset));
        offset
    }

    #[inline]
    pub unsafe fn call_frame_setup_stub(&self, declared_function_index: i32) {
        // The standard library used by gcc tryjobs does not consider `std::find` to be
        // `constexpr`, so wrap it in a `#ifdef __clang__` block.

        self.load_constant(LiftoffRegister::new(LIFTOFF_FRAME_SETUP_FUNCTION_REG), {
            rt::local!(v = WasmValue::construct_from_i32(declared_function_index));
            *v
        });
        self.call_builtin(builtin::WasmLiftoffFrameSetup);
    }

    #[inline]
    pub unsafe fn prepare_tail_call(&self, num_callee_stack_params: i32, stack_param_delta: i32) {
        // Push the return address and frame pointer to complete the stack frame.
        self.pushq_operand({
            rt::local!(v = Operand::construct(RBP, 8));
            *v
        });
        self.pushq_operand({
            rt::local!(v = Operand::construct(RBP, 0));
            *v
        });
        // Shift the whole frame upwards.
        let slot_count = num_callee_stack_params.wrapping_add(2);
        let mut i = slot_count.wrapping_sub(1);
        while i >= 0 {
            self.movq::<Register, Operand>(SCRATCH_REGISTER, {
                rt::local!(v = Operand::construct(RSP, i.wrapping_mul(8)));
                *v
            });
            self.movq::<Operand, Register>(
                {
                    rt::local!(v = Operand::construct(RBP, i.wrapping_sub(stack_param_delta).wrapping_mul(8)));
                    *v
                },
                SCRATCH_REGISTER,
            );
            i -= 1;
        }
        // Set the new stack and frame pointer.
        self.leaq(RSP, {
            rt::local!(v = Operand::construct(RBP, stack_param_delta.wrapping_neg().wrapping_mul(8)));
            *v
        });
        self.popq(RBP);
    }

    #[inline]
    pub unsafe fn align_frame_size(&self) {
        let alignment = SYSTEM_POINTER_SIZE;
        self.m().max_used_spill_offset = round_up_value_i32(self.max_used_spill_offset, alignment as isize);
    }

    #[inline]
    pub unsafe fn patch_prepare_stack_frame(
        &self,
        offset: i32,
        safepoint_table_builder: Ptr<SafepointTableBuilder>,
        feedback_vector_slot: bool,
        stack_param_slots: usize,
        stack_return_slots: usize,
    ) {
        // The frame_size includes the frame marker and the instance slot. Both are
        // pushed as part of frame construction, so we don't need to allocate memory
        // for them anymore.
        let mut frame_size = self.get_total_frame_size().wrapping_sub(2 * SYSTEM_POINTER_SIZE);
        if feedback_vector_slot {
            // WasmLiftoffFrameSetup also pushes the feedback vector, and (with 16-byte
            // alignment) a zero into the OSR target slot so that sp stays aligned.
            const { assert!(OSR_TARGET_OFFSET == 4 * SYSTEM_POINTER_SIZE) };
            frame_size = frame_size.wrapping_sub(SYSTEM_POINTER_SIZE);
        }
        rt::dcheck!(frame_size >= 0);
        rt::dcheck!(0 == frame_size % SYSTEM_POINTER_SIZE);
        // We can't run out of space when patching, just pass anything big enough to
        // not cause the assembler to try to grow the buffer.
        let available_space: i32 = 64;
        rt::object!(
            patching_assembler = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                external_assembler_buffer(self.buffer_start.offset(offset as isize).cast(), available_space)
            )
        );
        let max_stack_space = frame_size.wrapping_add(self.max_pushed_argument_slots.wrapping_mul(SYSTEM_POINTER_SIZE));
        // The threshold here must match the DCHECK in {Isolate::stack_overflow}:
        // we could use up this limit once for parameters in a caller, once for the
        // fixed frame size in its callee, plus we must leave some space for the
        // runtime call that leads to the DCHECK.
        if max_stack_space < 3 * KB {
            // This is the standard case for small frames: just subtract from SP and be
            // done with it.
            patching_assembler.sub_sp_32(frame_size as u32);
            rt::dcheck!(SUB_SP_SIZE == AssemblerBase::pc_offset(&*patching_assembler));
            return;
        }
        // The frame size is bigger than 4KB, so we might overflow the available stack
        // space if we first allocate the frame and then do the stack check (we will
        // need some remaining stack space for throwing the exception). That's why we
        // check the available stack space before we allocate the frame. To do this we
        // replace the {__ sub(sp, framesize)} with a jump to OOL code that does this
        // "extended stack check".
        //
        // The OOL code can simply be generated here with the normal assembler,
        // because all other code generation, including OOL code, has already finished
        // when {patch_prepare_stack_frame} is called. The function prologue then jumps
        // to the current {pc_offset()} to execute the OOL code for allocating the
        // large frame.

        // Emit the unconditional branch in the function prologue (from {offset} to
        // {pc_offset()}).
        patching_assembler.jmp_rel(self.pc_offset().wrapping_sub(offset));
        rt::dcheck!(SUB_SP_SIZE >= AssemblerBase::pc_offset(&*patching_assembler));
        patching_assembler.nop_with_n(SUB_SP_SIZE.wrapping_sub(patching_assembler.pc_offset()));
        // If the frame is bigger than the stack, we throw the stack overflow
        // exception unconditionally. Thereby we can avoid the integer overflow
        // check in the condition code.
        self.record_comment(
            string_view::of(c"OOL: stack check for large frame"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_740_VALUE.p() }),
        );
        let mut continuation = Label::new();
        if max_stack_space < V8_FLAGS.stack_size.to_value().wrapping_mul(1024) {
            self.movq::<Register, Operand>(
                SCRATCH_REGISTER,
                self.p().cast::<MacroAssembler>().stack_limit_as_operand(StackLimitKind::RealStackLimit),
            );
            self.addq::<Register, Immediate>(SCRATCH_REGISTER, Immediate::new(max_stack_space));
            self.cmpq::<Register, Register>(RSP, SCRATCH_REGISTER);
            self.j(Condition::AboveEqual, continuation.p(), LabelDistance::Near);
        }
        if V8_FLAGS.wasm_growable_stacks.to_value() {
            let regs_to_save = LiftoffRegList::new();
            regs_to_save.set(WasmHandleStackOverflowDescriptor::gap_register());
            regs_to_save.set(WasmHandleStackOverflowDescriptor::frame_base_register());
            regs_to_save.set(WasmHandleStackOverflowDescriptor::parameter_slots_size_register());
            for reg in rt::values_in(GP_PARAM_REGISTERS.p()) {
                regs_to_save.set(reg);
            }
            for reg in rt::values_in(FP_PARAM_REGISTERS.p()) {
                regs_to_save.set_xmm_register(reg);
            }
            self.push_registers(regs_to_save);
            self.movq::<Register, Immediate>(
                WasmHandleStackOverflowDescriptor::gap_register(),
                Immediate::new(max_stack_space),
            );
            self.movq::<Register, Register>(WasmHandleStackOverflowDescriptor::frame_base_register(), RBP);
            self.addq::<Register, Immediate>(
                WasmHandleStackOverflowDescriptor::frame_base_register(),
                Immediate::new(
                    (stack_param_slots as i32)
                        .wrapping_add(stack_return_slots as i32)
                        .wrapping_mul(SYSTEM_POINTER_SIZE)
                        .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP),
                ),
            );
            self.movq::<Register, Immediate>(
                WasmHandleStackOverflowDescriptor::parameter_slots_size_register(),
                Immediate::new((stack_param_slots as i32).wrapping_mul(SYSTEM_POINTER_SIZE)),
            );
            self.call_builtin(builtin::WasmHandleStackOverflow);
            {
                rt::object!(
                    SafepointTableBuilderSafepoint,
                    t = safepoint_table_builder.define_safepoint(self.p().cast(), 0)
                );
            }
            self.pop_registers(regs_to_save);
        } else {
            self.near_call(builtin::WasmStackOverflow as isize, RelocInfoMode::WASM_STUB_CALL);
            // The call will not return; just define an empty safepoint.
            rt::object!(
                SafepointTableBuilderSafepoint,
                t = safepoint_table_builder.define_safepoint(self.p().cast(), 0)
            );
        }
        self.bind(continuation.p());
        // Now allocate the stack space. Note that this might do more than just
        // decrementing the SP; consult {MacroAssembler::allocate_stack_space}.
        self.p().cast::<MacroAssembler>().allocate_stack_space_i32(frame_size);
        // Jump back to the start of the function, from {pc_offset()} to
        // right after the reserved space for the {__ sub(sp, sp, framesize)} (which
        // is a branch now).
        let func_start_offset = offset.wrapping_add(SUB_SP_SIZE);
        self.jmp_rel(func_start_offset.wrapping_sub(self.pc_offset()));
    }

    #[inline]
    pub unsafe fn static_stack_frame_size() -> i32 { OSR_TARGET_OFFSET }

    #[inline]
    pub unsafe fn slot_size_for_type(kind: ValueKind) -> i32 { value_kind_full_size(kind) }

    #[inline]
    pub unsafe fn needs_alignment(kind: ValueKind) -> bool { is_reference(kind) }

    #[inline]
    pub unsafe fn check_tier_up(
        &self,
        declared_func_index: i32,
        budget_used: i32,
        ool_label: Ptr<Label>,
        frozen: FreezeCacheState,
    ) {
        let mut instance_data = self.cache_state.cached_instance_data;
        if instance_data.eq(NO_REG.base) {
            instance_data = SCRATCH_REGISTER;
            self.load_instance_data_from_frame(instance_data);
        }
        let budget_array = SCRATCH_REGISTER; // Overwriting {instance_data}.
        self.movq::<Register, Operand>(
            budget_array,
            field_mem_operand(instance_data, WasmTrustedInstanceData::TIERING_BUDGET_ARRAY_OFFSET as i32),
        );
        let offset = INT32_SIZE.wrapping_mul(declared_func_index);
        self.subl::<Operand, Immediate>(
            {
                rt::local!(v = Operand::construct(budget_array, offset));
                *v
            },
            Immediate::new(budget_used),
        );
        self.j(Condition::Negative, ool_label, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn load_constant(&self, reg: LiftoffRegister, value: WasmValue) {
        match value.type_().kind() {
            ValueKind::I32 => {
                if value.to_i32() == 0 {
                    self.xorl_register::<Register>(reg.gp(), reg.gp());
                } else {
                    self.movl::<Register, Immediate>(reg.gp(), Immediate::new(value.to_i32()));
                }
            }
            ValueKind::I64 => {
                self.p().cast::<MacroAssembler>().move_(reg.gp(), value.to_i64());
            }
            ValueKind::F32 => {
                self.p().cast::<MacroAssembler>().move_xmm_register_u32(reg.fp(), value.to_f32_boxed().get_bits());
            }
            ValueKind::F64 => {
                self.p().cast::<MacroAssembler>().move_xmm_register_usize(reg.fp(), value.to_f64_boxed().get_bits());
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn prepare_debug_trap(&self, message: MessageTemplate) {
        self.p().cast::<MacroAssembler>().push_smi(Smi::from_int(message as i32));
    }

    #[inline]
    pub unsafe fn load_instance_data_from_frame(&self, dst: Register) {
        self.movq::<Register, Operand>(dst, *INSTANCE_DATA_OPERAND.p());
    }

    #[inline]
    pub unsafe fn load_trusted_pointer(&self, dst: Register, src_addr: Register, offset: i32, tag: TrustedPointerTag) {
        self.p().cast::<MacroAssembler>().load_trusted_pointer_field(
            dst,
            {
                rt::local!(v = Operand::construct(src_addr, offset));
                *v
            },
            CppHeapPointerTagRange::new(tag),
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn load_from_instance(&self, dst: Register, instance: Register, offset: i32, size: i32) {
        rt::dcheck!(0 <= offset);
        let src = field_mem_operand(instance, offset);
        match size {
            1 => {
                self.movzxbl::<Operand>(dst, src);
            }
            4 => {
                self.movl::<Register, Operand>(dst, src);
            }
            8 => {
                self.movq::<Register, Operand>(dst, src);
            }
            _ => {
                unimplemented!();
            }
        }
    }

    #[inline]
    pub unsafe fn load_tagged_pointer_from_instance(&self, dst: Register, instance: Register, offset: i32) {
        rt::dcheck!(0 <= offset);
        self.p().cast::<MacroAssembler>().load_tagged_field(dst, field_mem_operand(instance, offset));
    }

    #[inline]
    pub unsafe fn reset_osr_target(&self) { self.movq::<Operand, Immediate>(*OSR_TARGET_SLOT.p(), Immediate::new(0)); }

    #[inline]
    pub unsafe fn load_tagged_pointer(
        &self,
        dst: Register,
        src_addr: Register,
        offset_reg: Register,
        offset_imm: i32,
        trapping_load_pc: Ptr<u32>,
        needs_shift: bool,
    ) {
        rt::dcheck!(offset_imm >= 0);
        offset_reg.ne(NO_REG.base);
        let scale_factor: ScaleFactor = if !needs_shift { ScaleFactor::Times1 } else { ScaleFactor::Times4 };
        let src_op = get_mem_op(self.p(), src_addr, offset_reg, offset_imm as u32 as usize, scale_factor);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc.m() = self.pc_offset() as u32;
        }
        self.p().cast::<MacroAssembler>().load_tagged_field(dst, src_op);
    }

    #[inline]
    pub unsafe fn atomic_load_tagged_pointer(
        &self,
        dst: Register,
        src_addr: Register,
        offset_reg: Register,
        offset_imm: i32,
        memory_order: AtomicMemoryOrder,
        trapping_load_pc: Ptr<u32>,
        needs_shift: bool,
    ) {
        self.load_tagged_pointer(dst, src_addr, offset_reg, offset_imm, trapping_load_pc, needs_shift);
    }

    #[inline]
    pub unsafe fn load_protected_pointer(&self, dst: Register, src_addr: Register, field_offset: i32) {
        rt::dcheck!(0 <= field_offset);
        self.p().cast::<MacroAssembler>().load_protected_pointer_field(dst, field_mem_operand(src_addr, field_offset));
    }

    #[inline]
    pub unsafe fn load_full_pointer(&self, dst: Register, src_addr: Register, offset_imm: i32) {
        let src_op = get_mem_op(self.p(), src_addr, NO_REG, offset_imm as u32 as usize, ScaleFactor::Times1);
        self.movq::<Register, Operand>(dst, src_op);
    }

    #[inline]
    pub unsafe fn emit_write_barrier(
        &self,
        target_object: Register,
        store_location: Operand,
        stored_value: Register,
        pinned: LiftoffRegList,
    ) {
        // None of the code below uses the {SCRATCH_REGISTER} (in particular the
        // {call_record_write_stub_save_registers} just emits a near call). Hence we can
        // use it as scratch register here.
        let mut exit = Label::new();
        let distance = LabelDistance::Near;
        self.p().cast::<MacroAssembler>().check_page_flag(
            target_object,
            SCRATCH_REGISTER,
            MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
            Condition::ZERO,
            exit.p(),
            distance,
        );
        self.p().cast::<MacroAssembler>().jump_if_smi(stored_value, exit.p(), distance);
        self.p().cast::<MacroAssembler>().check_page_flag(
            stored_value,
            SCRATCH_REGISTER,
            MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING_MASK.to_mask_type() as i32,
            Condition::ZERO,
            exit.p(),
            distance,
        );
        self.leaq(SCRATCH_REGISTER, store_location);
        self.p().cast::<MacroAssembler>().call_record_write_stub_save_registers(
            target_object,
            SCRATCH_REGISTER,
            SaveFPRegsMode::Save,
            StubCallMode::CallWasmRuntimeStub,
        );
        self.bind(exit.p());
    }

    #[inline]
    pub unsafe fn store_tagged_pointer(
        &self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: i32,
        src: Register,
        pinned: LiftoffRegList,
        trapping_store_pc: Ptr<u32>,
        write_barrier: WriteBarrierKind,
    ) {
        rt::dcheck!(offset_imm >= 0);
        let dst_op = get_mem_op(self.p(), dst_addr, offset_reg, offset_imm as u32 as usize, ScaleFactor::Times1);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc.m() = self.pc_offset() as u32;
        }
        self.p().cast::<MacroAssembler>().store_tagged_field_register(dst_op, src);
        if FlagValues::DISABLE_WRITE_BARRIERS.to_value() {
            return;
        }
        if matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) {
            if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
                self.p().cast::<MacroAssembler>().call_verify_skipped_write_barrier_stub_save_registers(
                    dst_addr,
                    src,
                    SaveFPRegsMode::Save,
                );
            }
            return;
        }
        self.emit_write_barrier(dst_addr, dst_op, src, pinned);
    }

    #[inline]
    pub unsafe fn atomic_store_tagged_pointer(
        &self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: i32,
        src: Register,
        pinned: LiftoffRegList,
        memory_order: AtomicMemoryOrder,
        trapping_store_pc: Ptr<u32>,
    ) {
        if memory_order != atomic_memory_order::SEQ_CST {
            self.store_tagged_pointer(
                dst_addr,
                offset_reg,
                offset_imm,
                src,
                pinned,
                trapping_store_pc,
                WriteBarrierKind::FullWriteBarrier,
            );
            return;
        }
        rt::dcheck!(offset_imm >= 0);
        let dst_op = get_mem_op(self.p(), dst_addr, offset_reg, offset_imm as u32 as usize, ScaleFactor::Times1);
        self.movq::<Register, Register>(SCRATCH_REGISTER, src);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc.m() = self.pc_offset() as u32;
        }
        self.xchgl(SCRATCH_REGISTER, dst_op);
        if FlagValues::DISABLE_WRITE_BARRIERS.to_value() {
            return;
        }
        self.emit_write_barrier(dst_addr, dst_op, src, pinned);
    }

    #[inline]
    pub unsafe fn atomic_load(
        &self,
        dst: LiftoffRegister,
        src_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        type_: LoadType,
        trapping_load_pc: Ptr<u32>,
        p7: AtomicMemoryOrder,
        p8: LiftoffRegList,
        i64_offset: bool,
    ) {
        // x64 loads are suitable for both acquire and seqcst loads.
        self.load(dst, src_addr, offset_reg, offset_imm, type_, trapping_load_pc, true, i64_offset, false);
    }

    #[inline]
    pub unsafe fn load(
        &self,
        dst: LiftoffRegister,
        src_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        type_: LoadType,
        trapping_load_pc: Ptr<u32>,
        p7: bool,
        i64_offset: bool,
        needs_shift: bool,
    ) {
        if offset_reg.ne(NO_REG.base) && !i64_offset {}
        const { assert!(ScaleFactor::Times4 as i32 == 2) };
        let scale_factor: ScaleFactor =
            if needs_shift { ScaleFactor::from_raw(type_.size_log_2() as i8) } else { ScaleFactor::Times1 };
        let src_op = get_mem_op(self.p(), src_addr, offset_reg, offset_imm, scale_factor);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc.m() = self.pc_offset() as u32;
        }
        match type_.value() {
            LoadTypeValue::I32Load8U | LoadTypeValue::I64Load8U => {
                self.movzxbl::<Operand>(dst.gp(), src_op);
            }
            LoadTypeValue::I32Load8S => {
                self.movsxbl_operand(dst.gp(), src_op);
            }
            LoadTypeValue::I64Load8S => {
                self.movsxbq(dst.gp(), src_op);
            }
            LoadTypeValue::I32Load16U | LoadTypeValue::I64Load16U => {
                self.movzxwl(dst.gp(), src_op);
            }
            LoadTypeValue::I32Load16S => {
                self.movsxwl_operand(dst.gp(), src_op);
            }
            LoadTypeValue::I64Load16S => {
                self.movsxwq(dst.gp(), src_op);
            }
            LoadTypeValue::I32Load | LoadTypeValue::I64Load32U => {
                self.movl::<Register, Operand>(dst.gp(), src_op);
            }
            LoadTypeValue::I64Load32S => {
                self.movsxlq_operand(dst.gp(), src_op);
            }
            LoadTypeValue::I64Load => {
                self.movq::<Register, Operand>(dst.gp(), src_op);
            }
            LoadTypeValue::F32Load => {
                self.p().cast::<SharedMacroAssemblerBase>().movss(dst.fp(), src_op);
            }
            LoadTypeValue::F32LoadF16 => {
                if CpuFeatures::is_supported(CpuFeature::AVX2) {
                    self.vpbroadcastw_xmm_register::<Operand>(dst.fp(), src_op);
                } else {
                    self.vxorps(dst.fp(), dst.fp(), dst.fp());
                    if !trapping_load_pc.is_null() {
                        *trapping_load_pc.m() = self.pc_offset() as u32;
                    }
                    self.vpinsrw_operand(dst.fp(), dst.fp(), src_op, 0);
                }
                self.vcvtph2ps(dst.fp(), dst.fp());
            }
            LoadTypeValue::F64Load => {
                self.p().cast::<SharedMacroAssemblerBase>().movsd(dst.fp(), src_op);
            }
            LoadTypeValue::S128Load => {
                self.p().cast::<SharedMacroAssemblerBase>().movdqu(dst.fp(), src_op);
            }
        }
    }

    #[inline]
    pub unsafe fn store(
        &self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        src: LiftoffRegister,
        type_: StoreType,
        p6: LiftoffRegList,
        trapping_store_pc: Ptr<u32>,
        p8: bool,
        i64_offset: bool,
    ) {
        if offset_reg.ne(NO_REG.base) && !i64_offset {}
        let dst_op = get_mem_op(self.p(), dst_addr, offset_reg, offset_imm, ScaleFactor::Times1);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc.m() = self.pc_offset() as u32;
        }
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                self.movb_operand(dst_op, src.gp());
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                self.movw_operand(dst_op, src.gp());
            }
            StoreTypeValue::I32Store | StoreTypeValue::I64Store32 => {
                self.movl::<Operand, Register>(dst_op, src.gp());
            }
            StoreTypeValue::I64Store => {
                self.movq::<Operand, Register>(dst_op, src.gp());
            }
            StoreTypeValue::F32Store => {
                self.p().cast::<SharedMacroAssemblerBase>().movss(dst_op, src.fp());
            }
            StoreTypeValue::F32StoreF16 => {
                self.vcvtps2ph_xmm_register(SCRATCH_DOUBLE_REG, src.fp(), 0);
                if !trapping_store_pc.is_null() {
                    *trapping_store_pc.m() = self.pc_offset() as u32;
                }
                self.p().cast::<SharedMacroAssemblerBase>().pextrw(dst_op, SCRATCH_DOUBLE_REG, 0);
            }
            StoreTypeValue::F64Store => {
                self.p().cast::<SharedMacroAssemblerBase>().movsd(dst_op, src.fp());
            }
            StoreTypeValue::S128Store => {
                self.p().cast::<SharedMacroAssemblerBase>().movdqu(dst_op, src.fp());
            }
        }
    }

    // Store the integer or float constant {value} (sign-extended for 64-bit
    // stores) as an immediate. Only implemented on architectures where
    // {can_store_const} can return true.

    #[inline]
    pub unsafe fn store_const(
        &self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: i32,
        type_: StoreType,
        trapping_store_pc: Ptr<u32>,
        i64_offset: bool,
    ) {
        if offset_reg.ne(NO_REG.base) && !i64_offset {}
        let dst_op = get_mem_op(self.p(), dst_addr, offset_reg, offset_imm, ScaleFactor::Times1);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc.m() = self.pc_offset() as u32;
        }
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                self.movb_operand_immediate(dst_op, Immediate::new(value));
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                self.movw_operand_immediate(dst_op, Immediate::new(value));
            }
            StoreTypeValue::I32Store | StoreTypeValue::I64Store32 | StoreTypeValue::F32Store => {
                self.movl::<Operand, Immediate>(dst_op, Immediate::new(value));
            }
            StoreTypeValue::I64Store | StoreTypeValue::F64Store => {
                // The 32-bit immediate is sign-extended, matching how Liftoff keeps
                // 64-bit constants.
                self.movq::<Operand, Immediate>(dst_op, Immediate::new(value));
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn atomic_store(
        &self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        src: LiftoffRegister,
        type_: StoreType,
        trapping_store_pc: Ptr<u32>,
        memory_order: AtomicMemoryOrder,
        p8: LiftoffRegList,
        i64_offset: bool,
    ) {
        rt::dcheck!(memory_order == atomic_memory_order::SEQ_CST || memory_order == atomic_memory_order::ACQ_REL);
        if memory_order == atomic_memory_order::ACQ_REL {
            // x64 stores have release semantics.
            self.store(
                dst_addr,
                offset_reg,
                offset_imm,
                src,
                type_,
                LiftoffRegList::new(),
                trapping_store_pc,
                true,
                i64_offset,
            );
            return;
        }
        if offset_reg.ne(NO_REG.base) && !i64_offset {}
        let dst_op = get_mem_op(self.p(), dst_addr, offset_reg, offset_imm, ScaleFactor::Times1);
        let mut src_reg = src.gp();
        if self.cache_state_mut().is_used(src) {
            self.movq::<Register, Register>(SCRATCH_REGISTER, src_reg);
            src_reg = SCRATCH_REGISTER;
        }
        if !trapping_store_pc.is_null() {
            *trapping_store_pc.m() = self.pc_offset() as u32;
        }
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                self.xchgb(src_reg, dst_op);
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                self.xchgw(src_reg, dst_op);
            }
            StoreTypeValue::I32Store | StoreTypeValue::I64Store32 => {
                self.xchgl(src_reg, dst_op);
            }
            StoreTypeValue::I64Store => {
                self.xchgq::<Operand>(src_reg, dst_op);
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn atomic_add(
        &self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        mut value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: Ptr<u32>,
        i64_offset: bool,
    ) {
        if offset_reg.ne(NO_REG.base) && !i64_offset {}
        rt::dcheck!(!self.cache_state_mut().is_used(result));
        if self.cache_state_mut().is_used(value) {
            // We cannot overwrite {value}, but the {value} register is changed in the
            // code we generate. Therefore we copy {value} to {result} and use the
            // {result} register in the code below.
            self.movq::<Register, Register>(result.gp(), value.gp());
            value = result;
        }
        let dst_op = get_mem_op(self.p(), dst_addr, offset_reg, offset_imm, ScaleFactor::Times1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc.m() = self.pc_offset() as u32;
        }
        self.lock();
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                self.xaddb(dst_op, value.gp());
                self.movzxbq_register(result.gp(), value.gp());
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                self.xaddw(dst_op, value.gp());
                self.movzxwq::<Register>(result.gp(), value.gp());
            }
            StoreTypeValue::I32Store | StoreTypeValue::I64Store32 => {
                self.xaddl(dst_op, value.gp());
                if !value.eq(result) {
                    self.movq::<Register, Register>(result.gp(), value.gp());
                }
            }
            StoreTypeValue::I64Store => {
                self.xaddq(dst_op, value.gp());
                if !value.eq(result) {
                    self.movq::<Register, Register>(result.gp(), value.gp());
                }
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn atomic_sub(
        &self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        mut value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: Ptr<u32>,
        i64_offset: bool,
    ) {
        if offset_reg.ne(NO_REG.base) && !i64_offset {}
        let dont_overwrite = self.cache_state_mut().used_registers.bitor(LiftoffRegList::with_regs(dst_addr));
        if offset_reg.ne(NO_REG.base) {
            dont_overwrite.set(offset_reg);
        }
        rt::dcheck!(!dont_overwrite.has(result));
        if dont_overwrite.has(value) {
            // We cannot overwrite {value}, but the {value} register is changed in the
            // code we generate. Therefore we copy {value} to {result} and use the
            // {result} register in the code below.
            self.movq::<Register, Register>(result.gp(), value.gp());
            value = result;
        }
        let dst_op = get_mem_op(self.p(), dst_addr, offset_reg, offset_imm, ScaleFactor::Times1);
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                rt::dcheck!(trapping_load_pc.is_null());
                self.negb(value.gp());
                self.lock();
                self.xaddb(dst_op, value.gp());
                self.movzxbq_register(result.gp(), value.gp());
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                rt::dcheck!(trapping_load_pc.is_null());
                self.negw(value.gp());
                self.lock();
                self.xaddw(dst_op, value.gp());
                self.movzxwq::<Register>(result.gp(), value.gp());
            }
            StoreTypeValue::I32Store | StoreTypeValue::I64Store32 => {
                self.negl(value.gp());
                if !trapping_load_pc.is_null() {
                    *trapping_load_pc.m() = self.pc_offset() as u32;
                }
                self.lock();
                self.xaddl(dst_op, value.gp());
                if !value.eq(result) {
                    self.movq::<Register, Register>(result.gp(), value.gp());
                }
            }
            StoreTypeValue::I64Store => {
                self.negq(value.gp());
                if !trapping_load_pc.is_null() {
                    *trapping_load_pc.m() = self.pc_offset() as u32;
                }
                self.lock();
                self.xaddq(dst_op, value.gp());
                if !value.eq(result) {
                    self.movq::<Register, Register>(result.gp(), value.gp());
                }
            }
            _ => {
                unreachable!();
            }
        }
    }
}

#[inline]
pub unsafe fn atomic_binop(
    lasm: Ptr<LiftoffAssembler>,
    opl: rt::MemberFn,
    opq: rt::MemberFn,
    mut dst_addr: Register,
    mut offset_reg: Register,
    offset_imm: usize,
    value: LiftoffRegister,
    result: LiftoffRegister,
    type_: StoreType,
    trapping_load_pc: Ptr<u32>,
    i64_offset: bool,
) {
    if offset_reg.ne(NO_REG.base) && !i64_offset {}
    rt::dcheck!(!lasm.cache_state_mut().is_used(result));
    let mut value_reg = value.gp();
    // The cmpxchg instruction uses rax to store the old value of the
    // compare-exchange primitive. Therefore we have to spill the register and
    // move any use to another register.
    let mut pinned = LiftoffRegList::with_regs_3(dst_addr, value_reg);
    if offset_reg.ne(NO_REG.base) {
        pinned.set(offset_reg);
    }
    lasm.clear_register(RAX, initializer_list::of(&[dst_addr.p(), offset_reg.p(), value_reg.p()]), pinned.p());
    let dst_op = get_mem_op(lasm, dst_addr, offset_reg, offset_imm, ScaleFactor::Times1);
    match type_.value() {
        StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
            rt::dcheck!(trapping_load_pc.is_null());
            let mut binop = Label::new();
            lasm.xorq_register::<Register>(RAX, RAX);
            lasm.movb(RAX, dst_op);
            lasm.bind(binop.p());
            lasm.movl::<Register, Register>(SCRATCH_REGISTER, RAX);
            opl.get::<unsafe fn(*mut Assembler, u8, u8), _>(lasm.cast::<Assembler>())(
                opl.adjust(lasm.cast::<Assembler>()).raw(),
                rt::same_bytes(SCRATCH_REGISTER),
                rt::same_bytes(value_reg),
            );
            lasm.lock();
            lasm.cmpxchgb(dst_op, SCRATCH_REGISTER);
            lasm.j(Condition::NotEqual, binop.p(), LabelDistance::Far);
        }
        StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
            rt::dcheck!(trapping_load_pc.is_null());
            let mut binop = Label::new();
            lasm.xorq_register::<Register>(RAX, RAX);
            lasm.movw(RAX, dst_op);
            lasm.bind(binop.p());
            lasm.movl::<Register, Register>(SCRATCH_REGISTER, RAX);
            opl.get::<unsafe fn(*mut Assembler, u8, u8), _>(lasm.cast::<Assembler>())(
                opl.adjust(lasm.cast::<Assembler>()).raw(),
                rt::same_bytes(SCRATCH_REGISTER),
                rt::same_bytes(value_reg),
            );
            lasm.lock();
            lasm.cmpxchgw(dst_op, SCRATCH_REGISTER);
            lasm.j(Condition::NotEqual, binop.p(), LabelDistance::Far);
        }
        StoreTypeValue::I32Store | StoreTypeValue::I64Store32 => {
            let mut binop = Label::new();
            if !trapping_load_pc.is_null() {
                *trapping_load_pc.m() = lasm.pc_offset() as u32;
            }
            lasm.movl::<Register, Operand>(RAX, dst_op);
            lasm.bind(binop.p());
            lasm.movl::<Register, Register>(SCRATCH_REGISTER, RAX);
            opl.get::<unsafe fn(*mut Assembler, u8, u8), _>(lasm.cast::<Assembler>())(
                opl.adjust(lasm.cast::<Assembler>()).raw(),
                rt::same_bytes(SCRATCH_REGISTER),
                rt::same_bytes(value_reg),
            );
            lasm.lock();
            lasm.cmpxchgl(dst_op, SCRATCH_REGISTER);
            lasm.j(Condition::NotEqual, binop.p(), LabelDistance::Far);
        }
        StoreTypeValue::I64Store => {
            let mut binop = Label::new();
            if !trapping_load_pc.is_null() {
                *trapping_load_pc.m() = lasm.pc_offset() as u32;
            }
            lasm.movq::<Register, Operand>(RAX, dst_op);
            lasm.bind(binop.p());
            lasm.movq::<Register, Register>(SCRATCH_REGISTER, RAX);
            opq.get::<unsafe fn(*mut Assembler, u8, u8), _>(lasm.cast::<Assembler>())(
                opq.adjust(lasm.cast::<Assembler>()).raw(),
                rt::same_bytes(SCRATCH_REGISTER),
                rt::same_bytes(value_reg),
            );
            lasm.lock();
            lasm.cmpxchgq(dst_op, SCRATCH_REGISTER);
            lasm.j(Condition::NotEqual, binop.p(), LabelDistance::Far);
        }
        _ => {
            unreachable!();
        }
    }
    if result.gp().ne(RAX.base) {
        lasm.movq::<Register, Register>(result.gp(), RAX);
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn atomic_and(
        &self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: Ptr<u32>,
        i64_offset: bool,
    ) {
        atomic_binop(
            self.p(),
            rt::MemberFn::new(Assembler::andl_plain as unsafe fn(*mut Assembler, u8, u8)),
            rt::MemberFn::new(Assembler::andq_plain as unsafe fn(*mut Assembler, u8, u8)),
            dst_addr,
            offset_reg,
            offset_imm,
            value,
            result,
            type_,
            trapping_load_pc,
            i64_offset,
        );
    }

    #[inline]
    pub unsafe fn atomic_or(
        &self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: Ptr<u32>,
        i64_offset: bool,
    ) {
        atomic_binop(
            self.p(),
            rt::MemberFn::new(Assembler::orl_plain as unsafe fn(*mut Assembler, u8, u8)),
            rt::MemberFn::new(Assembler::orq_plain as unsafe fn(*mut Assembler, u8, u8)),
            dst_addr,
            offset_reg,
            offset_imm,
            value,
            result,
            type_,
            trapping_load_pc,
            i64_offset,
        );
    }

    #[inline]
    pub unsafe fn atomic_xor(
        &self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: Ptr<u32>,
        i64_offset: bool,
    ) {
        atomic_binop(
            self.p(),
            rt::MemberFn::new(Assembler::xorl_plain as unsafe fn(*mut Assembler, u8, u8)),
            rt::MemberFn::new(Assembler::xorq_plain as unsafe fn(*mut Assembler, u8, u8)),
            dst_addr,
            offset_reg,
            offset_imm,
            value,
            result,
            type_,
            trapping_load_pc,
            i64_offset,
        );
    }

    #[inline]
    pub unsafe fn atomic_exchange(
        &self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        mut value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: Ptr<u32>,
        i64_offset: bool,
    ) {
        if offset_reg.ne(NO_REG.base) && !i64_offset {}
        rt::dcheck!(!self.cache_state_mut().is_used(result));
        if self.cache_state_mut().is_used(value) {
            // We cannot overwrite {value}, but the {value} register is changed in the
            // code we generate. Therefore we copy {value} to {result} and use the
            // {result} register in the code below.
            self.movq::<Register, Register>(result.gp(), value.gp());
            value = result;
        }
        let dst_op = get_mem_op(self.p(), dst_addr, offset_reg, offset_imm, ScaleFactor::Times1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc.m() = self.pc_offset() as u32;
        }
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                self.xchgb(value.gp(), dst_op);
                self.movzxbq_register(result.gp(), value.gp());
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                self.xchgw(value.gp(), dst_op);
                self.movzxwq::<Register>(result.gp(), value.gp());
            }
            StoreTypeValue::I32Store | StoreTypeValue::I64Store32 => {
                self.xchgl(value.gp(), dst_op);
                if !value.eq(result) {
                    self.movq::<Register, Register>(result.gp(), value.gp());
                }
            }
            StoreTypeValue::I64Store => {
                self.xchgq::<Operand>(value.gp(), dst_op);
                if !value.eq(result) {
                    self.movq::<Register, Register>(result.gp(), value.gp());
                }
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn atomic_exchange_tagged_pointer(
        &self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: LiftoffRegister,
        result: LiftoffRegister,
        trapping_load_pc: Ptr<u32>,
        pinned: LiftoffRegList,
    ) {
        offset_reg.ne(NO_REG.base);
        rt::dcheck!(!self.cache_state_mut().is_used(result));
        self.movq::<Register, Register>(result.gp(), value.gp());
        let dst_op = get_mem_op(self.p(), dst_addr, offset_reg, offset_imm, ScaleFactor::Times1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc.m() = self.pc_offset() as u32;
        }
        self.xchgl(result.gp(), dst_op);
        self.orq_register::<Register>(result.gp(), PTR_COMPR_CAGE_BASE_REGISTER);
        if FlagValues::DISABLE_WRITE_BARRIERS.to_value() {
            return;
        }
        self.emit_write_barrier(dst_addr, dst_op, value.gp(), pinned);
    }

    #[inline]
    pub unsafe fn atomic_compare_exchange(
        &self,
        mut dst_addr: Register,
        mut offset_reg: Register,
        offset_imm: usize,
        expected: LiftoffRegister,
        new_value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: Ptr<u32>,
        i64_offset: bool,
    ) {
        if offset_reg.ne(NO_REG.base) && !i64_offset {}
        let mut value_reg = new_value.gp();
        // The cmpxchg instruction uses rax to store the old value of the
        // compare-exchange primitive. Therefore we have to spill the register and
        // move any use to another register.
        let mut pinned = LiftoffRegList::with_regs_2(dst_addr, expected, value_reg);
        if offset_reg.ne(NO_REG.base) {
            pinned.set(offset_reg);
        }
        self.clear_register(RAX, initializer_list::of(&[dst_addr.p(), offset_reg.p(), value_reg.p()]), pinned.p());
        if expected.gp().ne(RAX.base) {
            self.movq::<Register, Register>(RAX, expected.gp());
        }
        let dst_op = get_mem_op(self.p(), dst_addr, offset_reg, offset_imm, ScaleFactor::Times1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc.m() = self.pc_offset() as u32;
        }
        self.lock();
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                self.cmpxchgb(dst_op, value_reg);
                self.movzxbq_register(result.gp(), RAX);
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                self.cmpxchgw(dst_op, value_reg);
                self.movzxwq::<Register>(result.gp(), RAX);
            }
            StoreTypeValue::I32Store => {
                self.cmpxchgl(dst_op, value_reg);
                if result.gp().ne(RAX.base) {
                    self.movl::<Register, Register>(result.gp(), RAX);
                }
            }
            StoreTypeValue::I64Store32 => {
                self.cmpxchgl(dst_op, value_reg);
                // Zero extension.
                self.movl::<Register, Register>(result.gp(), RAX);
            }
            StoreTypeValue::I64Store => {
                self.cmpxchgq(dst_op, value_reg);
                if result.gp().ne(RAX.base) {
                    self.movq::<Register, Register>(result.gp(), RAX);
                }
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn atomic_compare_exchange_tagged_pointer(
        &self,
        mut dst_addr: Register,
        mut offset_reg: Register,
        offset_imm: usize,
        expected: LiftoffRegister,
        new_value: LiftoffRegister,
        result: LiftoffRegister,
        trapping_load_pc: Ptr<u32>,
        mut pinned: LiftoffRegList,
    ) {
        offset_reg.ne(NO_REG.base);
        // "Save" the value to be stored as it is needed for the write barrier.
        let mut new_value_for_write_barrier =
            pinned.set_liftoff_register(self.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        self.movq::<Register, Register>(new_value_for_write_barrier, new_value.gp());
        let mut value_reg = new_value.gp();
        // The cmpxchg instruction uses rax to store the old value of the
        // compare-exchange primitive. Therefore we have to spill the register and
        // move any use to another register.
        self.clear_register(
            RAX,
            initializer_list::of(&[dst_addr.p(), offset_reg.p(), value_reg.p(), new_value_for_write_barrier.p()]),
            pinned.p(),
        );
        if expected.gp().ne(RAX.base) {
            self.movq::<Register, Register>(RAX, expected.gp());
        }
        let dst_op = get_mem_op(self.p(), dst_addr, offset_reg, offset_imm, ScaleFactor::Times1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc.m() = self.pc_offset() as u32;
        }
        self.lock();
        self.cmpxchgl(dst_op, value_reg);
        if result.gp().ne(RAX.base) {
            self.movl::<Register, Register>(result.gp(), RAX);
        }
        if !FlagValues::DISABLE_WRITE_BARRIERS.to_value() {
            let mut done = Label::new();
            let distance = LabelDistance::Near;
            self.j(Condition::NotEqual, done.p(), distance);
            self.emit_write_barrier(dst_addr, dst_op, new_value_for_write_barrier, pinned);
            self.bind(done.p());
        }
        // Pointer decompression needs to use an or instead of an add as
        // value_reg is a full pointer. If the expected value stored in rax matches
        // the expected value, rax is left unmodified which already contains a
        // decompressed pointer. Now, if result.gp() is rax, we don't emit the movl
        // above and result.gp() holds the full decompressed pointer and doing an
        // add here would decompress twice. Using an or means decompressing the
        // value if it isn't already decompressed but keeping it unmodified
        // otherwise.
        self.orq_register::<Register>(result.gp(), PTR_COMPR_CAGE_BASE_REGISTER);
    }

    #[inline]
    pub unsafe fn atomic_fence(&self, order: AtomicMemoryOrder) {
        if order == atomic_memory_order::SEQ_CST {
            self.mfence();
            // DCHECK_EQ(order, AtomicMemoryOrder::ACQ_REL);
        }
    }

    #[inline]
    pub unsafe fn pause(&self) { Assembler::pause(self); }

    #[inline]
    pub unsafe fn load_caller_frame_slot(&self, dst: LiftoffRegister, caller_slot_idx: u32, kind: ValueKind) {
        rt::local!(
            src = Operand::construct(RBP, SYSTEM_POINTER_SIZE.wrapping_mul((caller_slot_idx as i32).wrapping_add(1)))
        );
        load_from_stack(self.p(), dst, *src, kind);
    }

    #[inline]
    pub unsafe fn store_caller_frame_slot(&self, src: LiftoffRegister, caller_slot_idx: u32, kind: ValueKind) {
        rt::local!(
            dst = Operand::construct(RBP, SYSTEM_POINTER_SIZE.wrapping_mul((caller_slot_idx as i32).wrapping_add(1)))
        );
        store_to_memory_liftoff_register(self.p(), *dst, src, kind);
    }

    #[inline]
    pub unsafe fn load_return_stack_slot(&self, reg: LiftoffRegister, offset: i32, kind: ValueKind) {
        rt::local!(src = Operand::construct(RSP, offset));
        load_from_stack(self.p(), reg, *src, kind);
    }

    #[inline]
    pub unsafe fn move_stack_value(&self, dst_offset: u32, src_offset: u32, kind: ValueKind) {
        rt::dcheck!(dst_offset != src_offset);
        let dst = get_stack_slot(dst_offset as i32);
        let src = get_stack_slot(src_offset as i32);
        match Self::slot_size_for_type(kind) {
            4 => {
                self.movl::<Register, Operand>(SCRATCH_REGISTER, src);
                self.movl::<Operand, Register>(dst, SCRATCH_REGISTER);
            }
            8 => {
                self.movq::<Register, Operand>(SCRATCH_REGISTER, src);
                self.movq::<Operand, Register>(dst, SCRATCH_REGISTER);
            }
            16 => {
                self.p().cast::<SharedMacroAssemblerBase>().movdqu(SCRATCH_DOUBLE_REG, src);
                self.p().cast::<SharedMacroAssemblerBase>().movdqu(dst, SCRATCH_DOUBLE_REG);
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn move_(&self, dst: Register, src: Register, kind: ValueKind) {
        // DCHECK_NE(dst, src);
        if matches!(kind, ValueKind::I32) {
            self.movl::<Register, Register>(dst, src);
        } else {
            rt::dcheck!(matches!(kind, ValueKind::I64) || is_reference(kind));
            self.movq::<Register, Register>(dst, src);
        }
    }

    #[inline]
    pub unsafe fn move_xmm_register(&self, dst: XMMRegister, src: XMMRegister, kind: ValueKind) {
        // DCHECK_NE(dst, src);
        if matches!(kind, ValueKind::F32) {
            self.p().cast::<SharedMacroAssemblerBase>().movss_xmm_register(dst, src);
        } else if matches!(kind, ValueKind::F64) {
            self.p().cast::<SharedMacroAssemblerBase>().movsd_xmm_register(dst, src);
        } else {
            rt::dcheck!(matches!(kind, ValueKind::S128));
            self.p().cast::<SharedMacroAssemblerBase>().movapd(dst, src);
        }
    }

    #[inline]
    pub unsafe fn spill_i32_liftoff_register(&self, offset: i32, reg: LiftoffRegister, kind: ValueKind) {
        self.record_used_spill_offset(offset);
        let dst = get_stack_slot(offset);
        match kind {
            ValueKind::I32 => {
                self.movl::<Operand, Register>(dst, reg.gp());
            }
            ValueKind::I64 | ValueKind::RefNull | ValueKind::Ref => {
                self.movq::<Operand, Register>(dst, reg.gp());
            }
            ValueKind::F32 => {
                self.p().cast::<SharedMacroAssemblerBase>().movss(dst, reg.fp());
            }
            ValueKind::F64 => {
                self.p().cast::<SharedMacroAssemblerBase>().movsd(dst, reg.fp());
            }
            ValueKind::S128 => {
                self.p().cast::<SharedMacroAssemblerBase>().movdqu(dst, reg.fp());
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn spill_i32(&self, offset: i32, value: WasmValue) {
        self.record_used_spill_offset(offset);
        let dst = get_stack_slot(offset);
        match value.type_().kind() {
            ValueKind::I32 => {
                self.movl::<Operand, Immediate>(dst, Immediate::new(value.to_i32()));
            }
            ValueKind::F32 => {
                self.movl::<Operand, Immediate>(dst, Immediate::new(value.to_f32_boxed().get_bits() as i32));
            }
            ValueKind::I64 | ValueKind::F64 => {
                let val64 = if matches!(value.type_().kind(), ValueKind::I64) {
                    value.to_i64() as usize
                } else {
                    value.to_f64_boxed().get_bits()
                } as isize;
                if is_int32(val64) {
                    // Sign extend low word.
                    self.movq::<Operand, Immediate>(dst, Immediate::new(val64 as i32));
                } else if is_uint32_isize(val64) {
                    // Zero extend low word.
                    self.movl::<Register, Immediate>(SCRATCH_REGISTER, Immediate::new(val64 as i32));
                    self.movq::<Operand, Register>(dst, SCRATCH_REGISTER);
                } else {
                    self.movq_register(SCRATCH_REGISTER, val64);
                    self.movq::<Operand, Register>(dst, SCRATCH_REGISTER);
                }
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn fill(&self, reg: LiftoffRegister, offset: i32, kind: ValueKind) {
        load_from_stack(self.p(), reg, get_stack_slot(offset), kind);
    }

    /// Only used on 32-bit systems: Fill a register from a "half stack slot", i.e.
    /// 4 bytes on the stack holding half of a 64-bit value.
    #[inline]
    pub unsafe fn fill_i64_half(&self, p1: Register, offset: i32, p3: RegPairHalf) { unreachable!() }

    #[inline]
    pub unsafe fn fill_stack_slots_with_zero(&self, start: i32, size: i32) {
        rt::dcheck!(0 < size);
        self.record_used_spill_offset(start.wrapping_add(size));
        if size <= 3 * Self::STACK_SLOT_SIZE {
            // Special straight-line code for up to three slots
            // (7-10 bytes per slot: REX C7 <1-4 bytes op> <4 bytes imm>),
            // And a movd (6-9 byte) when size % 8 != 0;
            let mut remainder = size as u32;
            while remainder >= Self::STACK_SLOT_SIZE as u32 {
                self.movq::<Operand, Immediate>(
                    get_stack_slot(start.wrapping_add(remainder as i32)),
                    Immediate::new(0),
                );
                remainder -= Self::STACK_SLOT_SIZE as u32;
            }
            rt::dcheck!(remainder == 4 || remainder == 0);
            if remainder != 0 {
                self.movl::<Operand, Immediate>(
                    get_stack_slot(start.wrapping_add(remainder as i32)),
                    Immediate::new(0),
                );
            }
        } else {
            // General case for bigger counts.
            // This sequence takes 19-22 bytes (3 for pushes, 4-7 for lea, 2 for xor, 5
            // for mov, 2 for repstosl, 3 for pops).
            self.pushq(RAX);
            self.pushq(RCX);
            self.pushq(RDI);
            self.leaq(RDI, get_stack_slot(start.wrapping_add(size)));
            self.xorl_register::<Register>(RAX, RAX);
            // Convert size (bytes) to doublewords (4-bytes).
            self.movl::<Register, Immediate>(RCX, Immediate::new(size / 4));
            self.repstosl();
            self.popq(RDI);
            self.popq(RCX);
            self.popq(RAX);
        }
    }

    #[inline]
    pub unsafe fn load_spill_address(&self, dst: Register, offset: i32, p3: ValueKind) {
        self.leaq(dst, get_stack_slot(offset));
    }

    #[inline]
    pub unsafe fn emit_trace_instruction(&self, markid: u32) {
        Assembler::emit_trace_instruction(self, Immediate::new(markid as i32));
    }

    /// i32 binops.
    #[inline]
    pub unsafe fn emit_i32_add(&self, dst: Register, lhs: Register, rhs: Register) {
        if lhs.ne(dst.base) {
            self.leal(dst, {
                rt::local!(v = Operand::construct_with_index(lhs, rhs, ScaleFactor::Times1, 0));
                *v
            });
        } else {
            self.addl::<Register, Register>(dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_i32_addi(&self, dst: Register, lhs: Register, imm: i32) {
        if lhs.ne(dst.base) {
            self.leal(dst, {
                rt::local!(v = Operand::construct(lhs, imm));
                *v
            });
        } else {
            self.addl::<Register, Immediate>(dst, Immediate::new(imm));
        }
    }

    #[inline]
    pub unsafe fn emit_i32_sub(&self, dst: Register, lhs: Register, rhs: Register) {
        if dst.ne(rhs.base) {
            // Default path.
            if dst.ne(lhs.base) {
                self.movl::<Register, Register>(dst, lhs);
            }
            self.subl::<Register, Register>(dst, rhs);
        } else if lhs.eq(rhs.base) {
            // Degenerate case.
            self.xorl_register::<Register>(dst, dst);
        } else {
            // Emit {dst = lhs + -rhs} if dst == rhs.
            self.negl(dst);
            self.addl::<Register, Register>(dst, lhs);
        }
    }

    #[inline]
    pub unsafe fn emit_i32_subi(&self, dst: Register, lhs: Register, imm: i32) {
        if dst.ne(lhs.base) {
            self.leal(dst, {
                rt::local!(v = Operand::construct(lhs, negate_with_wraparound(imm)));
                *v
            });
        } else {
            self.subl::<Register, Immediate>(dst, Immediate::new(imm));
        }
    }
}

pub unsafe fn emit_commutative_bin_op_andl(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, rhs: Register) {
    if dst.eq(rhs.base) {
        assm.andl_register::<Register>(dst, lhs);
    } else {
        if dst.ne(lhs.base) {
            assm.movl::<Register, Register>(dst, lhs);
        }
        assm.andl_register::<Register>(dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_andq(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, rhs: Register) {
    if dst.eq(rhs.base) {
        assm.andq_register::<Register>(dst, lhs);
    } else {
        if dst.ne(lhs.base) {
            assm.movq::<Register, Register>(dst, lhs);
        }
        assm.andq_register::<Register>(dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_imull(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, rhs: Register) {
    if dst.eq(rhs.base) {
        assm.imull_register_with_ps_register(dst, lhs);
    } else {
        if dst.ne(lhs.base) {
            assm.movl::<Register, Register>(dst, lhs);
        }
        assm.imull_register_with_ps_register(dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_imulq(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, rhs: Register) {
    if dst.eq(rhs.base) {
        assm.imulq_register_with_ps_register(dst, lhs);
    } else {
        if dst.ne(lhs.base) {
            assm.movq::<Register, Register>(dst, lhs);
        }
        assm.imulq_register_with_ps_register(dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_orl(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, rhs: Register) {
    if dst.eq(rhs.base) {
        assm.orl_register::<Register>(dst, lhs);
    } else {
        if dst.ne(lhs.base) {
            assm.movl::<Register, Register>(dst, lhs);
        }
        assm.orl_register::<Register>(dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_orq(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, rhs: Register) {
    if dst.eq(rhs.base) {
        assm.orq_register::<Register>(dst, lhs);
    } else {
        if dst.ne(lhs.base) {
            assm.movq::<Register, Register>(dst, lhs);
        }
        assm.orq_register::<Register>(dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_xorl(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, rhs: Register) {
    if dst.eq(rhs.base) {
        assm.xorl_register::<Register>(dst, lhs);
    } else {
        if dst.ne(lhs.base) {
            assm.movl::<Register, Register>(dst, lhs);
        }
        assm.xorl_register::<Register>(dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_xorq(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, rhs: Register) {
    if dst.eq(rhs.base) {
        assm.xorq_register::<Register>(dst, lhs);
    } else {
        if dst.ne(lhs.base) {
            assm.movq::<Register, Register>(dst, lhs);
        }
        assm.xorq_register::<Register>(dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_imm_andl(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, imm: i32) {
    if dst.ne(lhs.base) {
        assm.movl::<Register, Register>(dst, lhs);
    }
    assm.andl_register::<Immediate>(dst, Immediate::new(imm));
}

pub unsafe fn emit_commutative_bin_op_imm_andq(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, imm: i32) {
    if dst.ne(lhs.base) {
        assm.movq::<Register, Register>(dst, lhs);
    }
    assm.andq_register::<Immediate>(dst, Immediate::new(imm));
}

pub unsafe fn emit_commutative_bin_op_imm_orl(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, imm: i32) {
    if dst.ne(lhs.base) {
        assm.movl::<Register, Register>(dst, lhs);
    }
    assm.orl_register::<Immediate>(dst, Immediate::new(imm));
}

pub unsafe fn emit_commutative_bin_op_imm_orq(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, imm: i32) {
    if dst.ne(lhs.base) {
        assm.movq::<Register, Register>(dst, lhs);
    }
    assm.orq_register::<Immediate>(dst, Immediate::new(imm));
}

pub unsafe fn emit_commutative_bin_op_imm_xorl(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, imm: i32) {
    if dst.ne(lhs.base) {
        assm.movl::<Register, Register>(dst, lhs);
    }
    assm.xorl_register::<Immediate>(dst, Immediate::new(imm));
}

pub unsafe fn emit_commutative_bin_op_imm_xorq(assm: Ptr<LiftoffAssembler>, dst: Register, lhs: Register, imm: i32) {
    if dst.ne(lhs.base) {
        assm.movq::<Register, Register>(dst, lhs);
    }
    assm.xorq_register::<Immediate>(dst, Immediate::new(imm));
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i32_mul(&self, dst: Register, lhs: Register, rhs: Register) {
        emit_commutative_bin_op_imull(self.p(), dst, lhs, rhs);
    }

    // Some architectures need certain fixed registers to be available for
    // division instructions. We need the ability to spill them before freezing
    // the cache state.

    #[inline]
    pub unsafe fn spill_div_registers(&self) { self.spill_registers(RAX, RDX); }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DivOrRem {
    Div,
    Rem,
}

pub unsafe fn emit_int_div_or_rem<const DIV_OR_REM: u8, const N: i8>(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    lhs: Register,
    mut rhs: Register,
    trap_div_by_zero: Ptr<Label>,
    trap_div_unrepresentable: Ptr<Label>,
) {
    let needs_unrepresentable_check = DIV_OR_REM as u8 == DivOrRem::Div as u8;
    let special_case_minus_1 = DIV_OR_REM as u8 == DivOrRem::Rem as u8;
    // DCHECK_EQ(needs_unrepresentable_check, trap_div_unrepresentable != nullptr);
    // For division, the lhs is always taken from {rdx:rax}. Callers need to
    // make sure these registers are unused. If {rhs} is stored in one of them,
    // move it to another temporary register.
    // DCHECK(assm->cache_state()->is_free(LiftoffRegister(rax)));
    // DCHECK(assm->cache_state()->is_free(LiftoffRegister(rdx)));
    if rhs.eq(RAX.base) || rhs.eq(RDX.base) {
        iop_2!(SCRATCH_REGISTER, rhs, assm, i32);
        rhs = SCRATCH_REGISTER;
    }
    // Check for division by zero.
    if size_of::<i32>() == 4 {
        assm.testl::<Register, Register>(rhs, rhs);
    } else {
        assm.testq_register::<Register>(rhs, rhs);
    }
    assm.j(Condition::ZERO, trap_div_by_zero, LabelDistance::Far);
    let mut done = Label::new();
    if needs_unrepresentable_check {
        // Check for {MIN_INT / -1}. This is unrepresentable.
        let mut do_div = Label::new();
        iop!(rhs, Immediate::new(-1), assm, i32);
        assm.j(Condition::NotEqual, do_div.p(), LabelDistance::Far);
        // {lhs} is min int if {lhs - 1} overflows.
        iop!(lhs, Immediate::new(1), assm, i32);
        assm.j(Condition::Overflow, trap_div_unrepresentable, LabelDistance::Far);
        assm.bind(do_div.p());
    } else if special_case_minus_1 {
        // {lhs % -1} is always 0 (needs to be special cased because {MIN_INT / -1}
        // cannot be computed).
        let mut do_rem = Label::new();
        iop!(rhs, Immediate::new(-1), assm, i32);
        assm.j(Condition::NotEqual, do_rem.p(), LabelDistance::Far);
        // clang-format off
        // (conflicts with presubmit checks because it is confused about "xor")
        if size_of::<i32>() == 4 {
            assm.xorl_register::<Register>(dst, dst);
        } else {
            assm.xorq_register::<Register>(dst, dst);
        }
        // clang-format on
        assm.jmp(done.p(), LabelDistance::Far);
        assm.bind(do_rem.p());
    }
    // Now move {lhs} into {eax}, then zero-extend or sign-extend into {edx}, then
    // do the division.
    if lhs.ne(RAX.base) {
        iop_2!(RAX, lhs, assm, i32);
    }
    // i32
    assm.cdq();
    assm.idivl(rhs);
    // Move back the result (in {eax} or {edx}) into the {dst} register.
    let result_reg = Register { base: RegisterBase::<Register> { reg_code: N, _of: PhantomData } };
    if dst.ne(result_reg.base) {
        iop_2!(dst, result_reg, assm, i32);
    }
    if special_case_minus_1 {
        assm.bind(done.p());
    }
}

pub unsafe fn emit_int_div_or_rem_isize<const DIV_OR_REM: u8, const N: i8>(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    lhs: Register,
    mut rhs: Register,
    trap_div_by_zero: Ptr<Label>,
    trap_div_unrepresentable: Ptr<Label>,
) {
    let needs_unrepresentable_check = DIV_OR_REM as u8 == DivOrRem::Div as u8;
    let special_case_minus_1 = DIV_OR_REM as u8 == DivOrRem::Rem as u8;
    // DCHECK_EQ(needs_unrepresentable_check, trap_div_unrepresentable != nullptr);
    // For division, the lhs is always taken from {rdx:rax}. Callers need to
    // make sure these registers are unused. If {rhs} is stored in one of them,
    // move it to another temporary register.
    // DCHECK(assm->cache_state()->is_free(LiftoffRegister(rax)));
    // DCHECK(assm->cache_state()->is_free(LiftoffRegister(rdx)));
    if rhs.eq(RAX.base) || rhs.eq(RDX.base) {
        iop_2!(SCRATCH_REGISTER, rhs, assm, isize);
        rhs = SCRATCH_REGISTER;
    }
    // Check for division by zero.
    if size_of::<isize>() == 4 {
        assm.testl::<Register, Register>(rhs, rhs);
    } else {
        assm.testq_register::<Register>(rhs, rhs);
    }
    assm.j(Condition::ZERO, trap_div_by_zero, LabelDistance::Far);
    let mut done = Label::new();
    if needs_unrepresentable_check {
        // Check for {MIN_INT / -1}. This is unrepresentable.
        let mut do_div = Label::new();
        iop!(rhs, Immediate::new(-1), assm, isize);
        assm.j(Condition::NotEqual, do_div.p(), LabelDistance::Far);
        // {lhs} is min int if {lhs - 1} overflows.
        iop!(lhs, Immediate::new(1), assm, isize);
        assm.j(Condition::Overflow, trap_div_unrepresentable, LabelDistance::Far);
        assm.bind(do_div.p());
    } else if special_case_minus_1 {
        // {lhs % -1} is always 0 (needs to be special cased because {MIN_INT / -1}
        // cannot be computed).
        let mut do_rem = Label::new();
        iop!(rhs, Immediate::new(-1), assm, isize);
        assm.j(Condition::NotEqual, do_rem.p(), LabelDistance::Far);
        // clang-format off
        // (conflicts with presubmit checks because it is confused about "xor")
        if size_of::<isize>() == 4 {
            assm.xorl_register::<Register>(dst, dst);
        } else {
            assm.xorq_register::<Register>(dst, dst);
        }
        // clang-format on
        assm.jmp(done.p(), LabelDistance::Far);
        assm.bind(do_rem.p());
    }
    // Now move {lhs} into {eax}, then zero-extend or sign-extend into {edx}, then
    // do the division.
    if lhs.ne(RAX.base) {
        iop_2!(RAX, lhs, assm, isize);
    }
    // i64
    assm.cqo();
    assm.idivq(rhs);
    // Move back the result (in {eax} or {edx}) into the {dst} register.
    let result_reg = Register { base: RegisterBase::<Register> { reg_code: N, _of: PhantomData } };
    if dst.ne(result_reg.base) {
        iop_2!(dst, result_reg, assm, isize);
    }
    if special_case_minus_1 {
        assm.bind(done.p());
    }
}

pub unsafe fn emit_int_div_or_rem_u32<const N: i8>(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    lhs: Register,
    mut rhs: Register,
    trap_div_by_zero: Ptr<Label>,
    trap_div_unrepresentable: Ptr<Label>,
) {
    let needs_unrepresentable_check = false;
    let special_case_minus_1 = false;
    // DCHECK_EQ(needs_unrepresentable_check, trap_div_unrepresentable != nullptr);
    // For division, the lhs is always taken from {rdx:rax}. Callers need to
    // make sure these registers are unused. If {rhs} is stored in one of them,
    // move it to another temporary register.
    // DCHECK(assm->cache_state()->is_free(LiftoffRegister(rax)));
    // DCHECK(assm->cache_state()->is_free(LiftoffRegister(rdx)));
    if rhs.eq(RAX.base) || rhs.eq(RDX.base) {
        iop_2!(SCRATCH_REGISTER, rhs, assm, u32);
        rhs = SCRATCH_REGISTER;
    }
    // Check for division by zero.
    if size_of::<u32>() == 4 {
        assm.testl::<Register, Register>(rhs, rhs);
    } else {
        assm.testq_register::<Register>(rhs, rhs);
    }
    assm.j(Condition::ZERO, trap_div_by_zero, LabelDistance::Far);
    let mut done = Label::new();
    if needs_unrepresentable_check {
        // Check for {MIN_INT / -1}. This is unrepresentable.
        let mut do_div = Label::new();
        iop!(rhs, Immediate::new(-1), assm, u32);
        assm.j(Condition::NotEqual, do_div.p(), LabelDistance::Far);
        // {lhs} is min int if {lhs - 1} overflows.
        iop!(lhs, Immediate::new(1), assm, u32);
        assm.j(Condition::Overflow, trap_div_unrepresentable, LabelDistance::Far);
        assm.bind(do_div.p());
    } else if special_case_minus_1 {
        // {lhs % -1} is always 0 (needs to be special cased because {MIN_INT / -1}
        // cannot be computed).
        let mut do_rem = Label::new();
        iop!(rhs, Immediate::new(-1), assm, u32);
        assm.j(Condition::NotEqual, do_rem.p(), LabelDistance::Far);
        // clang-format off
        // (conflicts with presubmit checks because it is confused about "xor")
        if size_of::<u32>() == 4 {
            assm.xorl_register::<Register>(dst, dst);
        } else {
            assm.xorq_register::<Register>(dst, dst);
        }
        // clang-format on
        assm.jmp(done.p(), LabelDistance::Far);
        assm.bind(do_rem.p());
    }
    // Now move {lhs} into {eax}, then zero-extend or sign-extend into {edx}, then
    // do the division.
    if lhs.ne(RAX.base) {
        iop_2!(RAX, lhs, assm, u32);
    }
    // u32
    assm.xorl_register::<Register>(RDX, RDX);
    assm.divl(rhs);
    // Move back the result (in {eax} or {edx}) into the {dst} register.
    let result_reg = Register { base: RegisterBase::<Register> { reg_code: N, _of: PhantomData } };
    if dst.ne(result_reg.base) {
        iop_2!(dst, result_reg, assm, u32);
    }
    if special_case_minus_1 {
        assm.bind(done.p());
    }
}

pub unsafe fn emit_int_div_or_rem_usize<const N: i8>(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    lhs: Register,
    mut rhs: Register,
    trap_div_by_zero: Ptr<Label>,
    trap_div_unrepresentable: Ptr<Label>,
) {
    let needs_unrepresentable_check = false;
    let special_case_minus_1 = false;
    // DCHECK_EQ(needs_unrepresentable_check, trap_div_unrepresentable != nullptr);
    // For division, the lhs is always taken from {rdx:rax}. Callers need to
    // make sure these registers are unused. If {rhs} is stored in one of them,
    // move it to another temporary register.
    // DCHECK(assm->cache_state()->is_free(LiftoffRegister(rax)));
    // DCHECK(assm->cache_state()->is_free(LiftoffRegister(rdx)));
    if rhs.eq(RAX.base) || rhs.eq(RDX.base) {
        iop_2!(SCRATCH_REGISTER, rhs, assm, usize);
        rhs = SCRATCH_REGISTER;
    }
    // Check for division by zero.
    if size_of::<usize>() == 4 {
        assm.testl::<Register, Register>(rhs, rhs);
    } else {
        assm.testq_register::<Register>(rhs, rhs);
    }
    assm.j(Condition::ZERO, trap_div_by_zero, LabelDistance::Far);
    let mut done = Label::new();
    if needs_unrepresentable_check {
        // Check for {MIN_INT / -1}. This is unrepresentable.
        let mut do_div = Label::new();
        iop!(rhs, Immediate::new(-1), assm, usize);
        assm.j(Condition::NotEqual, do_div.p(), LabelDistance::Far);
        // {lhs} is min int if {lhs - 1} overflows.
        iop!(lhs, Immediate::new(1), assm, usize);
        assm.j(Condition::Overflow, trap_div_unrepresentable, LabelDistance::Far);
        assm.bind(do_div.p());
    } else if special_case_minus_1 {
        // {lhs % -1} is always 0 (needs to be special cased because {MIN_INT / -1}
        // cannot be computed).
        let mut do_rem = Label::new();
        iop!(rhs, Immediate::new(-1), assm, usize);
        assm.j(Condition::NotEqual, do_rem.p(), LabelDistance::Far);
        // clang-format off
        // (conflicts with presubmit checks because it is confused about "xor")
        if size_of::<usize>() == 4 {
            assm.xorl_register::<Register>(dst, dst);
        } else {
            assm.xorq_register::<Register>(dst, dst);
        }
        // clang-format on
        assm.jmp(done.p(), LabelDistance::Far);
        assm.bind(do_rem.p());
    }
    // Now move {lhs} into {eax}, then zero-extend or sign-extend into {edx}, then
    // do the division.
    if lhs.ne(RAX.base) {
        iop_2!(RAX, lhs, assm, usize);
    }
    // u64
    assm.xorq_register::<Register>(RDX, RDX);
    assm.divq(rhs);
    // Move back the result (in {eax} or {edx}) into the {dst} register.
    let result_reg = Register { base: RegisterBase::<Register> { reg_code: N, _of: PhantomData } };
    if dst.ne(result_reg.base) {
        iop_2!(dst, result_reg, assm, usize);
    }
    if special_case_minus_1 {
        assm.bind(done.p());
    }
}

macro_rules! iop {
    ($a:expr, $a_2:expr, $assm:expr, $t:ty) => {
        if size_of::<$t>() == 4 {
            $assm.cmpl::<crate::src::codegen::x64::register_x64::Register, crate::src::codegen::x64::assembler_x64::Immediate>($a, $a_2);
        } else {
            $assm.cmpq::<crate::src::codegen::x64::register_x64::Register, crate::src::codegen::x64::assembler_x64::Immediate>($a, $a_2);
        }
    };
}
pub(crate) use iop;

macro_rules! iop_2 {
    ($a:expr, $a_2:expr, $assm:expr, $t:ty) => {
        if size_of::<$t>() == 4 {
            $assm.movl::<crate::src::codegen::x64::register_x64::Register, crate::src::codegen::x64::register_x64::Register>($a, $a_2);
        } else {
            $assm.movq::<crate::src::codegen::x64::register_x64::Register, crate::src::codegen::x64::register_x64::Register>($a, $a_2);
        }
    };
}
pub(crate) use iop_2;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i32_divs(
        &self,
        dst: Register,
        lhs: Register,
        rhs: Register,
        trap_div_by_zero: Ptr<Label>,
        trap_div_unrepresentable: Ptr<Label>,
    ) {
        emit_int_div_or_rem::<{ DivOrRem::Div as u8 }, 0>(
            self.p(),
            dst,
            lhs,
            rhs,
            trap_div_by_zero,
            trap_div_unrepresentable,
        );
    }

    #[inline]
    pub unsafe fn emit_i32_divu(&self, dst: Register, lhs: Register, rhs: Register, trap_div_by_zero: Ptr<Label>) {
        emit_int_div_or_rem_u32::<0>(self.p(), dst, lhs, rhs, trap_div_by_zero, Ptr::null());
    }

    #[inline]
    pub unsafe fn emit_i32_rems(&self, dst: Register, lhs: Register, rhs: Register, trap_div_by_zero: Ptr<Label>) {
        emit_int_div_or_rem::<{ DivOrRem::Rem as u8 }, 2>(self.p(), dst, lhs, rhs, trap_div_by_zero, Ptr::null());
    }

    #[inline]
    pub unsafe fn emit_i32_remu(&self, dst: Register, lhs: Register, rhs: Register, trap_div_by_zero: Ptr<Label>) {
        emit_int_div_or_rem_u32::<2>(self.p(), dst, lhs, rhs, trap_div_by_zero, Ptr::null());
    }

    #[inline]
    pub unsafe fn emit_i32_and(&self, dst: Register, lhs: Register, rhs: Register) {
        emit_commutative_bin_op_andl(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32_andi(&self, dst: Register, lhs: Register, imm: i32) {
        emit_commutative_bin_op_imm_andl(self.p(), dst, lhs, imm);
    }

    #[inline]
    pub unsafe fn emit_i32_or(&self, dst: Register, lhs: Register, rhs: Register) {
        emit_commutative_bin_op_orl(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32_ori(&self, dst: Register, lhs: Register, imm: i32) {
        emit_commutative_bin_op_imm_orl(self.p(), dst, lhs, imm);
    }

    #[inline]
    pub unsafe fn emit_i32_xor(&self, dst: Register, lhs: Register, rhs: Register) {
        emit_commutative_bin_op_xorl(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32_xori(&self, dst: Register, lhs: Register, imm: i32) {
        emit_commutative_bin_op_imm_xorl(self.p(), dst, lhs, imm);
    }
}

#[inline]
pub unsafe fn emit_shift_operation<const KIND: u8>(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    mut src: Register,
    amount: Register,
    emit_shift: rt::MemberFn,
) {
    // If dst is rcx, compute into the scratch register first, then move to rcx.
    if dst.eq(RCX.base) {
        assm.move_(SCRATCH_REGISTER, src, ValueKind::from_raw(KIND));
        if amount.ne(RCX.base) {
            assm.move_(RCX, amount, ValueKind::from_raw(KIND));
        }
        emit_shift.get::<unsafe fn(*mut Assembler, u8), _>(assm.cast::<Assembler>())(
            emit_shift.adjust(assm.cast::<Assembler>()).raw(),
            rt::same_bytes(SCRATCH_REGISTER),
        );
        assm.move_(RCX, SCRATCH_REGISTER, ValueKind::from_raw(KIND));
        return;
    }
    // Move amount into rcx. If rcx is in use, move its content into the scratch
    // register. If src is rcx, src is now the scratch register.
    let mut use_scratch = false;
    if amount.ne(RCX.base) {
        use_scratch = src.eq(RCX.base) || assm.cache_state_mut().is_used(LiftoffRegister::new(RCX));
        if use_scratch {
            assm.movq::<Register, Register>(SCRATCH_REGISTER, RCX);
        }
        if src.eq(RCX.base) {
            src = SCRATCH_REGISTER;
        }
        assm.move_(RCX, amount, ValueKind::from_raw(KIND));
    }
    // Do the actual shift.
    if dst.ne(src.base) {
        assm.move_(dst, src, ValueKind::from_raw(KIND));
    }
    emit_shift.get::<unsafe fn(*mut Assembler, u8), _>(assm.cast::<Assembler>())(
        emit_shift.adjust(assm.cast::<Assembler>()).raw(),
        rt::same_bytes(dst),
    );
    // Restore rcx if needed.
    if use_scratch {
        assm.movq::<Register, Register>(RCX, SCRATCH_REGISTER);
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i32_shl(&self, dst: Register, src: Register, amount: Register) {
        emit_shift_operation::<{ ValueKind::I32 as u8 }>(
            self.p(),
            dst,
            src,
            amount,
            rt::MemberFn::new(Assembler::shll_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i32_shli(&self, dst: Register, src: Register, amount: i32) {
        if dst.ne(src.base) {
            self.movl::<Register, Register>(dst, src);
        }
        self.shll_register(dst, Immediate::new(amount & 31));
    }

    #[inline]
    pub unsafe fn emit_i32_sar(&self, dst: Register, src: Register, amount: Register) {
        emit_shift_operation::<{ ValueKind::I32 as u8 }>(
            self.p(),
            dst,
            src,
            amount,
            rt::MemberFn::new(Assembler::sarl_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i32_sari(&self, dst: Register, src: Register, amount: i32) {
        if dst.ne(src.base) {
            self.movl::<Register, Register>(dst, src);
        }
        self.sarl_register(dst, Immediate::new(amount & 31));
    }

    #[inline]
    pub unsafe fn emit_i32_shr(&self, dst: Register, src: Register, amount: Register) {
        emit_shift_operation::<{ ValueKind::I32 as u8 }>(
            self.p(),
            dst,
            src,
            amount,
            rt::MemberFn::new(Assembler::shrl_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i32_shri(&self, dst: Register, src: Register, amount: i32) {
        if dst.ne(src.base) {
            self.movl::<Register, Register>(dst, src);
        }
        self.shrl_register(dst, Immediate::new(amount & 31));
    }

    /// i32 unops.
    #[inline]
    pub unsafe fn emit_i32_clz(&self, dst: Register, src: Register) {
        self.p().cast::<MacroAssembler>().lzcntl(dst, src);
    }

    #[inline]
    pub unsafe fn emit_i32_ctz(&self, dst: Register, src: Register) {
        self.p().cast::<MacroAssembler>().tzcntl(dst, src);
    }

    #[inline]
    pub unsafe fn emit_i32_popcnt(&self, dst: Register, src: Register) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::POPCNT) {
            return false;
        }
        self.popcntl(dst, src);
        true
    }

    /// i64 binops.
    /// Most variants taking an immediate as second input only need to support
    /// 32-bit immediates, because that't the only type of constant we track.
    /// Some (like addition) are also called in other situation where we can have
    /// bigger immediates. In that case we type the immediate as int64_t.
    #[inline]
    pub unsafe fn emit_i64_add(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        if lhs.gp().ne(dst.gp().base) {
            self.leaq(dst.gp(), {
                rt::local!(v = Operand::construct_with_index(lhs.gp(), rhs.gp(), ScaleFactor::Times1, 0));
                *v
            });
        } else {
            self.addq::<Register, Register>(dst.gp(), rhs.gp());
        }
    }

    #[inline]
    pub unsafe fn emit_i64_addi(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: isize) {
        if !is_int32(imm) {
            self.p().cast::<MacroAssembler>().move_(SCRATCH_REGISTER, imm);
            if lhs.gp().eq(dst.gp().base) {
                self.addq::<Register, Register>(dst.gp(), SCRATCH_REGISTER);
            } else {
                self.leaq(dst.gp(), {
                    rt::local!(v = Operand::construct_with_index(lhs.gp(), SCRATCH_REGISTER, ScaleFactor::Times1, 0));
                    *v
                });
            }
        } else if lhs.gp().eq(dst.gp().base) {
            self.addq::<Register, Immediate>(dst.gp(), Immediate::new(imm as i32));
        } else {
            self.leaq(dst.gp(), {
                rt::local!(v = Operand::construct(lhs.gp(), imm as i32));
                *v
            });
        }
    }
}

pub unsafe fn emit_i64_mul_wide_imulq(assm: Ptr<LiftoffAssembler>) {
    // DCHECK(!assm->cache_state()->frozen);
    let lrax = LiftoffRegister::new(RAX);
    let lrdx = LiftoffRegister::new(RDX);
    // For simplicity, force the input into rdx (the explicit input to the
    // multiply). We have to free up rdx anyway because the machine instruction
    // will overwrite it.
    assm.pop_to_fixed_register(lrdx);
    assm.pop_to_fixed_register(lrax);
    // pop_to_fixed_register can return without spilling the register.
    assm.spill_registers(RAX, RDX);
    // lhs = rax is implicit. Result is in [rdx:rax].
    assm.imulq_register(RDX);
    assm.push_register(ValueKind::I64, lrax);
    assm.push_register(ValueKind::I64, lrdx);
}

pub unsafe fn emit_i64_mul_wide_mulq(assm: Ptr<LiftoffAssembler>) {
    // DCHECK(!assm->cache_state()->frozen);
    let lrax = LiftoffRegister::new(RAX);
    let lrdx = LiftoffRegister::new(RDX);
    // For simplicity, force the input into rdx (the explicit input to the
    // multiply). We have to free up rdx anyway because the machine instruction
    // will overwrite it.
    assm.pop_to_fixed_register(lrdx);
    assm.pop_to_fixed_register(lrax);
    // pop_to_fixed_register can return without spilling the register.
    assm.spill_registers(RAX, RDX);
    // lhs = rax is implicit. Result is in [rdx:rax].
    assm.mulq(RDX);
    assm.push_register(ValueKind::I64, lrax);
    assm.push_register(ValueKind::I64, lrdx);
}

impl LiftoffAssembler {
    /// i64 wide ops
    #[inline]
    pub unsafe fn emit_i64_mul_wide_s(&self) { emit_i64_mul_wide_imulq(self.p()); }

    #[inline]
    pub unsafe fn emit_i64_mul_wide_u(&self) { emit_i64_mul_wide_mulq(self.p()); }

    #[inline]
    pub unsafe fn emit_i64_add128(
        &self,
        dst_low: Register,
        dst_high: Register,
        al: Register,
        ah: Register,
        bl: Register,
        bh: Register,
    ) {
        // DCHECK_NE(dst_low, ah);
        // DCHECK_NE(dst_low, bh);
        // DCHECK_NE(dst_low, dst_high);
        if dst_low.eq(al.base) {
            self.addq::<Register, Register>(dst_low, bl);
        } else {
            // DCHECK_NE(dst_low, bl);
            self.movq::<Register, Register>(dst_low, al);
            self.addq::<Register, Register>(dst_low, bl);
        }
        if dst_high.eq(ah.base) {
            self.adcq_register(dst_high, bh);
        } else {
            // DCHECK_NE(dst_high, bh);
            self.movq::<Register, Register>(dst_high, ah);
            self.adcq_register(dst_high, bh);
        }
    }

    #[inline]
    pub unsafe fn emit_i64_sub128(
        &self,
        dst_low: Register,
        dst_high: Register,
        al: Register,
        ah: Register,
        bl: Register,
        bh: Register,
    ) {
        // DCHECK_NE(dst_low, ah);
        // DCHECK_NE(dst_low, bh);
        // DCHECK_NE(dst_low, dst_high);
        if dst_low.eq(al.base) {
            self.subq_ps::<Register, Register>(dst_low, bl);
        } else {
            // DCHECK_NE(dst_low, bl);
            self.movq::<Register, Register>(dst_low, al);
            self.subq_ps::<Register, Register>(dst_low, bl);
        }
        if dst_high.eq(ah.base) {
            self.sbbq_register(dst_high, bh);
        } else {
            // DCHECK_NE(dst_high, bh);
            self.movq::<Register, Register>(dst_high, ah);
            self.sbbq_register(dst_high, bh);
        }
    }

    #[inline]
    pub unsafe fn emit_i64_sub(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        if lhs.gp().eq(rhs.gp().base) {
            self.xorq_register::<Register>(dst.gp(), dst.gp());
        } else if dst.gp().eq(rhs.gp().base) {
            self.negq(dst.gp());
            self.addq::<Register, Register>(dst.gp(), lhs.gp());
        } else {
            if dst.gp().ne(lhs.gp().base) {
                self.movq::<Register, Register>(dst.gp(), lhs.gp());
            }
            self.subq_ps::<Register, Register>(dst.gp(), rhs.gp());
        }
    }

    #[inline]
    pub unsafe fn emit_i64_mul(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_commutative_bin_op_imulq(self.p(), dst.gp(), lhs.gp(), rhs.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_muli(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: i32) {
        if is_power_of_two_i32(imm) {
            self.emit_i64_shli(dst, lhs, which_power_of_two_i32(imm));
        } else {
            self.imulq_register_with_2_ps_register(dst.gp(), lhs.gp(), Immediate::new(imm));
        }
    }

    #[inline]
    pub unsafe fn emit_i64_divs(
        &self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
        trap_div_by_zero: Ptr<Label>,
        trap_div_unrepresentable: Ptr<Label>,
    ) -> bool {
        emit_int_div_or_rem_isize::<{ DivOrRem::Div as u8 }, 0>(
            self.p(),
            dst.gp(),
            lhs.gp(),
            rhs.gp(),
            trap_div_by_zero,
            trap_div_unrepresentable,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_i64_divu(
        &self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
        trap_div_by_zero: Ptr<Label>,
    ) -> bool {
        emit_int_div_or_rem_usize::<0>(self.p(), dst.gp(), lhs.gp(), rhs.gp(), trap_div_by_zero, Ptr::null());
        true
    }

    #[inline]
    pub unsafe fn emit_i64_rems(
        &self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
        trap_div_by_zero: Ptr<Label>,
    ) -> bool {
        emit_int_div_or_rem_isize::<{ DivOrRem::Rem as u8 }, 2>(
            self.p(),
            dst.gp(),
            lhs.gp(),
            rhs.gp(),
            trap_div_by_zero,
            Ptr::null(),
        );
        true
    }

    #[inline]
    pub unsafe fn emit_i64_remu(
        &self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
        trap_div_by_zero: Ptr<Label>,
    ) -> bool {
        emit_int_div_or_rem_usize::<2>(self.p(), dst.gp(), lhs.gp(), rhs.gp(), trap_div_by_zero, Ptr::null());
        true
    }

    #[inline]
    pub unsafe fn emit_i64_and(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_commutative_bin_op_andq(self.p(), dst.gp(), lhs.gp(), rhs.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_andi(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: i32) {
        emit_commutative_bin_op_imm_andq(self.p(), dst.gp(), lhs.gp(), imm);
    }

    #[inline]
    pub unsafe fn emit_i64_or(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_commutative_bin_op_orq(self.p(), dst.gp(), lhs.gp(), rhs.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_ori(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: i32) {
        emit_commutative_bin_op_imm_orq(self.p(), dst.gp(), lhs.gp(), imm);
    }

    #[inline]
    pub unsafe fn emit_i64_xor(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_commutative_bin_op_xorq(self.p(), dst.gp(), lhs.gp(), rhs.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_xori(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: i32) {
        emit_commutative_bin_op_imm_xorq(self.p(), dst.gp(), lhs.gp(), imm);
    }

    #[inline]
    pub unsafe fn emit_i64_shl(&self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        emit_shift_operation::<{ ValueKind::I64 as u8 }>(
            self.p(),
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::shlq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_shli(&self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if dst.gp().ne(src.gp().base) {
            self.movq::<Register, Register>(dst.gp(), src.gp());
        }
        self.shlq_register(dst.gp(), Immediate::new(amount & 63));
    }

    #[inline]
    pub unsafe fn emit_i64_rol(&self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        emit_shift_operation::<{ ValueKind::I64 as u8 }>(
            self.p(),
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::rolq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_roli(&self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if dst.gp().ne(src.gp().base) {
            self.movq::<Register, Register>(dst.gp(), src.gp());
        }
        self.rolq_register(dst.gp(), Immediate::new(amount & 63));
    }

    #[inline]
    pub unsafe fn emit_i64_ror(&self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        emit_shift_operation::<{ ValueKind::I64 as u8 }>(
            self.p(),
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::rorq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_rori(&self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if dst.gp().ne(src.gp().base) {
            self.movq::<Register, Register>(dst.gp(), src.gp());
        }
        self.rorq_register(dst.gp(), Immediate::new(amount & 63));
    }

    #[inline]
    pub unsafe fn emit_i64_sar(&self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        emit_shift_operation::<{ ValueKind::I64 as u8 }>(
            self.p(),
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::sarq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_sari(&self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if dst.gp().ne(src.gp().base) {
            self.movq::<Register, Register>(dst.gp(), src.gp());
        }
        self.sarq_register(dst.gp(), Immediate::new(amount & 63));
    }

    #[inline]
    pub unsafe fn emit_i64_shr(&self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        emit_shift_operation::<{ ValueKind::I64 as u8 }>(
            self.p(),
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::shrq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_shri(&self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if !dst.eq(src) {
            self.movq::<Register, Register>(dst.gp(), src.gp());
        }
        self.shrq_register(dst.gp(), Immediate::new(amount & 63));
    }

    /// i64 unops.
    #[inline]
    pub unsafe fn emit_i64_clz(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<MacroAssembler>().lzcntq(dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_ctz(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<MacroAssembler>().tzcntq(dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_popcnt(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::POPCNT) {
            return false;
        }
        self.popcntq(dst.gp(), src.gp());
        true
    }

    /// Warning: may clobber {dst} on some architectures!
    #[inline]
    pub unsafe fn increment_smi(&self, dst: LiftoffRegister, offset: i32) {
        self.p().cast::<MacroAssembler>().smi_add_constant(
            {
                rt::local!(v = Operand::construct(dst.gp(), offset));
                *v
            },
            Smi::from_int(1),
        );
    }

    #[inline]
    pub unsafe fn decrement_max_steps(
        &self,
        max_steps_ptr: Ptr<i32>,
        mut steps: VariantRegister,
        trap_label: Ptr<Label>,
        pinned: LiftoffRegList,
    ) {
        let addr = SCRATCH_REGISTER;
        self.movq::<Register, Immediate64>(addr, Immediate64::new(max_steps_ptr.raw() as usize as isize));
        let steps_const = get_if_mut_2::<i32, i32, pair<Register, ValueKind>, _, _, _>(steps.p());
        if !steps_const.is_null() {
            self.subl::<Operand, Immediate>(
                {
                    rt::local!(v = Operand::construct(addr, 0));
                    *v
                },
                Immediate::new(*steps_const),
            );
            self.j(Condition::Negative, trap_label, LabelDistance::Far);
            return;
        }
        let pair { first: reg, second: kind } = *get_mut_i32_2(steps.p());
        let max_steps = SCRATCH_REGISTER2;
        let scratch = pinned.set_liftoff_register(self.get_unused_register_reg_class(RegClass::GpReg, pinned)).gp();
        // Decrement the counter. If it underflows, clamp to -1 to prevent
        // wraparound into positive range. {sbbq} sets {scratch} to -1 if there was
        // a borrow (CF=1), and 0 otherwise. {orq}/{orl} then sets {max_steps} to -1
        // if there was a borrow.
        if matches!(kind, ValueKind::I64) {
            self.movsxlq_operand(max_steps, {
                rt::local!(v = Operand::construct(addr, 0));
                *v
            });
            self.subq_ps::<Register, Register>(max_steps, reg);
            self.sbbq_register(scratch, scratch);
            self.orq_register::<Register>(max_steps, scratch);
        } else {
            self.movl::<Register, Operand>(max_steps, {
                rt::local!(v = Operand::construct(addr, 0));
                *v
            });
            self.subl::<Register, Register>(max_steps, reg);
            self.sbbl(scratch, scratch);
            self.orl_register::<Register>(max_steps, scratch);
        }
        self.movl::<Operand, Register>(
            {
                rt::local!(v = Operand::construct(addr, 0));
                *v
            },
            max_steps,
        );
        // Now trap if the (possibly capped) result is negative.
        self.j(Condition::Negative, trap_label, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn emit_u32_to_uintptr(&self, dst: Register, src: Register) {
        if dst.ne(src.base) {
            self.movl::<Register, Register>(dst, src);
        }
    }

    /// For security hardening: unconditionally clear {dst}'s high word.
    #[inline]
    pub unsafe fn clear_i32_upper_half(&self, dst: Register) { self.movl::<Register, Register>(dst, dst); }

    /// f32 binops.
    #[inline]
    pub unsafe fn emit_f32_add(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vaddss(dst, lhs, rhs);
        } else if dst.eq(rhs.base) {
            self.addss(dst, lhs);
        } else {
            if dst.ne(lhs.base) {
                self.movss(dst, lhs);
            }
            self.addss(dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f32_sub(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vsubss(dst, lhs, rhs);
        } else if dst.eq(rhs.base) {
            self.movss(SCRATCH_DOUBLE_REG, rhs);
            self.movss(dst, lhs);
            self.subss(dst, SCRATCH_DOUBLE_REG);
        } else {
            if dst.ne(lhs.base) {
                self.movss(dst, lhs);
            }
            self.subss(dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f32_mul(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmulss(dst, lhs, rhs);
        } else if dst.eq(rhs.base) {
            self.mulss(dst, lhs);
        } else {
            if dst.ne(lhs.base) {
                self.movss(dst, lhs);
            }
            self.mulss(dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f32_div(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vdivss(dst, lhs, rhs);
        } else if dst.eq(rhs.base) {
            self.movss(SCRATCH_DOUBLE_REG, rhs);
            self.movss(dst, lhs);
            self.divss(dst, SCRATCH_DOUBLE_REG);
        } else {
            if dst.ne(lhs.base) {
                self.movss(dst, lhs);
            }
            self.divss(dst, rhs);
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MinOrMax {
    Min,
    Max,
}

#[inline]
pub unsafe fn emit_float_min_or_max<type_: Copy>(
    assm: Ptr<LiftoffAssembler>,
    dst: XMMRegister,
    mut lhs: XMMRegister,
    mut rhs: XMMRegister,
    min_or_max: MinOrMax,
) {
    let mut is_nan = Label::new();
    let mut lhs_below_rhs = Label::new();
    let mut lhs_above_rhs = Label::new();
    let mut done = Label::new();
    // Check the easy cases first: nan (e.g. unordered), smaller and greater.
    // NaN has to be checked first, because PF=1 implies CF=1.
    if size_of::<type_>() == 4 {
        assm.cast::<SharedMacroAssemblerBase>().ucomiss(lhs, rhs);
    } else {
        assm.cast::<SharedMacroAssemblerBase>().ucomisd(lhs, rhs);
    }
    assm.j(Condition::ParityEven, is_nan.p(), LabelDistance::Near); // PF=1
    assm.j(Condition::Below, lhs_below_rhs.p(), LabelDistance::Near); // CF=1
    assm.j(Condition::Above, lhs_above_rhs.p(), LabelDistance::Near); // CF=0 && ZF=0
    // If we get here, then either
    // a) {lhs == rhs},
    // b) {lhs == -0.0} and {rhs == 0.0}, or
    // c) {lhs == 0.0} and {rhs == -0.0}.
    // For a), it does not matter whether we return {lhs} or {rhs}. Check the sign
    // bit of {rhs} to differentiate b) and c).
    if size_of::<type_>() == 4 {
        assm.cast::<SharedMacroAssemblerBase>().movmskps(SCRATCH_REGISTER, rhs);
    } else {
        assm.cast::<SharedMacroAssemblerBase>().movmskpd(SCRATCH_REGISTER, rhs);
    }
    assm.testl::<Register, Immediate>(SCRATCH_REGISTER, Immediate::new(1));
    assm.j(Condition::ZERO, lhs_below_rhs.p(), LabelDistance::Near);
    assm.jmp(lhs_above_rhs.p(), LabelDistance::Near);
    assm.bind(is_nan.p());
    // Create a NaN output.
    if size_of::<type_>() == 4 {
        assm.cast::<SharedMacroAssemblerBase>().xorps(dst, dst);
    } else {
        assm.cast::<SharedMacroAssemblerBase>().xorpd(dst, dst);
    }
    if size_of::<type_>() == 4 {
        assm.cast::<SharedMacroAssemblerBase>().divss(dst, dst);
    } else {
        assm.cast::<SharedMacroAssemblerBase>().divsd(dst, dst);
    }
    assm.jmp(done.p(), LabelDistance::Near);
    assm.bind(lhs_below_rhs.p());
    let lhs_below_rhs_src = *if matches!(min_or_max, MinOrMax::Min) { lhs.p() } else { rhs.p() };
    if dst.ne(lhs_below_rhs_src.base) {
        if size_of::<type_>() == 4 {
            assm.cast::<SharedMacroAssemblerBase>().movss_xmm_register(dst, lhs_below_rhs_src);
        } else {
            assm.cast::<SharedMacroAssemblerBase>().movsd_xmm_register(dst, lhs_below_rhs_src);
        }
    }
    assm.jmp(done.p(), LabelDistance::Near);
    assm.bind(lhs_above_rhs.p());
    let lhs_above_rhs_src = *if matches!(min_or_max, MinOrMax::Min) { rhs.p() } else { lhs.p() };
    if dst.ne(lhs_above_rhs_src.base) {
        if size_of::<type_>() == 4 {
            assm.cast::<SharedMacroAssemblerBase>().movss_xmm_register(dst, lhs_above_rhs_src);
        } else {
            assm.cast::<SharedMacroAssemblerBase>().movsd_xmm_register(dst, lhs_above_rhs_src);
        }
    }
    assm.bind(done.p());
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f32_min(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        emit_float_min_or_max::<f32>(self.p(), dst, lhs, rhs, MinOrMax::Min);
    }

    #[inline]
    pub unsafe fn emit_f32_max(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        emit_float_min_or_max::<f32>(self.p(), dst, lhs, rhs, MinOrMax::Max);
    }

    #[inline]
    pub unsafe fn emit_f32_copysign(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().movd(SCRATCH_REGISTER, lhs);
        self.andl_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(!F32_SIGN_BIT));
        self.p().cast::<SharedMacroAssemblerBase>().movd(SCRATCH_REGISTER2, rhs);
        self.andl_register::<Immediate>(SCRATCH_REGISTER2, Immediate::new(F32_SIGN_BIT));
        self.orl_register::<Register>(SCRATCH_REGISTER, SCRATCH_REGISTER2);
        self.p().cast::<SharedMacroAssemblerBase>().movd(dst, SCRATCH_REGISTER);
    }
}

pub const F32_SIGN_BIT: i32 = 1 << 31;

impl LiftoffAssembler {
    /// f32 unops.
    #[inline]
    pub unsafe fn emit_f32_abs(&self, dst: XMMRegister, src: XMMRegister) {
        if dst.eq(src.base) {
            self.p().cast::<MacroAssembler>().move_xmm_register_u32(SCRATCH_DOUBLE_REG, (1 << 31) - 1);
            self.p().cast::<SharedMacroAssemblerBase>().andps(dst, SCRATCH_DOUBLE_REG);
        } else {
            self.p().cast::<MacroAssembler>().move_xmm_register_u32(dst, (1 << 31) - 1);
            self.p().cast::<SharedMacroAssemblerBase>().andps(dst, src);
        }
    }

    #[inline]
    pub unsafe fn emit_f32_neg(&self, dst: XMMRegister, src: XMMRegister) {
        if dst.eq(src.base) {
            self.p().cast::<MacroAssembler>().move_xmm_register_u32(SCRATCH_DOUBLE_REG, SIGN_BIT);
            self.p().cast::<SharedMacroAssemblerBase>().xorps(dst, SCRATCH_DOUBLE_REG);
        } else {
            self.p().cast::<MacroAssembler>().move_xmm_register_u32(dst, SIGN_BIT);
            self.p().cast::<SharedMacroAssemblerBase>().xorps(dst, src);
        }
    }
}

pub const SIGN_BIT: u32 = 1 << 31;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f32_ceil(&self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        self.p().cast::<SharedMacroAssemblerBase>().roundss(dst, src, RoundingMode::RoundUp);
        true
    }

    #[inline]
    pub unsafe fn emit_f32_floor(&self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        self.p().cast::<SharedMacroAssemblerBase>().roundss(dst, src, RoundingMode::RoundDown);
        true
    }

    #[inline]
    pub unsafe fn emit_f32_trunc(&self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        self.p().cast::<SharedMacroAssemblerBase>().roundss(dst, src, RoundingMode::RoundToZero);
        true
    }

    #[inline]
    pub unsafe fn emit_f32_nearest_int(&self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        self.p().cast::<SharedMacroAssemblerBase>().roundss(dst, src, RoundingMode::RoundToNearest);
        true
    }

    #[inline]
    pub unsafe fn emit_f32_sqrt(&self, dst: XMMRegister, src: XMMRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().sqrtss(dst, src);
    }

    /// f64 binops.
    #[inline]
    pub unsafe fn emit_f64_add(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vaddsd(dst, lhs, rhs);
        } else if dst.eq(rhs.base) {
            self.addsd(dst, lhs);
        } else {
            if dst.ne(lhs.base) {
                self.movsd_xmm_register(dst, lhs);
            }
            self.addsd(dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_sub(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vsubsd(dst, lhs, rhs);
        } else if dst.eq(rhs.base) {
            self.movsd_xmm_register(SCRATCH_DOUBLE_REG, rhs);
            self.movsd_xmm_register(dst, lhs);
            self.subsd(dst, SCRATCH_DOUBLE_REG);
        } else {
            if dst.ne(lhs.base) {
                self.movsd_xmm_register(dst, lhs);
            }
            self.subsd(dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_mul(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vmulsd(dst, lhs, rhs);
        } else if dst.eq(rhs.base) {
            self.mulsd(dst, lhs);
        } else {
            if dst.ne(lhs.base) {
                self.movsd_xmm_register(dst, lhs);
            }
            self.mulsd(dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_div(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vdivsd(dst, lhs, rhs);
        } else if dst.eq(rhs.base) {
            self.movsd_xmm_register(SCRATCH_DOUBLE_REG, rhs);
            self.movsd_xmm_register(dst, lhs);
            self.divsd(dst, SCRATCH_DOUBLE_REG);
        } else {
            if dst.ne(lhs.base) {
                self.movsd_xmm_register(dst, lhs);
            }
            self.divsd(dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_min(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        emit_float_min_or_max::<f64>(self.p(), dst, lhs, rhs, MinOrMax::Min);
    }

    #[inline]
    pub unsafe fn emit_f64_copysign(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        // Extract sign bit from {rhs} into {SCRATCH_REGISTER2}.
        self.p().cast::<MacroAssembler>().movq_register(SCRATCH_REGISTER2, rhs);
        self.shrq_register(SCRATCH_REGISTER2, Immediate::new(63));
        self.shlq_register(SCRATCH_REGISTER2, Immediate::new(63));
        // Reset sign bit of {lhs} (in {SCRATCH_REGISTER}).
        self.p().cast::<MacroAssembler>().movq_register(SCRATCH_REGISTER, lhs);
        self.btrq(SCRATCH_REGISTER, Immediate::new(63));
        // Combine both values into {SCRATCH_REGISTER} and move into {dst}.
        self.orq_register::<Register>(SCRATCH_REGISTER, SCRATCH_REGISTER2);
        self.p().cast::<MacroAssembler>().movq(dst, SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_f64_max(&self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        emit_float_min_or_max::<f64>(self.p(), dst, lhs, rhs, MinOrMax::Max);
    }

    /// f64 unops.
    #[inline]
    pub unsafe fn emit_f64_abs(&self, dst: XMMRegister, src: XMMRegister) {
        if dst.eq(src.base) {
            self.p().cast::<MacroAssembler>().move_xmm_register_usize(SCRATCH_DOUBLE_REG, (1 << 63) - 1);
            self.p().cast::<SharedMacroAssemblerBase>().andpd(dst, SCRATCH_DOUBLE_REG);
        } else {
            self.p().cast::<MacroAssembler>().move_xmm_register_usize(dst, (1 << 63) - 1);
            self.p().cast::<SharedMacroAssemblerBase>().andpd(dst, src);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_neg(&self, dst: XMMRegister, src: XMMRegister) {
        if dst.eq(src.base) {
            self.p().cast::<MacroAssembler>().move_xmm_register_usize(SCRATCH_DOUBLE_REG, EMIT_F64_NEG_SIGN_BIT);
            self.p().cast::<SharedMacroAssemblerBase>().xorpd(dst, SCRATCH_DOUBLE_REG);
        } else {
            self.p().cast::<MacroAssembler>().move_xmm_register_usize(dst, EMIT_F64_NEG_SIGN_BIT);
            self.p().cast::<SharedMacroAssemblerBase>().xorpd(dst, src);
        }
    }
}

pub const EMIT_F64_NEG_SIGN_BIT: usize = 1 << 63;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f64_ceil(&self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        self.p().cast::<SharedMacroAssemblerBase>().roundsd(dst, src, RoundingMode::RoundUp);
        true
    }

    #[inline]
    pub unsafe fn emit_f64_floor(&self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        self.p().cast::<SharedMacroAssemblerBase>().roundsd(dst, src, RoundingMode::RoundDown);
        true
    }

    #[inline]
    pub unsafe fn emit_f64_trunc(&self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        self.p().cast::<SharedMacroAssemblerBase>().roundsd(dst, src, RoundingMode::RoundToZero);
        true
    }

    #[inline]
    pub unsafe fn emit_f64_nearest_int(&self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        self.p().cast::<SharedMacroAssemblerBase>().roundsd(dst, src, RoundingMode::RoundToNearest);
        true
    }

    #[inline]
    pub unsafe fn emit_f64_sqrt(&self, dst: XMMRegister, src: XMMRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().sqrtsd(dst, src);
    }
}

/// Used for float to int conversions. If the value in {converted_back} equals
/// {src} afterwards, the conversion succeeded.
#[inline]
pub unsafe fn convert_float_to_int_and_back_i32_f64(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f64
    // f64 -> i32
    assm.cast::<MacroAssembler>().cvttsd2si(dst, src);
    assm.cast::<MacroAssembler>().cvtlsi2sd(converted_back, dst);
}

#[inline]
pub unsafe fn convert_float_to_int_and_back_i32_f32(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f32
    // f32 -> i32
    assm.cast::<MacroAssembler>().cvttss2si(dst, src);
    assm.cast::<MacroAssembler>().cvtlsi2ss(converted_back, dst);
}

#[inline]
pub unsafe fn convert_float_to_int_and_back_isize_f64(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f64
    // f64 -> i64
    assm.cast::<MacroAssembler>().cvttsd2siq(dst, src);
    assm.cast::<MacroAssembler>().cvtqsi2sd(converted_back, dst);
}

#[inline]
pub unsafe fn convert_float_to_int_and_back_isize_f32(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f32
    // f32 -> i64
    assm.cast::<MacroAssembler>().cvttss2siq(dst, src);
    assm.cast::<MacroAssembler>().cvtqsi2ss(converted_back, dst);
}

#[inline]
pub unsafe fn convert_float_to_int_and_back_u32_f64(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f64
    // f64 -> u32
    assm.cast::<MacroAssembler>().cvttsd2siq(dst, src);
    assm.movl::<Register, Register>(dst, dst);
    assm.cast::<MacroAssembler>().cvtqsi2sd(converted_back, dst);
}

#[inline]
pub unsafe fn convert_float_to_int_and_back_u32_f32(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f32
    // f32 -> u32
    assm.cast::<MacroAssembler>().cvttss2siq(dst, src);
    assm.movl::<Register, Register>(dst, dst);
    assm.cast::<MacroAssembler>().cvtqsi2ss(converted_back, dst);
}

rt::forward!(Ptr<LiftoffAssembler> as ConvertFloatToIntAndBack<i32>: convert_float_to_int_and_back(assm: Self, dst: Register, src: XMMRegister, converted_back: XMMRegister) = convert_float_to_int_and_back_i32_f64);
rt::forward!(Ptr<LiftoffAssembler> as ConvertFloatToIntAndBack_2<i32>: convert_float_to_int_and_back(assm: Self, dst: Register, src: XMMRegister, converted_back: XMMRegister) = convert_float_to_int_and_back_i32_f32);
rt::forward!(Ptr<LiftoffAssembler> as ConvertFloatToIntAndBack<isize>: convert_float_to_int_and_back(assm: Self, dst: Register, src: XMMRegister, converted_back: XMMRegister) = convert_float_to_int_and_back_isize_f64);
rt::forward!(Ptr<LiftoffAssembler> as ConvertFloatToIntAndBack_2<isize>: convert_float_to_int_and_back(assm: Self, dst: Register, src: XMMRegister, converted_back: XMMRegister) = convert_float_to_int_and_back_isize_f32);
rt::forward!(Ptr<LiftoffAssembler> as ConvertFloatToIntAndBack<u32>: convert_float_to_int_and_back(assm: Self, dst: Register, src: XMMRegister, converted_back: XMMRegister) = convert_float_to_int_and_back_u32_f64);
rt::forward!(Ptr<LiftoffAssembler> as ConvertFloatToIntAndBack_2<u32>: convert_float_to_int_and_back(assm: Self, dst: Register, src: XMMRegister, converted_back: XMMRegister) = convert_float_to_int_and_back_u32_f32);

pub trait ConvertFloatToIntAndBack<dst_type>: Sized {
    unsafe fn convert_float_to_int_and_back(
        assm: Ptr<LiftoffAssembler>,
        dst: Register,
        src: XMMRegister,
        converted_back: XMMRegister,
    );
}

pub trait ConvertFloatToIntAndBack_2<dst_type>: Sized {
    unsafe fn convert_float_to_int_and_back(
        assm: Ptr<LiftoffAssembler>,
        dst: Register,
        src: XMMRegister,
        converted_back: XMMRegister,
    );
}

#[inline]
pub unsafe fn emit_truncate_float_to_int<dst_type: Copy>(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    src: XMMRegister,
    trap: Ptr<Label>,
) where
    Ptr<LiftoffAssembler>: ConvertFloatToIntAndBack<dst_type>,
{
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        assm.bailout(LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".p());
        return;
    }
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    // f64
    assm.cast::<SharedMacroAssemblerBase>().roundsd(rounded, src, RoundingMode::RoundToZero);
    <Ptr<LiftoffAssembler> as ConvertFloatToIntAndBack<dst_type>>::convert_float_to_int_and_back(
        assm,
        dst,
        rounded,
        converted_back,
    );
    // f64
    assm.cast::<SharedMacroAssemblerBase>().ucomisd(converted_back, rounded);
    // Jump to trap if PF is 0 (one of the operands was NaN) or they are not
    // equal.
    assm.j(Condition::ParityEven, trap, LabelDistance::Far);
    assm.j(Condition::NotEqual, trap, LabelDistance::Far);
}

#[inline]
pub unsafe fn emit_truncate_float_to_int_f32<dst_type: Copy>(
    assm: Ptr<LiftoffAssembler>,
    dst: Register,
    src: XMMRegister,
    trap: Ptr<Label>,
) where
    Ptr<LiftoffAssembler>: ConvertFloatToIntAndBack_2<dst_type>,
{
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        assm.bailout(LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".p());
        return;
    }
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    // f32
    assm.cast::<SharedMacroAssemblerBase>().roundss(rounded, src, RoundingMode::RoundToZero);
    <Ptr<LiftoffAssembler> as ConvertFloatToIntAndBack_2<dst_type>>::convert_float_to_int_and_back(
        assm,
        dst,
        rounded,
        converted_back,
    );
    // f32
    assm.cast::<SharedMacroAssemblerBase>().ucomiss(converted_back, rounded);
    // Jump to trap if PF is 0 (one of the operands was NaN) or they are not
    // equal.
    assm.j(Condition::ParityEven, trap, LabelDistance::Far);
    assm.j(Condition::NotEqual, trap, LabelDistance::Far);
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_int_i32_f64(assm: Ptr<LiftoffAssembler>, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        assm.bailout(LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".p());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    let zero_reg = SCRATCH_DOUBLE_REG;
    // f64
    assm.cast::<SharedMacroAssemblerBase>().roundsd(rounded, src, RoundingMode::RoundToZero);
    convert_float_to_int_and_back_i32_f64(assm, dst, rounded, converted_back);
    // f64
    assm.cast::<SharedMacroAssemblerBase>().ucomisd(converted_back, rounded);
    // Return 0 if PF is 0 (one of the operands was NaN)
    assm.j(Condition::ParityOdd, not_nan.p(), LabelDistance::Far);
    assm.xorl_register::<Register>(dst, dst);
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(not_nan.p());
    // If rounding is as expected, return result
    assm.j(Condition::Equal, done.p(), LabelDistance::Far);
    assm.xorpd(zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f64
    assm.cast::<SharedMacroAssemblerBase>().ucomisd(src, zero_reg);
    assm.j(Condition::Above, src_positive.p(), LabelDistance::Far);
    // i32
    assm.movl::<Register, Immediate>(dst, Immediate::new(i32::MIN));
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(src_positive.p());
    // i32
    assm.movl::<Register, Immediate>(dst, Immediate::new(i32::MAX));
    assm.bind(done.p());
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_int_i32_f32(assm: Ptr<LiftoffAssembler>, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        assm.bailout(LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".p());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    let zero_reg = SCRATCH_DOUBLE_REG;
    // f32
    assm.cast::<SharedMacroAssemblerBase>().roundss(rounded, src, RoundingMode::RoundToZero);
    convert_float_to_int_and_back_i32_f32(assm, dst, rounded, converted_back);
    // f32
    assm.cast::<SharedMacroAssemblerBase>().ucomiss(converted_back, rounded);
    // Return 0 if PF is 0 (one of the operands was NaN)
    assm.j(Condition::ParityOdd, not_nan.p(), LabelDistance::Far);
    assm.xorl_register::<Register>(dst, dst);
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(not_nan.p());
    // If rounding is as expected, return result
    assm.j(Condition::Equal, done.p(), LabelDistance::Far);
    assm.xorpd(zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f32
    assm.cast::<SharedMacroAssemblerBase>().ucomiss(src, zero_reg);
    assm.j(Condition::Above, src_positive.p(), LabelDistance::Far);
    // i32
    assm.movl::<Register, Immediate>(dst, Immediate::new(i32::MIN));
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(src_positive.p());
    // i32
    assm.movl::<Register, Immediate>(dst, Immediate::new(i32::MAX));
    assm.bind(done.p());
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_int_isize_f64(assm: Ptr<LiftoffAssembler>, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        assm.bailout(LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".p());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    let zero_reg = SCRATCH_DOUBLE_REG;
    // f64
    assm.cast::<SharedMacroAssemblerBase>().roundsd(rounded, src, RoundingMode::RoundToZero);
    convert_float_to_int_and_back_isize_f64(assm, dst, rounded, converted_back);
    // f64
    assm.cast::<SharedMacroAssemblerBase>().ucomisd(converted_back, rounded);
    // Return 0 if PF is 0 (one of the operands was NaN)
    assm.j(Condition::ParityOdd, not_nan.p(), LabelDistance::Far);
    assm.xorl_register::<Register>(dst, dst);
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(not_nan.p());
    // If rounding is as expected, return result
    assm.j(Condition::Equal, done.p(), LabelDistance::Far);
    assm.xorpd(zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f64
    assm.cast::<SharedMacroAssemblerBase>().ucomisd(src, zero_reg);
    assm.j(Condition::Above, src_positive.p(), LabelDistance::Far);
    // i64s
    assm.movq::<Register, Immediate64>(dst, Immediate64::new(isize::MIN));
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(src_positive.p());
    // i64s
    assm.movq::<Register, Immediate64>(dst, Immediate64::new(isize::MAX));
    assm.bind(done.p());
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_int_isize_f32(assm: Ptr<LiftoffAssembler>, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        assm.bailout(LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".p());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    let zero_reg = SCRATCH_DOUBLE_REG;
    // f32
    assm.cast::<SharedMacroAssemblerBase>().roundss(rounded, src, RoundingMode::RoundToZero);
    convert_float_to_int_and_back_isize_f32(assm, dst, rounded, converted_back);
    // f32
    assm.cast::<SharedMacroAssemblerBase>().ucomiss(converted_back, rounded);
    // Return 0 if PF is 0 (one of the operands was NaN)
    assm.j(Condition::ParityOdd, not_nan.p(), LabelDistance::Far);
    assm.xorl_register::<Register>(dst, dst);
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(not_nan.p());
    // If rounding is as expected, return result
    assm.j(Condition::Equal, done.p(), LabelDistance::Far);
    assm.xorpd(zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f32
    assm.cast::<SharedMacroAssemblerBase>().ucomiss(src, zero_reg);
    assm.j(Condition::Above, src_positive.p(), LabelDistance::Far);
    // i64s
    assm.movq::<Register, Immediate64>(dst, Immediate64::new(isize::MIN));
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(src_positive.p());
    // i64s
    assm.movq::<Register, Immediate64>(dst, Immediate64::new(isize::MAX));
    assm.bind(done.p());
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_int_u32_f64(assm: Ptr<LiftoffAssembler>, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        assm.bailout(LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".p());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    let zero_reg = SCRATCH_DOUBLE_REG;
    // f64
    assm.cast::<SharedMacroAssemblerBase>().roundsd(rounded, src, RoundingMode::RoundToZero);
    convert_float_to_int_and_back_u32_f64(assm, dst, rounded, converted_back);
    // f64
    assm.cast::<SharedMacroAssemblerBase>().ucomisd(converted_back, rounded);
    // Return 0 if PF is 0 (one of the operands was NaN)
    assm.j(Condition::ParityOdd, not_nan.p(), LabelDistance::Far);
    assm.xorl_register::<Register>(dst, dst);
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(not_nan.p());
    // If rounding is as expected, return result
    assm.j(Condition::Equal, done.p(), LabelDistance::Far);
    assm.xorpd(zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f64
    assm.cast::<SharedMacroAssemblerBase>().ucomisd(src, zero_reg);
    assm.j(Condition::Above, src_positive.p(), LabelDistance::Far);
    // i32
    assm.movl::<Register, Immediate>(dst, Immediate::new(u32::MIN as i32));
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(src_positive.p());
    // i32
    assm.movl::<Register, Immediate>(dst, Immediate::new(u32::MAX as i32));
    assm.bind(done.p());
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_int_u32_f32(assm: Ptr<LiftoffAssembler>, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        assm.bailout(LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".p());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    let zero_reg = SCRATCH_DOUBLE_REG;
    // f32
    assm.cast::<SharedMacroAssemblerBase>().roundss(rounded, src, RoundingMode::RoundToZero);
    convert_float_to_int_and_back_u32_f32(assm, dst, rounded, converted_back);
    // f32
    assm.cast::<SharedMacroAssemblerBase>().ucomiss(converted_back, rounded);
    // Return 0 if PF is 0 (one of the operands was NaN)
    assm.j(Condition::ParityOdd, not_nan.p(), LabelDistance::Far);
    assm.xorl_register::<Register>(dst, dst);
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(not_nan.p());
    // If rounding is as expected, return result
    assm.j(Condition::Equal, done.p(), LabelDistance::Far);
    assm.xorpd(zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f32
    assm.cast::<SharedMacroAssemblerBase>().ucomiss(src, zero_reg);
    assm.j(Condition::Above, src_positive.p(), LabelDistance::Far);
    // i32
    assm.movl::<Register, Immediate>(dst, Immediate::new(u32::MIN as i32));
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(src_positive.p());
    // i32
    assm.movl::<Register, Immediate>(dst, Immediate::new(u32::MAX as i32));
    assm.bind(done.p());
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_uint64_f64(assm: Ptr<LiftoffAssembler>, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        assm.bailout(LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".p());
        return;
    }
    let mut done = Label::new();
    let mut neg_or_nan = Label::new();
    let mut overflow = Label::new();
    let zero_reg = SCRATCH_DOUBLE_REG;
    assm.xorpd(zero_reg, zero_reg);
    // f64
    assm.cast::<SharedMacroAssemblerBase>().ucomisd(src, zero_reg);
    // Check if NaN
    assm.j(Condition::ParityEven, neg_or_nan.p(), LabelDistance::Far);
    assm.j(Condition::Below, neg_or_nan.p(), LabelDistance::Far);
    // f64
    assm.cast::<MacroAssembler>().cvttsd2uiq_xmm_register(dst, src, overflow.p());
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(neg_or_nan.p());
    assm.movq_register_xmm_register(dst, zero_reg);
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(overflow.p());
    assm.movq::<Register, Immediate64>(dst, Immediate64::new(usize::MAX as isize));
    assm.bind(done.p());
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_uint64_f32(assm: Ptr<LiftoffAssembler>, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        assm.bailout(LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".p());
        return;
    }
    let mut done = Label::new();
    let mut neg_or_nan = Label::new();
    let mut overflow = Label::new();
    let zero_reg = SCRATCH_DOUBLE_REG;
    assm.xorpd(zero_reg, zero_reg);
    // f32
    assm.cast::<SharedMacroAssemblerBase>().ucomiss(src, zero_reg);
    // Check if NaN
    assm.j(Condition::ParityEven, neg_or_nan.p(), LabelDistance::Far);
    assm.j(Condition::Below, neg_or_nan.p(), LabelDistance::Far);
    // f32
    assm.cast::<MacroAssembler>().cvttss2uiq_xmm_register(dst, src, overflow.p());
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(neg_or_nan.p());
    assm.movq_register_xmm_register(dst, zero_reg);
    assm.jmp(done.p(), LabelDistance::Far);
    assm.bind(overflow.p());
    assm.movq::<Register, Immediate64>(dst, Immediate64::new(usize::MAX as isize));
    assm.bind(done.p());
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_type_conversion(
        &self,
        opcode: WasmOpcode,
        dst: LiftoffRegister,
        src: LiftoffRegister,
        trap: Ptr<Label>,
    ) -> bool {
        match opcode {
            EXPR_I32_CONVERT_I64 => {
                self.movl::<Register, Register>(dst.gp(), src.gp());
            }
            EXPR_I32_S_CONVERT_F32 => {
                emit_truncate_float_to_int_f32::<i32>(self.p(), dst.gp(), src.fp(), trap);
            }
            EXPR_I32_U_CONVERT_F32 => {
                emit_truncate_float_to_int_f32::<u32>(self.p(), dst.gp(), src.fp(), trap);
            }
            EXPR_I32_S_CONVERT_F64 => {
                emit_truncate_float_to_int::<i32>(self.p(), dst.gp(), src.fp(), trap);
            }
            EXPR_I32_U_CONVERT_F64 => {
                emit_truncate_float_to_int::<u32>(self.p(), dst.gp(), src.fp(), trap);
            }
            EXPR_I32_S_CONVERT_SAT_F32 => {
                emit_sat_truncate_float_to_int_i32_f32(self.p(), dst.gp(), src.fp());
            }
            EXPR_I32_U_CONVERT_SAT_F32 => {
                emit_sat_truncate_float_to_int_u32_f32(self.p(), dst.gp(), src.fp());
            }
            EXPR_I32_S_CONVERT_SAT_F64 => {
                emit_sat_truncate_float_to_int_i32_f64(self.p(), dst.gp(), src.fp());
            }
            EXPR_I32_U_CONVERT_SAT_F64 => {
                emit_sat_truncate_float_to_int_u32_f64(self.p(), dst.gp(), src.fp());
            }
            EXPR_I32_REINTERPRET_F32 => {
                self.p().cast::<SharedMacroAssemblerBase>().movd(dst.gp(), src.fp());
            }
            EXPR_I64_S_CONVERT_I32 => {
                self.movsxlq(dst.gp(), src.gp());
            }
            EXPR_I64_S_CONVERT_F32 => {
                emit_truncate_float_to_int_f32::<isize>(self.p(), dst.gp(), src.fp(), trap);
            }
            EXPR_I64_U_CONVERT_F32 => {
                if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
                    return false;
                }
                self.p().cast::<MacroAssembler>().cvttss2uiq_xmm_register(dst.gp(), src.fp(), trap);
            }
            EXPR_I64_S_CONVERT_F64 => {
                emit_truncate_float_to_int::<isize>(self.p(), dst.gp(), src.fp(), trap);
            }
            EXPR_I64_U_CONVERT_F64 => {
                if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
                    return false;
                }
                self.p().cast::<MacroAssembler>().cvttsd2uiq_xmm_register(dst.gp(), src.fp(), trap);
            }
            EXPR_I64_S_CONVERT_SAT_F32 => {
                emit_sat_truncate_float_to_int_isize_f32(self.p(), dst.gp(), src.fp());
            }
            EXPR_I64_U_CONVERT_SAT_F32 => {
                emit_sat_truncate_float_to_uint64_f32(self.p(), dst.gp(), src.fp());
            }
            EXPR_I64_S_CONVERT_SAT_F64 => {
                emit_sat_truncate_float_to_int_isize_f64(self.p(), dst.gp(), src.fp());
            }
            EXPR_I64_U_CONVERT_SAT_F64 => {
                emit_sat_truncate_float_to_uint64_f64(self.p(), dst.gp(), src.fp());
            }
            EXPR_I64_U_CONVERT_I32 => {
                self.emit_u32_to_uintptr(dst.gp(), src.gp());
            }
            EXPR_I64_REINTERPRET_F64 => {
                self.p().cast::<MacroAssembler>().movq_register(dst.gp(), src.fp());
            }
            EXPR_F32_S_CONVERT_I32 => {
                self.p().cast::<MacroAssembler>().cvtlsi2ss(dst.fp(), src.gp());
            }
            EXPR_F32_U_CONVERT_I32 => {
                self.movl::<Register, Register>(SCRATCH_REGISTER, src.gp());
                self.p().cast::<MacroAssembler>().cvtqsi2ss(dst.fp(), SCRATCH_REGISTER);
            }
            EXPR_F32_S_CONVERT_I64 => {
                self.p().cast::<MacroAssembler>().cvtqsi2ss(dst.fp(), src.gp());
            }
            EXPR_F32_U_CONVERT_I64 => {
                self.p().cast::<MacroAssembler>().cvtqui2ss(dst.fp(), src.gp());
            }
            EXPR_F32_CONVERT_F64 => {
                self.p().cast::<MacroAssembler>().cvtsd2ss(dst.fp(), src.fp());
            }
            EXPR_F32_REINTERPRET_I32 => {
                self.p().cast::<SharedMacroAssemblerBase>().movd(dst.fp(), src.gp());
            }
            EXPR_F64_S_CONVERT_I32 => {
                self.p().cast::<MacroAssembler>().cvtlsi2sd(dst.fp(), src.gp());
            }
            EXPR_F64_U_CONVERT_I32 => {
                self.movl::<Register, Register>(SCRATCH_REGISTER, src.gp());
                self.p().cast::<MacroAssembler>().cvtqsi2sd(dst.fp(), SCRATCH_REGISTER);
            }
            EXPR_F64_S_CONVERT_I64 => {
                self.p().cast::<MacroAssembler>().cvtqsi2sd(dst.fp(), src.gp());
            }
            EXPR_F64_U_CONVERT_I64 => {
                self.p().cast::<MacroAssembler>().cvtqui2sd(dst.fp(), src.gp());
            }
            EXPR_F64_CONVERT_F32 => {
                self.p().cast::<MacroAssembler>().cvtss2sd(dst.fp(), src.fp());
            }
            EXPR_F64_REINTERPRET_I64 => {
                self.p().cast::<MacroAssembler>().movq(dst.fp(), src.gp());
            }
            _ => {
                unreachable!();
            }
        }
        true
    }

    #[inline]
    pub unsafe fn emit_i32_signextend_i8(&self, dst: Register, src: Register) { self.movsxbl(dst, src); }

    #[inline]
    pub unsafe fn emit_i32_signextend_i16(&self, dst: Register, src: Register) { self.movsxwl(dst, src); }

    #[inline]
    pub unsafe fn emit_i64_signextend_i8(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.movsxbq_register(dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_signextend_i16(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.movsxwq_register(dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_signextend_i32(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.movsxlq(dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_jump(&self, label: Ptr<Label>) { self.jmp(label, LabelDistance::Far); }

    #[inline]
    pub unsafe fn emit_cond_jump(
        &self,
        cond: Condition,
        label: Ptr<Label>,
        kind: ValueKind,
        lhs: Register,
        rhs: Register,
        frozen: FreezeCacheState,
    ) {
        if rhs.ne(NO_REG.base) {
            match kind {
                ValueKind::I32 => {
                    self.cmpl::<Register, Register>(lhs, rhs);
                }
                ValueKind::Ref | ValueKind::RefNull => {
                    rt::dcheck!(matches!(cond, Condition::EQUAL | Condition::NOT_EQUAL));
                    // It's enough to do a 32-bit comparison. This is also necessary for
                    // null checks which only compare against a 32 bit value, not a full
                    // pointer.
                    self.cmpl::<Register, Register>(lhs, rhs);
                }
                ValueKind::I64 => {
                    self.cmpq::<Register, Register>(lhs, rhs);
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            rt::dcheck!(matches!(kind, ValueKind::I32));
            self.testl::<Register, Register>(lhs, lhs);
        }
        self.j(cond, label, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn emit_i32_cond_jumpi(
        &self,
        cond: Condition,
        label: Ptr<Label>,
        lhs: Register,
        imm: i32,
        frozen: FreezeCacheState,
    ) {
        self.p().cast::<MacroAssembler>().cmp(lhs, imm);
        self.j(cond, label, LabelDistance::Far);
    }

    /// ptrsize compare+jump, but with 32-bit immediate. This will get
    /// sign-extended on 64-bit architectures before the comparison.
    #[inline]
    pub unsafe fn emit_ptrsize_cond_jumpi(
        &self,
        cond: Condition,
        label: Ptr<Label>,
        lhs: Register,
        imm: i32,
        frozen: FreezeCacheState,
    ) {
        self.p().cast::<MacroAssembler>().cmpq(lhs, imm);
        self.j(cond, label, LabelDistance::Far);
    }

    /// Set {dst} to 1 if condition holds, 0 otherwise.
    #[inline]
    pub unsafe fn emit_i32_eqz(&self, dst: Register, src: Register) {
        self.testl::<Register, Register>(src, src);
        if use_apx_setzucc() {
            self.setzucc(Condition::Equal, dst);
        } else {
            self.setcc(Condition::Equal, dst);
            self.movzxbl::<Register>(dst, dst);
        }
    }

    #[inline]
    pub unsafe fn emit_i32_set_cond(&self, cond: Condition, dst: Register, lhs: Register, rhs: Register) {
        self.cmpl::<Register, Register>(lhs, rhs);
        if use_apx_setzucc() {
            self.setzucc(cond, dst);
        } else {
            self.setcc(cond, dst);
            self.movzxbl::<Register>(dst, dst);
        }
    }

    #[inline]
    pub unsafe fn emit_i64_eqz(&self, dst: Register, src: LiftoffRegister) {
        self.testq_register::<Register>(src.gp(), src.gp());
        if use_apx_setzucc() {
            self.setzucc(Condition::Equal, dst);
        } else {
            self.setcc(Condition::Equal, dst);
            self.movzxbl::<Register>(dst, dst);
        }
    }

    #[inline]
    pub unsafe fn emit_i64_set_cond(&self, cond: Condition, dst: Register, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        self.cmpq::<Register, Register>(lhs.gp(), rhs.gp());
        if use_apx_setzucc() {
            self.setzucc(cond, dst);
        } else {
            self.setcc(cond, dst);
            self.movzxbl::<Register>(dst, dst);
        }
    }
}

pub unsafe fn emit_float_set_cond_ucomisd(
    assm: Ptr<LiftoffAssembler>,
    cond: Condition,
    dst: Register,
    lhs: XMMRegister,
    rhs: XMMRegister,
) {
    let mut cont = Label::new();
    let mut not_nan = Label::new();
    assm.cast::<SharedMacroAssemblerBase>().ucomisd(lhs, rhs);
    // If PF is one, one of the operands was NaN. This needs special handling.
    assm.j(Condition::ParityOdd, not_nan.p(), LabelDistance::Near);
    // Return 1 for f32.ne, 0 for all other cases.
    if matches!(cond, Condition::NotEqual) {
        assm.movl::<Register, Immediate>(dst, Immediate::new(1));
    } else {
        assm.xorl_register::<Register>(dst, dst);
    }
    assm.jmp(cont.p(), LabelDistance::Near);
    assm.bind(not_nan.p());
    if use_apx_setzucc() {
        assm.setzucc(cond, dst);
    } else {
        assm.setcc(cond, dst);
        assm.movzxbl::<Register>(dst, dst);
    }
    assm.bind(cont.p());
}

pub unsafe fn emit_float_set_cond_ucomiss(
    assm: Ptr<LiftoffAssembler>,
    cond: Condition,
    dst: Register,
    lhs: XMMRegister,
    rhs: XMMRegister,
) {
    let mut cont = Label::new();
    let mut not_nan = Label::new();
    assm.cast::<SharedMacroAssemblerBase>().ucomiss(lhs, rhs);
    // If PF is one, one of the operands was NaN. This needs special handling.
    assm.j(Condition::ParityOdd, not_nan.p(), LabelDistance::Near);
    // Return 1 for f32.ne, 0 for all other cases.
    if matches!(cond, Condition::NotEqual) {
        assm.movl::<Register, Immediate>(dst, Immediate::new(1));
    } else {
        assm.xorl_register::<Register>(dst, dst);
    }
    assm.jmp(cont.p(), LabelDistance::Near);
    assm.bind(not_nan.p());
    if use_apx_setzucc() {
        assm.setzucc(cond, dst);
    } else {
        assm.setcc(cond, dst);
        assm.movzxbl::<Register>(dst, dst);
    }
    assm.bind(cont.p());
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f32_set_cond(&self, cond: Condition, dst: Register, lhs: XMMRegister, rhs: XMMRegister) {
        emit_float_set_cond_ucomiss(self.p(), cond, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_f64_set_cond(&self, cond: Condition, dst: Register, lhs: XMMRegister, rhs: XMMRegister) {
        emit_float_set_cond_ucomisd(self.p(), cond, dst, lhs, rhs);
    }

    /// Optional select support: Returns false if generic code (via branches)
    /// should be emitted instead.
    #[inline]
    pub unsafe fn emit_select(
        &self,
        dst: LiftoffRegister,
        condition: Register,
        true_value: LiftoffRegister,
        false_value: LiftoffRegister,
        kind: ValueKind,
    ) -> bool {
        if !matches!(kind, ValueKind::I32 | ValueKind::I64) {
            return false;
        }
        self.testl::<Register, Register>(condition, condition);
        if use_apx_cmovcc() {
            if matches!(kind, ValueKind::I32) {
                self.cfcmovl_register(Condition::NOT_ZERO, dst.gp(), false_value.gp(), true_value.gp());
            } else {
                self.cfcmovq_register(Condition::NOT_ZERO, dst.gp(), false_value.gp(), true_value.gp());
            }
        } else if matches!(kind, ValueKind::I32) {
            if dst.eq(false_value) {
                self.cmovl(Condition::NOT_ZERO, dst.gp(), true_value.gp());
            } else {
                if !dst.eq(true_value) {
                    self.movl::<Register, Register>(dst.gp(), true_value.gp());
                }
                self.cmovl(Condition::ZERO, dst.gp(), false_value.gp());
            }
        } else if dst.eq(false_value) {
            self.cmovq(Condition::NOT_ZERO, dst.gp(), true_value.gp());
        } else {
            if !dst.eq(true_value) {
                self.movq::<Register, Register>(dst.gp(), true_value.gp());
            }
            self.cmovq(Condition::ZERO, dst.gp(), false_value.gp());
        }
        true
    }

    #[inline]
    pub unsafe fn emit_smi_check(
        &self,
        obj: Register,
        target: Ptr<Label>,
        mode: SmiCheckMode,
        frozen: FreezeCacheState,
    ) {
        self.testb_immediate(obj, Immediate::new(SMI_TAG_MASK as i32));
        let condition: Condition =
            if matches!(mode, SmiCheckMode::JumpOnSmi) { Condition::ZERO } else { Condition::NOT_ZERO };
        self.j(condition, target, LabelDistance::Far);
    }
}

// TODO(fanchenk): Distinguish mov* if data bypass delay matter.

pub unsafe fn emit_simd_commutative_bin_op_vaddpd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vaddpd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.addpd(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.addpd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vcmpeqpd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vcmpeqpd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.cmpeqpd(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.cmpeqpd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vcmpeqps(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vcmpeqps(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.cmpeqps(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.cmpeqps(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vcmpneqpd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vcmpneqpd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.cmpneqpd(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.cmpneqpd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vcmpneqps(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vcmpneqps(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.cmpneqps(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.cmpneqps(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vmulpd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vmulpd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.mulpd(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.mulpd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vmulps(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vmulps(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.mulps(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.mulps(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpaddb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.paddb(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.paddb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpaddd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.paddd(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.paddd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddq(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpaddq(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.paddq(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.paddq(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddsb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpaddsb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.paddsb(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.paddsb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddsw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpaddsw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.paddsw(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.paddsw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddusb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpaddusb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.paddusb(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.paddusb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddusw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpaddusw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.paddusw(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.paddusw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpaddw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.paddw(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.paddw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpand(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpand(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pand(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pand(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpavgb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpavgb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pavgb(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pavgb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpavgw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpavgw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pavgw(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pavgw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpcmpeqb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpcmpeqb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pcmpeqb(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pcmpeqb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpcmpeqd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpcmpeqd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pcmpeqd(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pcmpeqd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpcmpeqq(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpcmpeqq(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pcmpeqq(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pcmpeqq(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpcmpeqw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpcmpeqw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pcmpeqw(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pcmpeqw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaddwd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpmaddwd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pmaddwd(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pmaddwd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaxsb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpmaxsb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pmaxsb(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pmaxsb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaxsd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpmaxsd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pmaxsd(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pmaxsd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaxsw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpmaxsw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pmaxsw(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pmaxsw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaxub(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpmaxub(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pmaxub(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pmaxub(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaxud(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpmaxud(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pmaxud(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pmaxud(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaxuw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpmaxuw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pmaxuw(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pmaxuw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpminsb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpminsb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pminsb(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pminsb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpminsd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpminsd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pminsd(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pminsd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpminsw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpminsw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pminsw(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pminsw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpminub(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpminub(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pminub(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pminub(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpminud(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpminud(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pminud(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pminud(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpminuw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpminuw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pminuw(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pminuw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmulhrsw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpmulhrsw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pmulhrsw(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pmulhrsw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmulld(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpmulld(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pmulld(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pmulld(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmullw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpmullw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pmullw(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pmullw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpor(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpor(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.por(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.por(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpxor(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpxor(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.pxor(dst.fp(), lhs.fp());
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pxor(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vaddps(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vaddps(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.addps(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.addps(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vandnps(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vandnps(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.andnps(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.andnps(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vcmplepd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vcmplepd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.cmplepd(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.cmplepd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vcmpleps(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vcmpleps(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.cmpleps(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.cmpleps(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vcmpltpd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vcmpltpd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.cmpltpd(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.cmpltpd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vcmpltps(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vcmpltps(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.cmpltps(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.cmpltps(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vdivpd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vdivpd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.divpd(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.divpd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vdivps(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vdivps(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.divps(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.divps(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vmaxpd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vmaxpd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.maxpd(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.maxpd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vmaxps(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vmaxps(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.maxps(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.maxps(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vminpd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vminpd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.minpd(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.minpd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vminps(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vminps(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.minps(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.minps(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpackssdw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpackssdw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.packssdw(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.packssdw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpacksswb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpacksswb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.packsswb(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.packsswb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpackusdw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpackusdw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.packusdw(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.packusdw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpackuswb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpackuswb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.packuswb(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.packuswb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpcmpgtb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpcmpgtb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.pcmpgtb(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pcmpgtb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpcmpgtd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpcmpgtd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.pcmpgtd(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pcmpgtd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpcmpgtw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpcmpgtw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.pcmpgtw(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.pcmpgtw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsubb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.psubb(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.psubb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsubd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.psubd(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.psubd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubq(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsubq(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.psubq(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.psubq(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubsb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsubsb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.psubsb(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.psubsb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubsw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsubsw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.psubsw(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.psubsw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubusb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsubusb(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.psubusb(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.psubusb(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubusw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsubusw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.psubusw(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.psubusw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsubw(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.psubw(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.psubw(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vsubpd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vsubpd(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.subpd(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.subpd(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vsubps(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vsubps(dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    if dst.fp().eq(rhs.fp().base) {
        assm.movaps(SCRATCH_DOUBLE_REG, rhs.fp());
        assm.movaps(dst.fp(), lhs.fp());
        assm.subps(dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(lhs.fp().base) {
            assm.movaps(dst.fp(), lhs.fp());
        }
        assm.subps(dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_shift_op_vpslld(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 5) - 1;
    assm.movq::<Register, Register>(SCRATCH_REGISTER, count.gp());
    assm.andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
    assm.cast::<MacroAssembler>().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpslld(dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.pslld(dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsllq(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 6) - 1;
    assm.movq::<Register, Register>(SCRATCH_REGISTER, count.gp());
    assm.andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
    assm.cast::<MacroAssembler>().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsllq(dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psllq(dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsllw(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 4) - 1;
    assm.movq::<Register, Register>(SCRATCH_REGISTER, count.gp());
    assm.andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
    assm.cast::<MacroAssembler>().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsllw(dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psllw(dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsrad(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 5) - 1;
    assm.movq::<Register, Register>(SCRATCH_REGISTER, count.gp());
    assm.andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
    assm.cast::<MacroAssembler>().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsrad(dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psrad(dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsraw(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 4) - 1;
    assm.movq::<Register, Register>(SCRATCH_REGISTER, count.gp());
    assm.andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
    assm.cast::<MacroAssembler>().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsraw(dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psraw(dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsrld(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 5) - 1;
    assm.movq::<Register, Register>(SCRATCH_REGISTER, count.gp());
    assm.andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
    assm.cast::<MacroAssembler>().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsrld(dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psrld(dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsrlq(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 6) - 1;
    assm.movq::<Register, Register>(SCRATCH_REGISTER, count.gp());
    assm.andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
    assm.cast::<MacroAssembler>().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsrlq(dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psrlq(dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsrlw(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 4) - 1;
    assm.movq::<Register, Register>(SCRATCH_REGISTER, count.gp());
    assm.andq_register::<Immediate>(SCRATCH_REGISTER, Immediate::new(mask));
    assm.cast::<MacroAssembler>().movq(SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsrlw(dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psrlw(dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpslld(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 5) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpslld_u8(dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.pslld_u8(dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsllq(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 6) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsllq_u8(dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psllq_u8(dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsllw(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 4) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsllw_u8(dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psllw_u8(dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsrad(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 5) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsrad_u8(dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psrad_u8(dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsraw(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 4) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsraw_u8(dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psraw_u8(dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsrld(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 5) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsrld_u8(dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psrld_u8(dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsrlq(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 6) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsrlq_u8(dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psrlq_u8(dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsrlw(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 4) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        assm.vpsrlw_u8(dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().ne(operand.fp().base) {
            assm.movaps(dst.fp(), operand.fp());
        }
        assm.psrlw_u8(dst.fp(), shift);
    }
}

#[inline]
pub unsafe fn emit_any_true(assm: Ptr<LiftoffAssembler>, dst: LiftoffRegister, src: LiftoffRegister) {
    if use_apx_setzucc() {
        assm.cast::<SharedMacroAssemblerBase>().ptest(src.fp(), src.fp());
        assm.setzucc(Condition::NotEqual, dst.gp());
    } else {
        assm.xorq_register::<Register>(dst.gp(), dst.gp());
        assm.cast::<SharedMacroAssemblerBase>().ptest(src.fp(), src.fp());
        assm.setcc(Condition::NotEqual, dst.gp());
    }
}

#[inline]
pub unsafe fn emit_all_true_pcmpeqb(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    src: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    let tmp = SCRATCH_DOUBLE_REG;
    if use_apx_setzucc() {
        assm.cast::<SharedMacroAssemblerBase>().pxor(tmp, tmp);
        assm.cast::<SharedMacroAssemblerBase>().pcmpeqb(tmp, src.fp());
        assm.cast::<SharedMacroAssemblerBase>().ptest(tmp, tmp);
        assm.setzucc(Condition::Equal, dst.gp());
    } else {
        assm.xorq_register::<Register>(dst.gp(), dst.gp());
        assm.cast::<SharedMacroAssemblerBase>().pxor(tmp, tmp);
        assm.cast::<SharedMacroAssemblerBase>().pcmpeqb(tmp, src.fp());
        assm.cast::<SharedMacroAssemblerBase>().ptest(tmp, tmp);
        assm.setcc(Condition::Equal, dst.gp());
    }
}

#[inline]
pub unsafe fn emit_all_true_pcmpeqd(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    src: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    let tmp = SCRATCH_DOUBLE_REG;
    if use_apx_setzucc() {
        assm.cast::<SharedMacroAssemblerBase>().pxor(tmp, tmp);
        assm.cast::<SharedMacroAssemblerBase>().pcmpeqd(tmp, src.fp());
        assm.cast::<SharedMacroAssemblerBase>().ptest(tmp, tmp);
        assm.setzucc(Condition::Equal, dst.gp());
    } else {
        assm.xorq_register::<Register>(dst.gp(), dst.gp());
        assm.cast::<SharedMacroAssemblerBase>().pxor(tmp, tmp);
        assm.cast::<SharedMacroAssemblerBase>().pcmpeqd(tmp, src.fp());
        assm.cast::<SharedMacroAssemblerBase>().ptest(tmp, tmp);
        assm.setcc(Condition::Equal, dst.gp());
    }
}

#[inline]
pub unsafe fn emit_all_true_pcmpeqq(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    src: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    let tmp = SCRATCH_DOUBLE_REG;
    if use_apx_setzucc() {
        assm.cast::<SharedMacroAssemblerBase>().pxor(tmp, tmp);
        assm.cast::<SharedMacroAssemblerBase>().pcmpeqq(tmp, src.fp());
        assm.cast::<SharedMacroAssemblerBase>().ptest(tmp, tmp);
        assm.setzucc(Condition::Equal, dst.gp());
    } else {
        assm.xorq_register::<Register>(dst.gp(), dst.gp());
        assm.cast::<SharedMacroAssemblerBase>().pxor(tmp, tmp);
        assm.cast::<SharedMacroAssemblerBase>().pcmpeqq(tmp, src.fp());
        assm.cast::<SharedMacroAssemblerBase>().ptest(tmp, tmp);
        assm.setcc(Condition::Equal, dst.gp());
    }
}

#[inline]
pub unsafe fn emit_all_true_pcmpeqw(
    mut assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    src: LiftoffRegister,
    feature: optional_2<CpuFeature>,
) {
    rt::scoped!(OptionalCpuFeatureScope, sse_scope = OptionalCpuFeatureScope::new());
    if feature.has_value() {
        sse_scope.emplace(assm.p(), feature.deref_mut());
    }
    let tmp = SCRATCH_DOUBLE_REG;
    if use_apx_setzucc() {
        assm.cast::<SharedMacroAssemblerBase>().pxor(tmp, tmp);
        assm.cast::<SharedMacroAssemblerBase>().pcmpeqw(tmp, src.fp());
        assm.cast::<SharedMacroAssemblerBase>().ptest(tmp, tmp);
        assm.setzucc(Condition::Equal, dst.gp());
    } else {
        assm.xorq_register::<Register>(dst.gp(), dst.gp());
        assm.cast::<SharedMacroAssemblerBase>().pxor(tmp, tmp);
        assm.cast::<SharedMacroAssemblerBase>().pcmpeqw(tmp, src.fp());
        assm.cast::<SharedMacroAssemblerBase>().ptest(tmp, tmp);
        assm.setcc(Condition::Equal, dst.gp());
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn load_transform(
        &self,
        dst: LiftoffRegister,
        src_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        type_: LoadType,
        transform: LoadTransformationKind,
        trapping_load_pc: Ptr<u32>,
        i64_offset: bool,
    ) {
        let src_op = get_mem_op(self.p(), src_addr, offset_reg, offset_imm, ScaleFactor::Times1);
        *trapping_load_pc.m() = self.pc_offset() as u32;
        let memtype = type_.mem_type();
        if matches!(transform, LoadTransformationKind::Extend) {
            if memtype.eq(MachineType::Int8()) {
                self.p().cast::<SharedMacroAssemblerBase>().pmovsxbw(dst.fp(), src_op);
            } else if memtype.eq(MachineType::Uint8()) {
                self.p().cast::<SharedMacroAssemblerBase>().pmovzxbw(dst.fp(), src_op);
            } else if memtype.eq(MachineType::Int16()) {
                self.p().cast::<SharedMacroAssemblerBase>().pmovsxwd(dst.fp(), src_op);
            } else if memtype.eq(MachineType::Uint16()) {
                self.p().cast::<SharedMacroAssemblerBase>().pmovzxwd(dst.fp(), src_op);
            } else if memtype.eq(MachineType::Int32()) {
                self.p().cast::<SharedMacroAssemblerBase>().pmovsxdq(dst.fp(), src_op);
            } else if memtype.eq(MachineType::Uint32()) {
                self.p().cast::<SharedMacroAssemblerBase>().pmovzxdq(dst.fp(), src_op);
            }
        } else if matches!(transform, LoadTransformationKind::ZeroExtend) {
            if memtype.eq(MachineType::Int32()) {
                self.p().cast::<SharedMacroAssemblerBase>().movss(dst.fp(), src_op);
            } else {
                rt::dcheck!(MachineType::Int64().eq(memtype));
                self.p().cast::<SharedMacroAssemblerBase>().movsd(dst.fp(), src_op);
            }
        } else if memtype.eq(MachineType::Int8()) {
            self.p().cast::<SharedMacroAssemblerBase>().s128_load8_splat(dst.fp(), src_op, SCRATCH_DOUBLE_REG);
        } else if memtype.eq(MachineType::Int16()) {
            self.p().cast::<SharedMacroAssemblerBase>().s128_load16_splat(dst.fp(), src_op, SCRATCH_DOUBLE_REG);
        } else if memtype.eq(MachineType::Int32()) {
            self.p().cast::<SharedMacroAssemblerBase>().s128_load32_splat(dst.fp(), src_op);
        } else if memtype.eq(MachineType::Int64()) {
            self.p().cast::<SharedMacroAssemblerBase>().movddup(dst.fp(), src_op);
        }
    }

    #[inline]
    pub unsafe fn load_lane(
        &self,
        dst: LiftoffRegister,
        src: LiftoffRegister,
        addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        type_: LoadType,
        laneidx: u8,
        trapping_load_pc: Ptr<u32>,
        i64_offset: bool,
    ) {
        if offset_reg.ne(NO_REG.base) && !i64_offset {}
        let src_op = get_mem_op(self.p(), addr, offset_reg, offset_imm, ScaleFactor::Times1);
        let mem_type = type_.mem_type();
        if mem_type.eq(MachineType::Int8()) {
            self.p().cast::<SharedMacroAssemblerBase>().pinsrb_operand(
                dst.fp(),
                src.fp(),
                src_op,
                laneidx,
                trapping_load_pc,
            );
        } else if mem_type.eq(MachineType::Int16()) {
            self.p().cast::<SharedMacroAssemblerBase>().pinsrw_operand(
                dst.fp(),
                src.fp(),
                src_op,
                laneidx,
                trapping_load_pc,
            );
        } else if mem_type.eq(MachineType::Int32()) {
            self.p().cast::<SharedMacroAssembler>().pinsrd_xmm_register_operand(
                dst.fp(),
                src.fp(),
                src_op,
                laneidx,
                trapping_load_pc,
            );
        } else {
            rt::dcheck!(MachineType::Int64().eq(mem_type));
            self.p().cast::<MacroAssembler>().pinsrq_operand(dst.fp(), src.fp(), src_op, laneidx, trapping_load_pc);
        }
    }

    #[inline]
    pub unsafe fn store_lane(
        &self,
        dst: Register,
        offset: Register,
        offset_imm: usize,
        src: LiftoffRegister,
        type_: StoreType,
        lane: u8,
        trapping_store_pc: Ptr<u32>,
        i64_offset: bool,
    ) {
        if offset.ne(NO_REG.base) && !i64_offset {}
        let dst_op = get_mem_op(self.p(), dst, offset, offset_imm, ScaleFactor::Times1);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc.m() = self.pc_offset() as u32;
        }
        let rep = type_.mem_rep();
        if matches!(rep, MachineRepresentation::Word8) {
            self.p().cast::<SharedMacroAssemblerBase>().pextrb(dst_op, src.fp(), lane);
        } else if matches!(rep, MachineRepresentation::Word16) {
            self.p().cast::<SharedMacroAssemblerBase>().pextrw(dst_op, src.fp(), lane);
        } else if matches!(rep, MachineRepresentation::Word32) {
            self.p().cast::<SharedMacroAssemblerBase>().s128_store32_lane(dst_op, src.fp(), lane);
        } else {
            rt::dcheck!(matches!(rep, MachineRepresentation::Word64));
            self.p().cast::<SharedMacroAssemblerBase>().s128_store64_lane(dst_op, src.fp(), lane);
        }
    }

    #[inline]
    pub unsafe fn emit_i8x16_shuffle(
        &self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
        shuffle: Ptr<u8>,
        is_swizzle: bool,
    ) {
        if is_swizzle {
            let mut imms = rt::room!([u32; 4]);
            // Shuffles that use just 1 operand are called swizzles, rhs can be ignored.
            SimdShuffle::pack16_lanes(imms.p().cast(), shuffle);
            self.p().cast::<MacroAssembler>().move_xmm_register_usize_with_low(
                SCRATCH_DOUBLE_REG,
                make_uint64(imms[3], imms[2]),
                make_uint64(imms[1], imms[0]),
            );
            self.p().cast::<SharedMacroAssemblerBase>().pshufb_with_mask(dst.fp(), lhs.fp(), SCRATCH_DOUBLE_REG);
            return;
        }
        let mut mask1: [usize; 2] = [0; 2];
        let mut i: i32 = 15;
        while i >= 0 {
            let lane = *shuffle.offset(i as isize);
            let j = i >> 3;
            *mask1.p().cast::<usize>().offset(j as isize).m() <<= 8;
            *mask1.p().cast::<usize>().offset(j as isize).m() |=
                if (lane as i32) < SIMD128_SIZE { lane as i32 } else { 0x80i32 } as usize;
            i -= 1;
        }
        self.p().cast::<MacroAssembler>().move_xmm_register_usize_with_low(SCRATCH_DOUBLE_REG2, mask1[1], mask1[0]);
        self.p().cast::<SharedMacroAssemblerBase>().pshufb_with_mask(SCRATCH_DOUBLE_REG, lhs.fp(), SCRATCH_DOUBLE_REG2);
        let mut mask2: [usize; 2] = [0; 2];
        let mut i: i32 = 15;
        while i >= 0 {
            let lane = *shuffle.offset(i as isize);
            let j = i >> 3;
            *mask2.p().cast::<usize>().offset(j as isize).m() <<= 8;
            *mask2.p().cast::<usize>().offset(j as isize).m() |=
                if lane as i32 >= SIMD128_SIZE { (lane & 0x0F) as i32 } else { 0x80i32 } as usize;
            i -= 1;
        }
        self.p().cast::<MacroAssembler>().move_xmm_register_usize_with_low(SCRATCH_DOUBLE_REG2, mask2[1], mask2[0]);
        self.p().cast::<SharedMacroAssemblerBase>().pshufb_with_mask(dst.fp(), rhs.fp(), SCRATCH_DOUBLE_REG2);
        self.p().cast::<SharedMacroAssemblerBase>().por(dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i8x16_swizzle(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().i8x16_swizzle(
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_REGISTER,
            false,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_relaxed_swizzle(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().i8x16_swizzle(
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_REGISTER,
            true,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_relaxed_trunc_f32x4_s(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().cvttps2dq(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_relaxed_trunc_f32x4_u(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.emit_i32x4_uconvert_f32x4(dst, src);
    }

    #[inline]
    pub unsafe fn emit_i32x4_relaxed_trunc_f64x2_s_zero(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().cvttpd2dq(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_relaxed_trunc_f64x2_u_zero(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.emit_i32x4_trunc_sat_f64x2_u_zero(dst, src);
    }

    #[inline]
    pub unsafe fn emit_s128_relaxed_laneselect(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        mask: LiftoffRegister,
        lane_width: i32,
    ) {
        // Passing {src2} first is not a typo: the x86 instructions copy from the
        // second operand when the mask is 1, contrary to the Wasm instruction.
        if lane_width == 8 {
            self.p().cast::<SharedMacroAssemblerBase>().pblendvb(dst.fp(), src2.fp(), src1.fp(), mask.fp());
        } else if lane_width == 32 {
            self.p().cast::<SharedMacroAssemblerBase>().blendvps(dst.fp(), src2.fp(), src1.fp(), mask.fp());
        } else if lane_width == 64 {
            self.p().cast::<SharedMacroAssemblerBase>().blendvpd(dst.fp(), src2.fp(), src1.fp(), mask.fp());
        } else {
            unreachable!();
        }
    }

    #[inline]
    pub unsafe fn emit_i8x16_popcnt(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<MacroAssembler>().i8x16_popcnt(
            dst.fp(),
            src.fp(),
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG2,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_splat(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i8x16_splat(dst.fp(), src.gp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i16x8_splat(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i16x8_splat(dst.fp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_splat(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().movd(dst.fp(), src.gp());
        self.p().cast::<SharedMacroAssemblerBase>().pshufd(dst.fp(), dst.fp(), 0);
    }

    #[inline]
    pub unsafe fn emit_i64x2_splat(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<MacroAssembler>().movq(dst.fp(), src.gp());
        self.p().cast::<SharedMacroAssemblerBase>().movddup(dst.fp(), dst.fp());
    }

    #[inline]
    pub unsafe fn emit_f32x4_splat(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().f32x4_splat(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_f64x2_splat(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().movddup(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i8x16_eq(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqb(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_ne(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqb(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqb(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        self.p().cast::<SharedMacroAssemblerBase>().pxor(dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i8x16_gt_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpcmpgtb(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_gt_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            self.p().cast::<SharedMacroAssemblerBase>().movaps(SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpmaxub(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqb(dst.fp(), ref_);
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqb(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        self.p().cast::<SharedMacroAssemblerBase>().pxor(dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i8x16_ge_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            self.p().cast::<SharedMacroAssemblerBase>().movaps(SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpminsb(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqb(dst.fp(), ref_);
    }

    #[inline]
    pub unsafe fn emit_i8x16_ge_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            self.p().cast::<SharedMacroAssemblerBase>().movaps(SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpminub(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqb(dst.fp(), ref_);
    }

    #[inline]
    pub unsafe fn emit_i16x8_eq(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_ne(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqw(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        self.p().cast::<SharedMacroAssemblerBase>().pxor(dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i16x8_gt_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpcmpgtw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_gt_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            self.p().cast::<SharedMacroAssemblerBase>().movaps(SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpmaxuw(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqw(dst.fp(), ref_);
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqw(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        self.p().cast::<SharedMacroAssemblerBase>().pxor(dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i16x8_ge_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            self.p().cast::<SharedMacroAssemblerBase>().movaps(SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpminsw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqw(dst.fp(), ref_);
    }

    #[inline]
    pub unsafe fn emit_i16x8_ge_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            self.p().cast::<SharedMacroAssemblerBase>().movaps(SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpminuw(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqw(dst.fp(), ref_);
    }

    #[inline]
    pub unsafe fn emit_i32x4_eq(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i32x4_ne(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        self.p().cast::<SharedMacroAssemblerBase>().pxor(dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i32x4_gt_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpcmpgtd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i32x4_gt_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            self.p().cast::<SharedMacroAssemblerBase>().movaps(SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpmaxud(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqd(dst.fp(), ref_);
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        self.p().cast::<SharedMacroAssemblerBase>().pxor(dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i32x4_ge_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            self.p().cast::<SharedMacroAssemblerBase>().movaps(SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpminsd(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqd(dst.fp(), ref_);
    }

    #[inline]
    pub unsafe fn emit_i32x4_ge_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            self.p().cast::<SharedMacroAssemblerBase>().movaps(SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpminud(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqd(dst.fp(), ref_);
    }

    #[inline]
    pub unsafe fn emit_i64x2_eq(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqq(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i64x2_ne(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqq(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().pcmpeqq(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        self.p().cast::<SharedMacroAssemblerBase>().pxor(dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i64x2_gt_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Different register alias requirements depending on CpuFeatures supported:
        if CpuFeatures::is_supported(CpuFeature::AVX) || CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            // 1. AVX, or SSE4_2 no requirements (I64x2GtS takes care of aliasing).
            self.p().cast::<SharedMacroAssemblerBase>().i64x2_gt_s(dst.fp(), lhs.fp(), rhs.fp(), SCRATCH_DOUBLE_REG);
        } else {
            // 2. Else, dst != lhs && dst != rhs (lhs == rhs is ok).
            if dst.eq(lhs) || dst.eq(rhs) {
                self.p().cast::<SharedMacroAssemblerBase>().i64x2_gt_s(
                    SCRATCH_DOUBLE_REG2,
                    lhs.fp(),
                    rhs.fp(),
                    SCRATCH_DOUBLE_REG,
                );
                self.movaps(dst.fp(), SCRATCH_DOUBLE_REG2);
            } else {
                self.p().cast::<SharedMacroAssemblerBase>().i64x2_gt_s(
                    dst.fp(),
                    lhs.fp(),
                    rhs.fp(),
                    SCRATCH_DOUBLE_REG,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn emit_i64x2_ge_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Different register alias requirements depending on CpuFeatures supported:
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // 1. AVX, no requirements.
            self.p().cast::<SharedMacroAssemblerBase>().i64x2_ge_s(dst.fp(), lhs.fp(), rhs.fp(), SCRATCH_DOUBLE_REG);
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            // 2. SSE4_2, dst != lhs.
            if dst.eq(lhs) {
                self.p().cast::<SharedMacroAssemblerBase>().i64x2_ge_s(
                    SCRATCH_DOUBLE_REG2,
                    lhs.fp(),
                    rhs.fp(),
                    SCRATCH_DOUBLE_REG,
                );
                self.movaps(dst.fp(), SCRATCH_DOUBLE_REG2);
            } else {
                self.p().cast::<SharedMacroAssemblerBase>().i64x2_ge_s(
                    dst.fp(),
                    lhs.fp(),
                    rhs.fp(),
                    SCRATCH_DOUBLE_REG,
                );
            }
        } else {
            // 3. Else, dst != lhs && dst != rhs (lhs == rhs is ok).
            if dst.eq(lhs) || dst.eq(rhs) {
                self.p().cast::<SharedMacroAssemblerBase>().i64x2_ge_s(
                    SCRATCH_DOUBLE_REG2,
                    lhs.fp(),
                    rhs.fp(),
                    SCRATCH_DOUBLE_REG,
                );
                self.movaps(dst.fp(), SCRATCH_DOUBLE_REG2);
            } else {
                self.p().cast::<SharedMacroAssemblerBase>().i64x2_ge_s(
                    dst.fp(),
                    lhs.fp(),
                    rhs.fp(),
                    SCRATCH_DOUBLE_REG,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn emit_f32x4_eq(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vcmpeqps(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f32x4_ne(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vcmpneqps(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f32x4_lt(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vcmpltps(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f32x4_le(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vcmpleps(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_eq(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vcmpeqpd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_ne(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vcmpneqpd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_lt(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vcmpltpd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_le(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vcmplepd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_s128_const(&self, dst: LiftoffRegister, imms: Ptr<u8>) {
        let mut vals = rt::room!([usize; 2]);
        rt::memcpy_inline(
            vals.p().cast::<rt::c_void>(),
            imms.cast::<rt::c_void>(),
            rt::len(vals.p()) * size_of::<usize>(),
        );
        self.p().cast::<MacroAssembler>().move_xmm_register_usize_with_low(dst.fp(), vals[1], vals[0]);
    }

    #[inline]
    pub unsafe fn emit_s128_not(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<MacroAssembler>().s128_not(dst.fp(), src.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_s128_and(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpand(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_s128_or(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpor(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_s128_xor(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpxor(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_s128_select(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        mask: LiftoffRegister,
    ) {
        // Ensure that we don't overwrite any inputs with the movaps below.
        rt::dcheck!(!dst.eq(src1));
        rt::dcheck!(!dst.eq(src2));
        // AVX10 vpternlogd and non-AVX fallback require dst == mask.
        if (use_avx10_1() || !CpuFeatures::is_supported(CpuFeature::AVX)) && !dst.eq(mask) {
            self.p().cast::<SharedMacroAssemblerBase>().movaps(dst.fp(), mask.fp());
            self.p().cast::<MacroAssembler>().s128_select(dst.fp(), dst.fp(), src1.fp(), src2.fp(), SCRATCH_DOUBLE_REG);
        } else {
            self.p().cast::<MacroAssembler>().s128_select(
                dst.fp(),
                mask.fp(),
                src1.fp(),
                src2.fp(),
                SCRATCH_DOUBLE_REG,
            );
        }
    }

    #[inline]
    pub unsafe fn emit_i8x16_neg(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        if dst.fp().eq(src.fp().base) {
            self.p().cast::<SharedMacroAssemblerBase>().pcmpeqd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
            self.p().cast::<SharedMacroAssemblerBase>().psignb(dst.fp(), SCRATCH_DOUBLE_REG);
        } else {
            self.p().cast::<SharedMacroAssemblerBase>().pxor(dst.fp(), dst.fp());
            self.p().cast::<SharedMacroAssemblerBase>().psubb(dst.fp(), src.fp());
        }
    }

    #[inline]
    pub unsafe fn emit_v128_anytrue(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        emit_any_true(self.p(), dst, src);
    }

    #[inline]
    pub unsafe fn emit_i8x16_alltrue(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        emit_all_true_pcmpeqb(self.p(), dst, src, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_bitmask(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().pmovmskb(dst.gp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i8x16_shl(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i8x16_shl_register(
            dst.fp(),
            lhs.fp(),
            rhs.gp(),
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG2,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shli(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        self.p().cast::<SharedMacroAssemblerBase>().i8x16_shl(
            dst.fp(),
            lhs.fp(),
            rhs as u8,
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shr_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i8x16_shr_s_register(
            dst.fp(),
            lhs.fp(),
            rhs.gp(),
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG2,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shri_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        self.p().cast::<SharedMacroAssemblerBase>().i8x16_shr_s(dst.fp(), lhs.fp(), rhs as u8, SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i8x16_shr_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i8x16_shr_u_register(
            dst.fp(),
            lhs.fp(),
            rhs.gp(),
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG2,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shri_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        self.p().cast::<SharedMacroAssemblerBase>().i8x16_shr_u(
            dst.fp(),
            lhs.fp(),
            rhs as u8,
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_add(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpaddb(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_add_sat_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpaddsb(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_add_sat_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpaddusb(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_sub(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpsubb(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_sub_sat_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpsubsb(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_sub_sat_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpsubusb(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_min_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpminsb(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i8x16_min_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpminub(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_max_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaxsb(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i8x16_max_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaxub(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_neg(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        if dst.fp().eq(src.fp().base) {
            self.p().cast::<SharedMacroAssemblerBase>().pcmpeqd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
            self.p().cast::<SharedMacroAssemblerBase>().psignw(dst.fp(), SCRATCH_DOUBLE_REG);
        } else {
            self.p().cast::<SharedMacroAssemblerBase>().pxor(dst.fp(), dst.fp());
            self.p().cast::<SharedMacroAssemblerBase>().psubw(dst.fp(), src.fp());
        }
    }

    #[inline]
    pub unsafe fn emit_i16x8_alltrue(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        emit_all_true_pcmpeqw(self.p(), dst, src, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_bitmask(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        let tmp = SCRATCH_DOUBLE_REG;
        self.p().cast::<SharedMacroAssemblerBase>().packsswb(tmp, src.fp());
        self.p().cast::<SharedMacroAssemblerBase>().pmovmskb(dst.gp(), tmp);
        self.shrq_register(dst.gp(), Immediate::new(8));
    }

    #[inline]
    pub unsafe fn emit_i16x8_shl(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsllw(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shli(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsllw(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shr_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsraw(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shri_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsraw(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shr_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsrlw(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shri_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsrlw(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_add(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpaddw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_add_sat_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpaddsw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_add_sat_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpaddusw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_sub(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpsubw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_sub_sat_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpsubsw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_sub_sat_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpsubusw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_mul(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmullw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_min_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpminsw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_min_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpminuw(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i16x8_max_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaxsw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_max_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaxuw(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i16x8_extadd_pairwise_i8x16_s(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().i16x8_ext_add_pairwise_i8x16_s(
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extadd_pairwise_i8x16_u(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().i16x8_ext_add_pairwise_i8x16_u(dst.fp(), src.fp(), SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_i16x8_extmul_low_i8x16_s(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().i16x8_ext_mul_low(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
            /* is_signed= */ true,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extmul_low_i8x16_u(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().i16x8_ext_mul_low(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
            /* is_signed= */ false,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extmul_high_i8x16_s(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().i16x8_ext_mul_high_s(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extmul_high_i8x16_u(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().i16x8_ext_mul_high_u(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_q15mulr_sat_s(&self, dst: LiftoffRegister, src1: LiftoffRegister, src2: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i16x8_q15_mul_r_sat_s(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_relaxed_q15mulr_s(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        emit_simd_commutative_bin_op_vpmulhrsw(self.p(), dst, src1, src2, optional_2::from_value(CpuFeature::SSSE3));
    }

    #[inline]
    pub unsafe fn emit_i16x8_dot_i8x16_i7x16_s(
        &self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        let mut lhs_src = lhs.fp();
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.eq(lhs) && !dst.eq(rhs) {
            self.movdqa_2_xmm_registers(SCRATCH_DOUBLE_REG, lhs.fp());
            lhs_src = SCRATCH_DOUBLE_REG;
        }
        self.p().cast::<SharedMacroAssemblerBase>().i16x8_dot_i8x16_i7x16_s(dst.fp(), lhs_src, rhs.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_dot_i8x16_i7x16_add_s(
        &self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
        acc: LiftoffRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX_VNNI) || CpuFeatures::is_supported(CpuFeature::AVX_VNNI_INT8) {
            self.p().cast::<SharedMacroAssemblerBase>().i32x4_dot_i8x16_i7x16_add_s(
                dst.fp(),
                lhs.fp(),
                rhs.fp(),
                acc.fp(),
                SCRATCH_DOUBLE_REG,
                SCRATCH_DOUBLE_REG,
            );
        } else {
            let tmp1 = self
                .get_unused_register_reg_class(TMP_RC, LiftoffRegList::with_regs_liftoff_register(dst, lhs, rhs, acc));
            let tmp2 = self.get_unused_register_reg_class(
                TMP_RC,
                LiftoffRegList::with_regs_liftoff_register_liftoff_register(dst, lhs, rhs, acc, tmp1),
            );
            self.p().cast::<SharedMacroAssemblerBase>().i32x4_dot_i8x16_i7x16_add_s(
                dst.fp(),
                lhs.fp(),
                rhs.fp(),
                acc.fp(),
                tmp1.fp(),
                tmp2.fp(),
            );
        }
    }
}

pub const TMP_RC: RegClass = RegClass::FpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i32x4_neg(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        if dst.fp().eq(src.fp().base) {
            self.p().cast::<SharedMacroAssemblerBase>().pcmpeqd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
            self.p().cast::<SharedMacroAssemblerBase>().psignd(dst.fp(), SCRATCH_DOUBLE_REG);
        } else {
            self.p().cast::<SharedMacroAssemblerBase>().pxor(dst.fp(), dst.fp());
            self.p().cast::<SharedMacroAssemblerBase>().psubd(dst.fp(), src.fp());
        }
    }

    #[inline]
    pub unsafe fn emit_i32x4_alltrue(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        emit_all_true_pcmpeqd(self.p(), dst, src, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i32x4_bitmask(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().movmskps(dst.gp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_shl(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpslld(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shli(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpslld(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shr_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsrad(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shri_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsrad(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shr_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsrld(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shri_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsrld(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_add(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpaddd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i32x4_sub(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpsubd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i32x4_mul(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmulld(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i32x4_min_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpminsd(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i32x4_min_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpminud(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i32x4_max_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaxsd(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i32x4_max_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaxud(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i32x4_dot_i16x8_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaddwd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i32x4_extadd_pairwise_i16x8_s(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().i32x4_ext_add_pairwise_i16x8_s(dst.fp(), src.fp(), SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_i32x4_extadd_pairwise_i16x8_u(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i32x4_ext_add_pairwise_i16x8_u(
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }
}

/// Helper function to check for register aliasing, AVX support, and moves
/// registers around before calling the actual macro-assembler function.
#[inline]
pub unsafe fn i32x4_ext_mul_helper(
    assm: Ptr<LiftoffAssembler>,
    dst: XMMRegister,
    src1: XMMRegister,
    src2: XMMRegister,
    low: bool,
    is_signed: bool,
) {
    // i32x4_ext_mul requires dst == src1 if AVX is not supported.
    if CpuFeatures::is_supported(CpuFeature::AVX) || dst.eq(src1.base) {
        assm.cast::<SharedMacroAssemblerBase>().i32x4_ext_mul(dst, src1, src2, SCRATCH_DOUBLE_REG, low, is_signed);
    } else if dst.ne(src2.base) {
        // dst != src1 && dst != src2
        assm.movaps(dst, src1);
        assm.cast::<SharedMacroAssemblerBase>().i32x4_ext_mul(dst, dst, src2, SCRATCH_DOUBLE_REG, low, is_signed);
    } else {
        // dst == src2
        // Extended multiplication is commutative,
        assm.movaps(dst, src2);
        assm.cast::<SharedMacroAssemblerBase>().i32x4_ext_mul(dst, dst, src1, SCRATCH_DOUBLE_REG, low, is_signed);
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i32x4_extmul_low_i16x8_s(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        i32x4_ext_mul_helper(
            self.p(),
            dst.fp(),
            src1.fp(),
            src2.fp(),
            /* low= */ true,
            /* is_signed= */ true,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_extmul_low_i16x8_u(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        i32x4_ext_mul_helper(
            self.p(),
            dst.fp(),
            src1.fp(),
            src2.fp(),
            /* low= */ true,
            /* is_signed= */ false,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_extmul_high_i16x8_s(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        i32x4_ext_mul_helper(
            self.p(),
            dst.fp(),
            src1.fp(),
            src2.fp(),
            /* low= */ false,
            /* is_signed= */ true,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_extmul_high_i16x8_u(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        i32x4_ext_mul_helper(
            self.p(),
            dst.fp(),
            src1.fp(),
            src2.fp(),
            /* low= */ false,
            /* is_signed= */ false,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_neg(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i64x2_neg(dst.fp(), src.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i64x2_alltrue(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        emit_all_true_pcmpeqq(self.p(), dst, src, optional_2::from_value(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i64x2_shl(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsllq(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i64x2_shli(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsllq(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i64x2_shr_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        self.p().cast::<MacroAssembler>().i64x2_shr_s_register(
            dst.fp(),
            lhs.fp(),
            rhs.gp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG2,
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_shri_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        self.p().cast::<MacroAssembler>().i64x2_shr_s(dst.fp(), lhs.fp(), (rhs & 0x3F) as u8, SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i64x2_shr_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsrlq(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i64x2_shri_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsrlq(self.p(), dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i64x2_add(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpaddq(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i64x2_sub(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpsubq(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i64x2_mul(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        if use_avx10_1() {
            self.p().cast::<MacroAssembler>().i64x2_mul(
                dst.fp(),
                lhs.fp(),
                rhs.fp(),
                RegisterBase::no_reg(),
                RegisterBase::no_reg(),
            );
        } else {
            let tmp1 =
                self.get_unused_register_reg_class(EMIT_I64X2_MUL_TMP_RC, LiftoffRegList::with_regs_2(dst, lhs, rhs));
            let tmp2 = self.get_unused_register_reg_class(
                EMIT_I64X2_MUL_TMP_RC,
                LiftoffRegList::with_regs_liftoff_register(dst, lhs, rhs, tmp1),
            );
            self.p().cast::<MacroAssembler>().i64x2_mul(dst.fp(), lhs.fp(), rhs.fp(), tmp1.fp(), tmp2.fp());
        }
    }
}

pub const EMIT_I64X2_MUL_TMP_RC: RegClass = RegClass::FpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i64x2_extmul_low_i32x4_s(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().i64x2_ext_mul(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
            /* low= */ true,
            /* is_signed= */ true,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_extmul_low_i32x4_u(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().i64x2_ext_mul(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
            /* low= */ true,
            /* is_signed= */ false,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_extmul_high_i32x4_s(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().i64x2_ext_mul(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
            /* low= */ false,
            /* is_signed= */ true,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_extmul_high_i32x4_u(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().i64x2_ext_mul(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
            /* low= */ false,
            /* is_signed= */ false,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_bitmask(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().movmskpd(dst.gp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i64x2_sconvert_i32x4_low(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().pmovsxdq(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i64x2_sconvert_i32x4_high(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i64x2_s_convert_i32x4_high(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i64x2_uconvert_i32x4_low(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().pmovzxdq(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i64x2_uconvert_i32x4_high(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i64x2_u_convert_i32x4_high(dst.fp(), src.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_f32x4_abs(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().absps(dst.fp(), src.fp(), SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_f32x4_neg(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().negps(dst.fp(), src.fp(), SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_f32x4_sqrt(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().sqrtps(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_f32x4_ceil(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().roundps(dst.fp(), src.fp(), RoundingMode::RoundUp);
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_floor(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().roundps(dst.fp(), src.fp(), RoundingMode::RoundDown);
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_trunc(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().roundps(dst.fp(), src.fp(), RoundingMode::RoundToZero);
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_nearest_int(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().roundps(dst.fp(), src.fp(), RoundingMode::RoundToNearest);
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_add(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Addition is not commutative in the presence of NaNs.
        emit_simd_non_commutative_bin_op_vaddps(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f32x4_sub(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vsubps(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f32x4_mul(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vmulps(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f32x4_div(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vdivps(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f32x4_min(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().f32x4_min(dst.fp(), lhs.fp(), rhs.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_f32x4_max(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().f32x4_max(dst.fp(), lhs.fp(), rhs.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_f32x4_pmin(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Due to the way minps works, pmin(a, b) = minps(b, a).
        emit_simd_non_commutative_bin_op_vminps(self.p(), dst, rhs, lhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f32x4_pmax(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Due to the way maxps works, pmax(a, b) = maxps(b, a).
        emit_simd_non_commutative_bin_op_vmaxps(self.p(), dst, rhs, lhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f32x4_relaxed_min(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vminps(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f32x4_relaxed_max(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vmaxps(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_abs(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().abspd(dst.fp(), src.fp(), SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_f64x2_neg(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().negpd(dst.fp(), src.fp(), SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_f64x2_sqrt(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().sqrtpd(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_f64x2_ceil(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().roundpd(dst.fp(), src.fp(), RoundingMode::RoundUp);
        true
    }

    #[inline]
    pub unsafe fn emit_f64x2_floor(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().roundpd(dst.fp(), src.fp(), RoundingMode::RoundDown);
        true
    }

    #[inline]
    pub unsafe fn emit_f64x2_trunc(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().roundpd(dst.fp(), src.fp(), RoundingMode::RoundToZero);
        true
    }

    #[inline]
    pub unsafe fn emit_f64x2_nearest_int(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::SSE4_1));
        self.p().cast::<SharedMacroAssemblerBase>().roundpd(dst.fp(), src.fp(), RoundingMode::RoundToNearest);
        true
    }

    #[inline]
    pub unsafe fn emit_f64x2_add(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vaddpd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_sub(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vsubpd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_mul(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vmulpd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_div(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vdivpd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_min(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().f64x2_min(dst.fp(), lhs.fp(), rhs.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_f64x2_max(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().f64x2_max(dst.fp(), lhs.fp(), rhs.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_f64x2_relaxed_min(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vminpd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_relaxed_max(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vmaxpd(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_pmin(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Due to the way minpd works, pmin(a, b) = minpd(b, a).
        emit_simd_non_commutative_bin_op_vminpd(self.p(), dst, rhs, lhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_pmax(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Due to the way maxpd works, pmax(a, b) = maxpd(b, a).
        emit_simd_non_commutative_bin_op_vmaxpd(self.p(), dst, rhs, lhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_f64x2_convert_low_i32x4_s(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().cvtdq2pd(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_f64x2_convert_low_i32x4_u(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().f64x2_convert_low_i32x4_u(dst.fp(), src.fp(), SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_f64x2_promote_low_f32x4(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().cvtps2pd(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_sconvert_f32x4(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().i32x4_s_convert_f32x4(
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_uconvert_f32x4(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().i32x4_trunc_f32x4_u(
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG2,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_sconvert_i32x4(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().cvtdq2ps(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_f32x4_uconvert_i32x4(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().pxor(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG); // Zeros.
        self.p().cast::<SharedMacroAssemblerBase>().pblendw(SCRATCH_DOUBLE_REG, src.fp(), 0x55); // Get lo 16 bits.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpsubd(dst.fp(), src.fp(), SCRATCH_DOUBLE_REG); // Get hi 16 bits.
        } else {
            if dst.fp().ne(src.fp().base) {
                self.movaps(dst.fp(), src.fp());
            }
            self.psubd(dst.fp(), SCRATCH_DOUBLE_REG);
        }
        self.p().cast::<SharedMacroAssemblerBase>().cvtdq2ps(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG); // Convert lo exactly.
        self.p().cast::<SharedMacroAssemblerBase>().psrld(dst.fp(), 1); // Divide by 2 to get in unsigned range.
        self.p().cast::<SharedMacroAssemblerBase>().cvtdq2ps(dst.fp(), dst.fp()); // Convert hi, exactly.
        self.p().cast::<SharedMacroAssemblerBase>().addps(dst.fp(), dst.fp()); // Double hi, exactly.
        self.p().cast::<SharedMacroAssemblerBase>().addps(dst.fp(), SCRATCH_DOUBLE_REG); // Add hi and lo, may round.
    }

    #[inline]
    pub unsafe fn emit_f32x4_demote_f64x2_zero(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().cvtpd2ps(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i8x16_sconvert_i16x8(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpacksswb(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_uconvert_i16x8(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpackuswb(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_sconvert_i32x4(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpackssdw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_uconvert_i32x4(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpackusdw(self.p(), dst, lhs, rhs, optional_2::from_value(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i16x8_sconvert_i8x16_low(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().pmovsxbw(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i16x8_sconvert_i8x16_high(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i16x8_s_convert_i8x16_high(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i16x8_uconvert_i8x16_low(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().pmovzxbw(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i16x8_uconvert_i8x16_high(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i16x8_u_convert_i8x16_high(dst.fp(), src.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i32x4_sconvert_i16x8_low(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().pmovsxwd(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_sconvert_i16x8_high(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i32x4_s_convert_i16x8_high(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_uconvert_i16x8_low(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().pmovzxwd(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_uconvert_i16x8_high(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().i32x4_u_convert_i16x8_high(dst.fp(), src.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i32x4_trunc_sat_f64x2_s_zero(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().i32x4_trunc_sat_f64x2_s_zero(
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_trunc_sat_f64x2_u_zero(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssembler>().i32x4_trunc_sat_f64x2_u_zero(
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_s128_and_not(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vandnps(self.p(), dst, rhs, lhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_rounding_average_u(
        &self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_commutative_bin_op_vpavgb(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_rounding_average_u(
        &self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_commutative_bin_op_vpavgw(self.p(), dst, lhs, rhs, optional_2::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_abs(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().pabsb(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i16x8_abs(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().pabsw(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_abs(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<SharedMacroAssemblerBase>().pabsd(dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i64x2_abs(&self, dst: LiftoffRegister, src: LiftoffRegister) {
        self.p().cast::<MacroAssembler>().i64x2_abs(dst.fp(), src.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i8x16_extract_lane_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8) {
        self.p().cast::<SharedMacroAssemblerBase>().pextrb(dst.gp(), lhs.fp(), imm_lane_idx);
        self.movsxbl(dst.gp(), dst.gp());
    }

    #[inline]
    pub unsafe fn emit_i8x16_extract_lane_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8) {
        self.p().cast::<SharedMacroAssemblerBase>().pextrb(dst.gp(), lhs.fp(), imm_lane_idx);
    }

    #[inline]
    pub unsafe fn emit_i16x8_extract_lane_s(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8) {
        self.p().cast::<SharedMacroAssemblerBase>().pextrw(dst.gp(), lhs.fp(), imm_lane_idx);
        self.movsxwl(dst.gp(), dst.gp());
    }

    #[inline]
    pub unsafe fn emit_i16x8_extract_lane_u(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8) {
        self.p().cast::<SharedMacroAssemblerBase>().pextrw(dst.gp(), lhs.fp(), imm_lane_idx);
    }

    #[inline]
    pub unsafe fn emit_i32x4_extract_lane(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8) {
        self.p().cast::<SharedMacroAssembler>().pextrd(dst.gp(), lhs.fp(), imm_lane_idx);
    }

    #[inline]
    pub unsafe fn emit_i64x2_extract_lane(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8) {
        self.p().cast::<MacroAssembler>().pextrq(dst.gp(), lhs.fp(), imm_lane_idx as i8);
    }

    #[inline]
    pub unsafe fn emit_f32x4_extract_lane(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8) {
        self.p().cast::<SharedMacroAssemblerBase>().f32x4_extract_lane(dst.fp(), lhs.fp(), imm_lane_idx);
    }

    #[inline]
    pub unsafe fn emit_f64x2_extract_lane(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8) {
        self.p().cast::<SharedMacroAssemblerBase>().f64x2_extract_lane(dst.fp(), lhs.fp(), imm_lane_idx);
    }

    #[inline]
    pub unsafe fn emit_i8x16_replace_lane(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpinsrb(dst.fp(), src1.fp(), src2.gp(), imm_lane_idx);
        } else {
            if dst.fp().ne(src1.fp().base) {
                self.movaps(dst.fp(), src1.fp());
            }
            self.pinsrb(dst.fp(), src2.gp(), imm_lane_idx);
        }
    }

    #[inline]
    pub unsafe fn emit_i16x8_replace_lane(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpinsrw(dst.fp(), src1.fp(), src2.gp(), imm_lane_idx);
        } else {
            if dst.fp().ne(src1.fp().base) {
                self.movaps(dst.fp(), src1.fp());
            }
            self.pinsrw(dst.fp(), src2.gp(), imm_lane_idx);
        }
    }

    #[inline]
    pub unsafe fn emit_i32x4_replace_lane(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpinsrd(dst.fp(), src1.fp(), src2.gp(), imm_lane_idx);
        } else {
            if dst.fp().ne(src1.fp().base) {
                self.movaps(dst.fp(), src1.fp());
            }
            self.pinsrd(dst.fp(), src2.gp(), imm_lane_idx);
        }
    }

    #[inline]
    pub unsafe fn emit_i64x2_replace_lane(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vpinsrq(dst.fp(), src1.fp(), src2.gp(), imm_lane_idx);
        } else {
            if dst.fp().ne(src1.fp().base) {
                self.movaps(dst.fp(), src1.fp());
            }
            self.pinsrq(dst.fp(), src2.gp(), imm_lane_idx);
        }
    }

    #[inline]
    pub unsafe fn emit_f32x4_replace_lane(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.vinsertps(dst.fp(), src1.fp(), src2.fp(), (imm_lane_idx << 4) & 0x30);
        } else {
            if dst.fp().ne(src1.fp().base) {
                self.movaps(dst.fp(), src1.fp());
            }
            self.insertps(dst.fp(), src2.fp(), (imm_lane_idx << 4) & 0x30);
        }
    }

    #[inline]
    pub unsafe fn emit_f64x2_replace_lane(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().f64x2_replace_lane(dst.fp(), src1.fp(), src2.fp(), imm_lane_idx);
    }

    #[inline]
    pub unsafe fn emit_f32x4_qfma(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().f32x4_qfma(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            src3.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_qfms(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().f32x4_qfms(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            src3.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_qfma(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().f64x2_qfma(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            src3.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_qfms(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) {
        self.p().cast::<SharedMacroAssemblerBase>().f64x2_qfms(
            dst.fp(),
            src1.fp(),
            src2.fp(),
            src3.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f16x8_splat(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        self.p().cast::<MacroAssembler>().f16x8_splat(dst.fp(), src.fp());
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_extract_lane(&self, dst: LiftoffRegister, lhs: LiftoffRegister, imm_lane_idx: u8) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        self.p().cast::<SharedMacroAssemblerBase>().pextrw(SCRATCH_REGISTER, lhs.fp(), imm_lane_idx);
        self.vmovd(dst.fp(), SCRATCH_REGISTER);
        self.vcvtph2ps(dst.fp(), dst.fp());
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_replace_lane(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        self.vcvtps2ph_xmm_register(SCRATCH_DOUBLE_REG, src2.fp(), 0);
        self.vmovd_register(SCRATCH_REGISTER, SCRATCH_DOUBLE_REG);
        self.vpinsrw(dst.fp(), src1.fp(), SCRATCH_REGISTER, imm_lane_idx);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_abs(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        self.p().cast::<SharedMacroAssembler>().absph(dst.fp(), src.fp(), SCRATCH_REGISTER);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_neg(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        self.p().cast::<SharedMacroAssembler>().negph(dst.fp(), src.fp(), SCRATCH_REGISTER);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_sqrt(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if use_avx10_1() {
            self.vsqrtph(dst.fp(), src.fp());
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().code() as i32);
        self.vcvtph2ps_ymm_register(ydst, src.fp());
        self.vsqrtps_ymm_register(ydst, ydst);
        self.vcvtps2ph(dst.fp(), ydst, 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_ceil(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if use_avx10_1() {
            self.vrndscaleph(dst.fp(), src.fp(), RoundingMode::RoundUp);
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().code() as i32);
        self.vcvtph2ps_ymm_register(ydst, src.fp());
        self.vroundps_ymm_register(ydst, ydst, RoundingMode::RoundUp);
        self.vcvtps2ph(dst.fp(), ydst, 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_floor(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if use_avx10_1() {
            self.vrndscaleph(dst.fp(), src.fp(), RoundingMode::RoundDown);
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().code() as i32);
        self.vcvtph2ps_ymm_register(ydst, src.fp());
        self.vroundps_ymm_register(ydst, ydst, RoundingMode::RoundDown);
        self.vcvtps2ph(dst.fp(), ydst, 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_trunc(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if use_avx10_1() {
            self.vrndscaleph(dst.fp(), src.fp(), RoundingMode::RoundToZero);
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().code() as i32);
        self.vcvtph2ps_ymm_register(ydst, src.fp());
        self.vroundps_ymm_register(ydst, ydst, RoundingMode::RoundToZero);
        self.vcvtps2ph(dst.fp(), ydst, 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_nearest_int(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if use_avx10_1() {
            self.vrndscaleph(dst.fp(), src.fp(), RoundingMode::RoundToNearest);
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().code() as i32);
        self.vcvtph2ps_ymm_register(ydst, src.fp());
        self.vroundps_ymm_register(ydst, ydst, RoundingMode::RoundToNearest);
        self.vcvtps2ph(dst.fp(), ydst, 0);
        true
    }
}

pub unsafe fn f16x8_cmp_op_via_f32_vcmpeqps(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) {
        return false;
    }
    let ydst = YMMRegister::from_code(dst.fp().code() as i32);
    assm.vcvtph2ps_ymm_register(SCRATCH_SIMD256_REG, rhs.fp());
    assm.vcvtph2ps_ymm_register(ydst, lhs.fp());
    assm.vcmpeqps_ymm_register(ydst, ydst, SCRATCH_SIMD256_REG);
    assm.vextractf128(SCRATCH_DOUBLE_REG, ydst, 1);
    assm.vpackssdw(dst.fp(), dst.fp(), SCRATCH_DOUBLE_REG);
    true
}

pub unsafe fn f16x8_cmp_op_via_f32_vcmpleps(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) {
        return false;
    }
    let ydst = YMMRegister::from_code(dst.fp().code() as i32);
    assm.vcvtph2ps_ymm_register(SCRATCH_SIMD256_REG, rhs.fp());
    assm.vcvtph2ps_ymm_register(ydst, lhs.fp());
    assm.vcmpleps_ymm_register(ydst, ydst, SCRATCH_SIMD256_REG);
    assm.vextractf128(SCRATCH_DOUBLE_REG, ydst, 1);
    assm.vpackssdw(dst.fp(), dst.fp(), SCRATCH_DOUBLE_REG);
    true
}

pub unsafe fn f16x8_cmp_op_via_f32_vcmpltps(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) {
        return false;
    }
    let ydst = YMMRegister::from_code(dst.fp().code() as i32);
    assm.vcvtph2ps_ymm_register(SCRATCH_SIMD256_REG, rhs.fp());
    assm.vcvtph2ps_ymm_register(ydst, lhs.fp());
    assm.vcmpltps_ymm_register(ydst, ydst, SCRATCH_SIMD256_REG);
    assm.vextractf128(SCRATCH_DOUBLE_REG, ydst, 1);
    assm.vpackssdw(dst.fp(), dst.fp(), SCRATCH_DOUBLE_REG);
    true
}

pub unsafe fn f16x8_cmp_op_via_f32_vcmpneqps(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) {
        return false;
    }
    let ydst = YMMRegister::from_code(dst.fp().code() as i32);
    assm.vcvtph2ps_ymm_register(SCRATCH_SIMD256_REG, rhs.fp());
    assm.vcvtph2ps_ymm_register(ydst, lhs.fp());
    assm.vcmpneqps_ymm_register(ydst, ydst, SCRATCH_SIMD256_REG);
    assm.vextractf128(SCRATCH_DOUBLE_REG, ydst, 1);
    assm.vpackssdw(dst.fp(), dst.fp(), SCRATCH_DOUBLE_REG);
    true
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_eq(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) -> bool {
        f16x8_cmp_op_via_f32_vcmpeqps(self.p(), dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_ne(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) -> bool {
        f16x8_cmp_op_via_f32_vcmpneqps(self.p(), dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_lt(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) -> bool {
        f16x8_cmp_op_via_f32_vcmpltps(self.p(), dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_le(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) -> bool {
        f16x8_cmp_op_via_f32_vcmpleps(self.p(), dst, lhs, rhs)
    }
}

pub unsafe fn f16x8_bin_op_via_f32_vaddps(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
        return false;
    }
    let tmp = assm.get_unused_register_reg_class(RES_RC, LiftoffRegList::with_regs_2(dst, lhs, rhs));
    let ytmp = YMMRegister::from_code(tmp.fp().code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    assm.vcvtph2ps_ymm_register(ytmp, lhs.fp());
    assm.vcvtph2ps_ymm_register(SCRATCH_SIMD256_REG, rhs.fp());
    assm.vaddps_ymm_register(ydst, ytmp, SCRATCH_SIMD256_REG);
    assm.vcvtps2ph(dst.fp(), ydst, 0);
    true
}

pub unsafe fn f16x8_bin_op_via_f32_vdivps(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
        return false;
    }
    let tmp = assm.get_unused_register_reg_class(RES_RC, LiftoffRegList::with_regs_2(dst, lhs, rhs));
    let ytmp = YMMRegister::from_code(tmp.fp().code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    assm.vcvtph2ps_ymm_register(ytmp, lhs.fp());
    assm.vcvtph2ps_ymm_register(SCRATCH_SIMD256_REG, rhs.fp());
    assm.vdivps_ymm_register(ydst, ytmp, SCRATCH_SIMD256_REG);
    assm.vcvtps2ph(dst.fp(), ydst, 0);
    true
}

pub unsafe fn f16x8_bin_op_via_f32_vmaxps(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
        return false;
    }
    let tmp = assm.get_unused_register_reg_class(RES_RC, LiftoffRegList::with_regs_2(dst, lhs, rhs));
    let ytmp = YMMRegister::from_code(tmp.fp().code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    assm.vcvtph2ps_ymm_register(ytmp, lhs.fp());
    assm.vcvtph2ps_ymm_register(SCRATCH_SIMD256_REG, rhs.fp());
    assm.vmaxps_ymm_register(ydst, ytmp, SCRATCH_SIMD256_REG);
    assm.vcvtps2ph(dst.fp(), ydst, 0);
    true
}

pub unsafe fn f16x8_bin_op_via_f32_vminps(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
        return false;
    }
    let tmp = assm.get_unused_register_reg_class(RES_RC, LiftoffRegList::with_regs_2(dst, lhs, rhs));
    let ytmp = YMMRegister::from_code(tmp.fp().code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    assm.vcvtph2ps_ymm_register(ytmp, lhs.fp());
    assm.vcvtph2ps_ymm_register(SCRATCH_SIMD256_REG, rhs.fp());
    assm.vminps_ymm_register(ydst, ytmp, SCRATCH_SIMD256_REG);
    assm.vcvtps2ph(dst.fp(), ydst, 0);
    true
}

pub unsafe fn f16x8_bin_op_via_f32_vmulps(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
        return false;
    }
    let tmp = assm.get_unused_register_reg_class(RES_RC, LiftoffRegList::with_regs_2(dst, lhs, rhs));
    let ytmp = YMMRegister::from_code(tmp.fp().code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    assm.vcvtph2ps_ymm_register(ytmp, lhs.fp());
    assm.vcvtph2ps_ymm_register(SCRATCH_SIMD256_REG, rhs.fp());
    assm.vmulps_ymm_register(ydst, ytmp, SCRATCH_SIMD256_REG);
    assm.vcvtps2ph(dst.fp(), ydst, 0);
    true
}

pub unsafe fn f16x8_bin_op_via_f32_vsubps(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
        return false;
    }
    let tmp = assm.get_unused_register_reg_class(RES_RC, LiftoffRegList::with_regs_2(dst, lhs, rhs));
    let ytmp = YMMRegister::from_code(tmp.fp().code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    assm.vcvtph2ps_ymm_register(ytmp, lhs.fp());
    assm.vcvtph2ps_ymm_register(SCRATCH_SIMD256_REG, rhs.fp());
    assm.vsubps_ymm_register(ydst, ytmp, SCRATCH_SIMD256_REG);
    assm.vcvtps2ph(dst.fp(), ydst, 0);
    true
}

pub const RES_RC: RegClass = RegClass::FpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_add(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) -> bool {
        if use_avx10_1() {
            self.vaddph(dst.fp(), lhs.fp(), rhs.fp());
            return true;
        }
        f16x8_bin_op_via_f32_vaddps(self.p(), dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_sub(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) -> bool {
        if use_avx10_1() {
            self.vsubph(dst.fp(), lhs.fp(), rhs.fp());
            return true;
        }
        f16x8_bin_op_via_f32_vsubps(self.p(), dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_mul(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) -> bool {
        if use_avx10_1() {
            self.vmulph(dst.fp(), lhs.fp(), rhs.fp());
            return true;
        }
        f16x8_bin_op_via_f32_vmulps(self.p(), dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_div(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) -> bool {
        if use_avx10_1() {
            self.vdivph(dst.fp(), lhs.fp(), rhs.fp());
            return true;
        }
        f16x8_bin_op_via_f32_vdivps(self.p(), dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_min(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) -> bool {
        if !use_avx10_1() && !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        let tmp = self.get_unused_register_reg_class(EMIT_F16X8_MIN_RES_RC, LiftoffRegList::with_regs_2(dst, lhs, rhs));
        let ytmp = YMMRegister::from_code(tmp.fp().code() as i32);
        let ydst = YMMRegister::from_code(dst.fp().code() as i32);
        self.p().cast::<MacroAssembler>().f16x8_min(ydst, lhs.fp(), rhs.fp(), SCRATCH_SIMD256_REG, ytmp);
        true
    }
}

pub const EMIT_F16X8_MIN_RES_RC: RegClass = RegClass::FpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_max(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) -> bool {
        if !use_avx10_1() && !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        let tmp = self.get_unused_register_reg_class(EMIT_F16X8_MAX_RES_RC, LiftoffRegList::with_regs_2(dst, lhs, rhs));
        let ytmp = YMMRegister::from_code(tmp.fp().code() as i32);
        let ydst = YMMRegister::from_code(dst.fp().code() as i32);
        self.p().cast::<MacroAssembler>().f16x8_max(ydst, lhs.fp(), rhs.fp(), SCRATCH_SIMD256_REG, ytmp);
        true
    }
}

pub const EMIT_F16X8_MAX_RES_RC: RegClass = RegClass::FpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_pmin(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) -> bool {
        if use_avx10_1() {
            self.vminph(dst.fp(), rhs.fp(), lhs.fp());
            return true;
        }
        // Due to the way minps works, pmin(a, b) = minps(b, a).
        f16x8_bin_op_via_f32_vminps(self.p(), dst, rhs, lhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_pmax(&self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) -> bool {
        if use_avx10_1() {
            self.vmaxph(dst.fp(), rhs.fp(), lhs.fp());
            return true;
        }
        // Due to the way maxps works, pmax(a, b) = maxps(b, a).
        f16x8_bin_op_via_f32_vmaxps(self.p(), dst, rhs, lhs)
    }

    #[inline]
    pub unsafe fn emit_i16x8_sconvert_f16x8(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().code() as i32);
        self.p().cast::<MacroAssembler>().i16x8_s_convert_f16x8(ydst, src.fp(), SCRATCH_SIMD256_REG, SCRATCH_REGISTER);
        true
    }

    #[inline]
    pub unsafe fn emit_i16x8_uconvert_f16x8(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().code() as i32);
        self.p().cast::<MacroAssembler>().i16x8_trunc_f16x8_u(ydst, src.fp(), SCRATCH_SIMD256_REG);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_sconvert_i16x8(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        self.p().cast::<MacroAssembler>().f16x8_s_convert_i16x8(dst.fp(), src.fp(), SCRATCH_SIMD256_REG);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_uconvert_i16x8(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        self.p().cast::<MacroAssembler>().f16x8_u_convert_i16x8(dst.fp(), src.fp(), SCRATCH_SIMD256_REG);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_demote_f32x4_zero(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        self.vcvtps2ph_xmm_register(dst.fp(), src.fp(), 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_demote_f64x2_zero(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        let tmp = self.get_unused_register_reg_class(RegClass::GpReg, LiftoffRegList::new());
        let ftmp = self.get_unused_register_reg_class(RegClass::FpReg, LiftoffRegList::with_regs_3(dst, src));
        let ftmp2 = self.get_unused_register_reg_class(RegClass::FpReg, LiftoffRegList::with_regs_2(dst, src, ftmp));
        self.p().cast::<SharedMacroAssemblerBase>().f64x2_extract_lane(ftmp.fp(), src.fp(), 1);
        self.p().cast::<MacroAssembler>().cvtpd2ph(ftmp2.fp(), ftmp.fp(), tmp.gp());
        // Cvtpd2ph requires dst and src to not overlap.
        if dst.eq(src) {
            self.move_xmm_register(ftmp.fp(), src.fp(), ValueKind::F64);
            self.p().cast::<MacroAssembler>().cvtpd2ph(dst.fp(), ftmp.fp(), tmp.gp());
        } else {
            self.p().cast::<MacroAssembler>().cvtpd2ph(dst.fp(), src.fp(), tmp.gp());
        }
        self.vmovd_register(tmp.gp(), ftmp2.fp());
        self.vpinsrw(dst.fp(), dst.fp(), tmp.gp(), 1);
        // Set ftmp to 0.
        self.pxor(ftmp.fp(), ftmp.fp());
        // Reset all unaffected lanes.
        self.p().cast::<SharedMacroAssemblerBase>().f64x2_replace_lane(dst.fp(), dst.fp(), ftmp.fp(), 1);
        self.vinsertps(dst.fp(), dst.fp(), ftmp.fp(), (1 << 4) & 0x30);
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_promote_low_f16x8(&self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        self.vcvtph2ps(dst.fp(), src.fp());
        true
    }
}

pub unsafe fn f16x8_fma_native_vfmadd213ph(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    src1: LiftoffRegister,
    src2: LiftoffRegister,
    src3: LiftoffRegister,
) {
    if dst.eq(src1) {
        assm.vfmadd213ph(dst.fp(), src2.fp(), src3.fp());
    } else if dst.eq(src2) {
        assm.vfmadd213ph(dst.fp(), src1.fp(), src3.fp());
    } else {
        let result: XMMRegister = if dst.eq(src3) { SCRATCH_DOUBLE_REG } else { dst.fp() };
        assm.cast::<SharedMacroAssemblerBase>().movdqa(result, src1.fp());
        assm.vfmadd213ph(result, src2.fp(), src3.fp());
        if result.ne(dst.fp().base) {
            assm.cast::<SharedMacroAssemblerBase>().movdqa(dst.fp(), result);
        }
    }
}

pub unsafe fn f16x8_fma_native_vfnmadd213ph(
    assm: Ptr<LiftoffAssembler>,
    dst: LiftoffRegister,
    src1: LiftoffRegister,
    src2: LiftoffRegister,
    src3: LiftoffRegister,
) {
    if dst.eq(src1) {
        assm.vfnmadd213ph(dst.fp(), src2.fp(), src3.fp());
    } else if dst.eq(src2) {
        assm.vfnmadd213ph(dst.fp(), src1.fp(), src3.fp());
    } else {
        let result: XMMRegister = if dst.eq(src3) { SCRATCH_DOUBLE_REG } else { dst.fp() };
        assm.cast::<SharedMacroAssemblerBase>().movdqa(result, src1.fp());
        assm.vfnmadd213ph(result, src2.fp(), src3.fp());
        if result.ne(dst.fp().base) {
            assm.cast::<SharedMacroAssemblerBase>().movdqa(dst.fp(), result);
        }
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_qfma(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) -> bool {
        if use_avx10_1() {
            f16x8_fma_native_vfmadd213ph(self.p(), dst, src1, src2, src3);
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().code() as i32);
        let tmp = YMMRegister::from_code(SCRATCH_DOUBLE_REG.code() as i32);
        let tmp2 = YMMRegister::from_code(SCRATCH_DOUBLE_REG2.code() as i32);
        self.p().cast::<MacroAssembler>().f16x8_qfma(ydst, src1.fp(), src2.fp(), src3.fp(), tmp, tmp2);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_qfms(
        &self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) -> bool {
        if use_avx10_1() {
            f16x8_fma_native_vfnmadd213ph(self.p(), dst, src1, src2, src3);
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().code() as i32);
        let tmp = YMMRegister::from_code(SCRATCH_DOUBLE_REG.code() as i32);
        let tmp2 = YMMRegister::from_code(SCRATCH_DOUBLE_REG2.code() as i32);
        self.p().cast::<MacroAssembler>().f16x8_qfms(ydst, src1.fp(), src2.fp(), src3.fp(), tmp, tmp2);
        true
    }

    #[inline]
    pub unsafe fn supports_f16_mem_access(&self) -> bool { CpuFeatures::is_supported(CpuFeature::F16C) }

    #[inline]
    pub unsafe fn set_trap_on_oob_mem64(&self, index: Register, max_index: usize, trap_label: Ptr<Label>) {
        if is_uint31(max_index) {
            self.cmpq::<Register, Immediate>(index, Immediate::new(max_index as i32));
        } else {
            self.movq::<Register, Immediate64>(SCRATCH_REGISTER, Immediate64::new(max_index as isize));
            self.cmpq::<Register, Register>(index, SCRATCH_REGISTER);
        }
        self.j(Condition::AboveEqual, trap_label, LabelDistance::Far);
    }

    /// Increment a code coverage counter. Counters are per-NativeModule, not
    /// per-Isolate, and this operation is not atomic, therefore it is possible to
    /// have races.
    #[inline]
    pub unsafe fn emit_inc_i32_at(&self, address: usize) {
        let counter_addr = SCRATCH_REGISTER;
        self.movq::<Register, Immediate64>(counter_addr, Immediate64::new(address as isize));
        self.incl::<Operand>({
            rt::local!(v = Operand::construct(counter_addr, 0));
            *v
        });
    }

    #[inline]
    pub unsafe fn stack_check(&self, ool_code: Ptr<Label>) {
        self.cmpq::<Register, Operand>(
            RSP,
            self.p().cast::<MacroAssembler>().stack_limit_as_operand(StackLimitKind::InterruptStackLimit),
        );
        self.j(Condition::BelowEqual, ool_code, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn push_registers(&self, regs: LiftoffRegList) {
        let gp_regs = regs.bitand(GP_CACHE_REG_LIST);
        while !gp_regs.is_empty() {
            let reg = gp_regs.get_first_reg_set();
            self.pushq(reg.gp());
            gp_regs.clear(reg);
        }
        let fp_regs = regs.bitand(FP_CACHE_REG_LIST);
        let num_fp_regs = fp_regs.get_num_regs_set();
        if num_fp_regs != 0 {
            self.p().cast::<MacroAssembler>().allocate_stack_space_i32((num_fp_regs as i32).wrapping_mul(SIMD128_SIZE));
            let mut offset: u32 = 0;
            while !fp_regs.is_empty() {
                let reg = fp_regs.get_first_reg_set();
                self.p().cast::<SharedMacroAssemblerBase>().movdqu::<Operand, _>(
                    {
                        rt::local!(v = Operand::construct(RSP, offset as i32));
                        *v
                    },
                    reg.fp(),
                );
                fp_regs.clear(reg);
                offset = offset.wrapping_add(SIMD128_SIZE as u32);
            }
            rt::dcheck!(offset == num_fp_regs.wrapping_mul(SIMD128_SIZE as u32));
        }
    }

    #[inline]
    pub unsafe fn pop_registers(&self, regs: LiftoffRegList) {
        let fp_regs = regs.bitand(FP_CACHE_REG_LIST);
        let mut fp_offset: u32 = 0;
        while !fp_regs.is_empty() {
            let reg = fp_regs.get_first_reg_set();
            self.p().cast::<SharedMacroAssemblerBase>().movdqu::<_, Operand>(reg.fp(), {
                rt::local!(v = Operand::construct(RSP, fp_offset as i32));
                *v
            });
            fp_regs.clear(reg);
            fp_offset = fp_offset.wrapping_add(SIMD128_SIZE as u32);
        }
        if fp_offset != 0 {
            self.addq::<Register, Immediate>(RSP, Immediate::new(fp_offset as i32));
        }
        let gp_regs = regs.bitand(GP_CACHE_REG_LIST);
        let pad_gp = false;
        while !gp_regs.is_empty() {
            let reg = gp_regs.get_last_reg_set();
            self.popq(reg.gp());
            gp_regs.clear(reg);
        }
        if pad_gp {
            self.addq::<Register, Immediate>(RSP, Immediate::new(SYSTEM_POINTER_SIZE));
        }
    }

    #[inline]
    pub unsafe fn record_spills_in_safepoint(
        &self,
        safepoint: Ptr<SafepointTableBuilderSafepoint>,
        all_spills: LiftoffRegList,
        ref_spills: LiftoffRegList,
        mut spill_offset: i32,
    ) {
        let fp_spills = all_spills.bitand(FP_CACHE_REG_LIST);
        let mut spill_space_size = (fp_spills.get_num_regs_set() as i32).wrapping_mul(SIMD128_SIZE);
        let gp_spills = all_spills.bitand(GP_CACHE_REG_LIST);
        while !gp_spills.is_empty() {
            let reg = gp_spills.get_first_reg_set();
            if ref_spills.has(reg) {
                safepoint.define_tagged_stack_slot(spill_offset);
            }
            gp_spills.clear(reg);
            spill_offset = spill_offset.wrapping_add(1);
            spill_space_size = spill_space_size.wrapping_add(SYSTEM_POINTER_SIZE);
        }
        // Record the number of additional spill slots.
        self.record_ool_spill_space_size(spill_space_size);
    }

    #[inline]
    pub unsafe fn drop_stack_slots_and_ret(&self, mut num_stack_slots: u32) {
        // Like arm64's DropSlots, also drop the caller's padding slot (if any).
        num_stack_slots = add_argument_padding_slots(num_stack_slots as i32) as u32;
        rt::dcheck!(num_stack_slots < ((1 << 16) / SYSTEM_POINTER_SIZE) as u32); // 16 bit immediate
        self.ret((num_stack_slots as i32).wrapping_mul(SYSTEM_POINTER_SIZE));
    }

    /// Execute a C call. Arguments are pushed to the stack and a pointer to this
    /// region is passed to the C function. If {out_argument_kind != kVoid},
    /// this is the return value of the C function, stored in {rets[0]}. Further
    /// outputs (specified in {sig->returns()}) are read from the buffer and stored
    /// in the remaining {rets} registers.
    #[inline]
    pub unsafe fn call_c_with_stack_buffer(
        &self,
        args: initializer_list<LiftoffVarState>,
        rets: Ptr<LiftoffRegister>,
        return_kind: ValueKind,
        out_argument_kind: ValueKind,
        stack_bytes: i32,
        ext_ref: ExternalReference,
    ) {
        self.p().cast::<MacroAssembler>().allocate_stack_space_i32(stack_bytes);
        let mut arg_offset: i32 = 0;
        for arg in rt::each(args.begin(), args.end()) {
            rt::local!(dst = Operand::construct(RSP, arg_offset));
            store_to_memory(self.p(), *dst, *arg);
            arg_offset = arg_offset.wrapping_add(value_kind_size(arg.kind()));
        }
        rt::dcheck!(arg_offset <= stack_bytes);
        // Pass a pointer to the buffer with the arguments to the C function.
        self.movq::<Register, Register>(C_ARG_REGS.p()[0], RSP);
        let num_c_call_args: i32 = 1;
        // Now call the C function.
        self.p().cast::<MacroAssembler>().prepare_call_c_function(num_c_call_args);
        self.p().cast::<MacroAssembler>().call_c_function(
            ext_ref,
            num_c_call_args,
            SetIsolateDataSlots::Yes,
            Ptr::null(),
        );
        // Move return value to the right register.
        let mut next_result_reg = rets;
        if !matches!(return_kind, ValueKind::Void) {
            let return_reg = RAX;
            if return_reg.ne(next_result_reg.gp().base) {
                self.move_liftoff_register(*next_result_reg, LiftoffRegister::new(return_reg), return_kind);
            }
            next_result_reg = next_result_reg.add(1);
        }
        // Load potential output value from the buffer on the stack.
        if !matches!(out_argument_kind, ValueKind::Void) {
            load_from_stack(
                self.p(),
                *next_result_reg,
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                out_argument_kind,
            );
        }
        self.addq::<Register, Immediate>(RSP, Immediate::new(stack_bytes));
    }

    /// Execute a C call with arguments passed according to the C calling
    /// conventions.
    #[inline]
    pub unsafe fn call_c(&self, args: initializer_list<LiftoffVarState>, ext_ref: ExternalReference) {
        // First, prepare the stack for the C call.
        let num_args = args.size() as i32;
        self.p().cast::<MacroAssembler>().prepare_call_c_function(num_args);
        // Then execute the parallel register move and also move values to parameter
        // stack slots.
        let mut reg_args: i32 = 0;
        let mut stack_args: i32 = 0;
        rt::object!(parallel_move = ParallelMove::construct(self.p()));
        for arg in rt::each(args.begin(), args.end()) {
            if reg_args < rt::len(C_ARG_REGS.p()) as i32 {
                parallel_move.load_into_register(
                    LiftoffRegister::new(*C_ARG_REGS.p().cast::<Register>().offset(reg_args as isize)),
                    *arg,
                );
                reg_args += 1;
            } else {
                rt::local!(dst = Operand::construct(RSP, stack_args.wrapping_mul(SYSTEM_POINTER_SIZE)));
                store_to_memory(self.p(), *dst, *arg);
                stack_args = stack_args.wrapping_add(1);
            }
        }
        parallel_move.execute();
        // Now call the C function.
        self.p().cast::<MacroAssembler>().call_c_function(ext_ref, num_args, SetIsolateDataSlots::Yes, Ptr::null());
    }

    #[inline]
    pub unsafe fn call_native_wasm_code(&self, addr: usize) { self.near_call(addr as isize, RelocInfoMode::WASM_CALL); }

    #[inline]
    pub unsafe fn tail_call_native_wasm_code(&self, addr: usize) {
        self.near_jmp(addr as isize, RelocInfoMode::WASM_CALL);
    }

    #[inline]
    pub unsafe fn call_indirect(&self, call_descriptor: Ptr<CallDescriptor>, target: Register) {
        // DCHECK(target.is_valid());
        self.p().cast::<MacroAssembler>().call_wasm_code_pointer(
            target,
            call_descriptor.signature_hash(),
            CallJumpMode::Call,
        );
    }

    #[inline]
    pub unsafe fn tail_call_indirect(&self, call_descriptor: Ptr<CallDescriptor>, target: Register) {
        // DCHECK(target.is_valid());
        self.p().cast::<MacroAssembler>().call_wasm_code_pointer(
            target,
            call_descriptor.signature_hash(),
            CallJumpMode::TailCall,
        );
    }

    #[inline]
    pub unsafe fn call_builtin(&self, builtin: Builtin) {
        if builtin != builtin::WasmLiftoffFrameSetup {
            // {kWasmLiftoffFrameSetup} is called at function entry before {rbp} is
            // pushed, while {rsp} still points to the caller's return address
            // ({rsp % 16 == 8}).
        }
        // A direct call to a builtin. Just encode the builtin index. This will be
        // patched at relocation.
        self.near_call(builtin as isize, RelocInfoMode::WASM_STUB_CALL);
    }

    /// Reserve space in the current frame, store address to space in {addr}.
    #[inline]
    pub unsafe fn allocate_stack_slot(&self, addr: Register, size: u32) {
        self.p().cast::<MacroAssembler>().allocate_stack_space_i32(size as i32);
        self.movq::<Register, Register>(addr, RSP);
    }

    #[inline]
    pub unsafe fn deallocate_stack_slot(&self, size: u32) {
        self.addq::<Register, Immediate>(RSP, Immediate::new(size as i32));
    }

    /// Instrumentation for shadow-stack-compatible OSR on x64.
    #[inline]
    pub unsafe fn maybe_osr(&self) {
        self.cmpq::<Operand, Immediate>(*OSR_TARGET_SLOT.p(), Immediate::new(0));
        self.j_usize(Condition::NotEqual, builtin::WasmOnStackReplace as usize, RelocInfoMode::WASM_STUB_CALL);
    }

    #[inline]
    pub unsafe fn assert_osr_empty(&self) {
        if FlagValues::DEBUG_CODE.to_value() {
            self.cmpq::<Operand, Immediate>(*OSR_TARGET_SLOT.p(), Immediate::new(0));
            self.p().cast::<MacroAssembler>().check(Condition::Equal, AbortReason::OSREmptyCheckFailed);
        }
    }
}

impl LiftoffStackSlots {
    #[inline]
    pub unsafe fn construct_i32(&self, param_slots: i32) {
        // DCHECK_LT(0, slots.size());
        self.sort_in_push_order();
        // With V8_X64_16BYTE_STACK_ALIGNMENT, the outgoing argument area must be an
        // even number of slots so that rsp is still 16-byte aligned at the call.
        // Like arm64 (which claims round_up(param_slots, 2)), the padding slot sits
        // at the HIGHEST address, above the last stack parameter, so the parameters'
        // offsets from rsp are unchanged:
        //
        //   | padding (uninit.) |  <- slot param_slots, only if param_slots is odd
        //   | param slot n-1    |
        //   | ...               |
        //   | param slot 0      |  <- rsp at the call
        //
        // Wasm call descriptors already have an even slot count. For builtins with
        // an odd count, the callee drops the padding slot on return (see
        // CodeGenerator::assemble_return), like on arm64.
        let mut last_stack_slot = add_argument_padding_slots(param_slots);
        for slot in rt::each(self.slots.begin_mut(), self.slots.end_mut()) {
            let stack_slot = slot.dst_slot;
            let stack_decrement = last_stack_slot.wrapping_sub(stack_slot).wrapping_mul(SYSTEM_POINTER_SIZE);
            last_stack_slot = stack_slot;
            let src = slot.src.p();
            rt::dcheck!(0 < stack_decrement);
            match src.loc() {
                LiftoffVarStateLocation::Stack => {
                    if matches!(src.kind(), ValueKind::I32) {
                        self.asm
                            .cast::<MacroAssembler>()
                            .allocate_stack_space_i32(stack_decrement.wrapping_sub(SYSTEM_POINTER_SIZE));
                        // Load i32 values to a register first to ensure they are zero
                        // extended.
                        self.asm.movl::<Register, Operand>(SCRATCH_REGISTER, get_stack_slot(slot.src_offset as i32));
                        self.asm.pushq(SCRATCH_REGISTER);
                    } else if matches!(src.kind(), ValueKind::S128) {
                        self.asm
                            .cast::<MacroAssembler>()
                            .allocate_stack_space_i32(stack_decrement.wrapping_sub(SIMD128_SIZE));
                        // Since offsets are subtracted from sp, we need a smaller offset to
                        // push the top of a s128 value.
                        self.asm.pushq_operand(get_stack_slot(slot.src_offset.wrapping_sub(8) as i32));
                        self.asm.pushq_operand(get_stack_slot(slot.src_offset as i32));
                    } else {
                        self.asm
                            .cast::<MacroAssembler>()
                            .allocate_stack_space_i32(stack_decrement.wrapping_sub(SYSTEM_POINTER_SIZE));
                        // For all other types, just push the whole (8-byte) stack slot.
                        // This is also ok for f32 values (even though we copy 4 uninitialized
                        // bytes), because f32 and f64 values are clearly distinguished in
                        // Turbofan, so the uninitialized bytes are never accessed.
                        self.asm.pushq_operand(get_stack_slot(slot.src_offset as i32));
                    }
                }
                LiftoffVarStateLocation::Register => {
                    let pushed: i32 =
                        if matches!(src.kind(), ValueKind::S128) { SIMD128_SIZE } else { SYSTEM_POINTER_SIZE };
                    push(self.asm, src.reg(), src.kind(), stack_decrement.wrapping_sub(pushed));
                }
                LiftoffVarStateLocation::IntConst => {
                    self.asm
                        .cast::<MacroAssembler>()
                        .allocate_stack_space_i32(stack_decrement.wrapping_sub(SYSTEM_POINTER_SIZE));
                    self.asm.pushq_immediate(Immediate::new(src.i32_const()));
                }
            }
        }
    }
}
