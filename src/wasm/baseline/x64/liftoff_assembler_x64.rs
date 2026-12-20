// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/x64/liftoff-assembler-x64-inl.h

use crate::builtin_definitions::builtin;
use crate::copies::src::base::overflowing_math::negate_with_wraparound;
use crate::include::v8_internal::{KB, SMI_TAG_MASK, TagRange};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseCpuFeatureScope, optional, optional_2};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_192_VALUE, source_location};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::pair;
use crate::lib::variant::{CopyAssignmentRegister, VariantRegister, get_if_4, get_register};
use crate::src::base::bits::is_power_of_two_i32;
use crate::src::base::logging::{unimplemented, unreachable};
use crate::src::base::macros::make_uint64;
use crate::src::base::small_vector::SmallVector;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::{
    AssemblerBase, AssemblerOptions, BuiltinCallJumpMode, CpuFeatureScope, external_assembler_buffer,
};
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
use crate::src::copies::base::macros::round_up_x_i32;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::smi::Smi;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::utils::{is_int32, is_uint31, is_uint32_isize};
use crate::src::wasm::baseline::liftoff_assembler::{
    CacheState, FreezeCacheState, LiftoffAssembler, LiftoffStackSlots, LiftoffStackSlotsSlot, SmiCheckMode,
};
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
    assm: *mut LiftoffAssembler,
    addr: Register,
    offset_reg: Register,
    offset_imm: usize,
    scale_factor: ScaleFactor,
) -> Operand {
    if is_uint31(offset_imm) {
        let offset_imm32 = offset_imm as i32;
        return if offset_reg.base.eq(NO_REG.base) {
            rt::local!(v = Operand::construct(addr, offset_imm32));
            *v
        } else {
            rt::local!(v = Operand::construct_with_index(addr, offset_reg, scale_factor, offset_imm32));
            *v
        };
    }
    // Offset immediate does not fit in 31 bits.
    let scratch = SCRATCH_REGISTER2;
    MacroAssembler::move_(assm as *mut MacroAssembler, scratch, offset_imm as isize);
    if offset_reg.base.ne(NO_REG.base) {
        Assembler::addq::<Register, Register>(assm as *mut Assembler, scratch, offset_reg);
    }
    {
        rt::local!(v = Operand::construct_with_index(addr, scratch, scale_factor, 0));
        *v
    }
}

#[inline]
pub unsafe fn load_from_stack(assm: *mut LiftoffAssembler, dst: LiftoffRegister, src: Operand, kind: ValueKind) {
    match kind {
        ValueKind::I16 => {
            Assembler::movw(assm as *mut Assembler, dst.gp(), src);
        }
        ValueKind::I32 => {
            Assembler::movl::<Register, Operand>(assm as *mut Assembler, dst.gp(), src);
        }
        ValueKind::I64 | ValueKind::RefNull | ValueKind::Ref => {
            // Stack slots are uncompressed even when heap pointers are compressed.
            Assembler::movq::<Register, Operand>(assm as *mut Assembler, dst.gp(), src);
        }
        ValueKind::F32 => {
            SharedMacroAssemblerBase::movss::<XMMRegister, Operand>(
                assm as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src,
            );
        }
        ValueKind::F64 => {
            SharedMacroAssemblerBase::movsd::<XMMRegister, Operand>(
                assm as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src,
            );
        }
        ValueKind::S128 => {
            SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
                assm as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src,
            );
        }
        _ => {
            unreachable!();
        }
    }
}

#[inline]
pub unsafe fn store_to_memory_liftoff_register(
    assm: *mut LiftoffAssembler,
    dst: Operand,
    src: LiftoffRegister,
    kind: ValueKind,
) {
    match kind {
        ValueKind::I16 => {
            Assembler::movw_operand(assm as *mut Assembler, dst, src.gp());
        }
        ValueKind::I32 => {
            Assembler::movl::<Operand, Register>(assm as *mut Assembler, dst, src.gp());
        }
        ValueKind::I64 | ValueKind::RefNull | ValueKind::Ref => {
            // Stack slots are uncompressed even when heap pointers are compressed.
            Assembler::movq::<Operand, Register>(assm as *mut Assembler, dst, src.gp());
        }
        ValueKind::F32 => {
            SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
                assm as *mut SharedMacroAssemblerBase,
                dst,
                src.fp(),
            );
        }
        ValueKind::F64 => {
            SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
                assm as *mut SharedMacroAssemblerBase,
                dst,
                src.fp(),
            );
        }
        ValueKind::S128 => {
            SharedMacroAssemblerBase::movdqu::<Operand, XMMRegister>(
                assm as *mut SharedMacroAssemblerBase,
                dst,
                src.fp(),
            );
        }
        _ => {
            unreachable!();
        }
    }
}

#[inline]
pub unsafe fn store_to_memory(assm: *mut LiftoffAssembler, dst: Operand, src: LiftoffVarState) {
    if src.is_reg() {
        store_to_memory_liftoff_register(assm, dst, src.reg(), src.kind());
    } else if src.is_const() {
        if matches!(src.kind(), ValueKind::I32) || matches!(src.kind(), ValueKind::F32) {
            Assembler::movl::<Operand, Immediate>(assm as *mut Assembler, dst, Immediate::new(src.i32_const()));
        } else {
            MacroAssembler::move_operand_isize(assm as *mut MacroAssembler, dst, src.i32_const() as isize);
        }
    } else if value_kind_size(src.kind()) == 4 {
        Assembler::movl::<Register, Operand>(assm as *mut Assembler, SCRATCH_REGISTER, get_stack_slot(src.offset()));
        Assembler::movl::<Operand, Register>(assm as *mut Assembler, dst, SCRATCH_REGISTER);
    } else {
        Assembler::movq::<Register, Operand>(assm as *mut Assembler, SCRATCH_REGISTER, get_stack_slot(src.offset()));
        Assembler::movq::<Operand, Register>(assm as *mut Assembler, dst, SCRATCH_REGISTER);
    }
}

#[inline]
pub unsafe fn push(assm: *mut LiftoffAssembler, reg: LiftoffRegister, kind: ValueKind, padding: i32) {
    match kind {
        ValueKind::I32 | ValueKind::I64 | ValueKind::Ref | ValueKind::RefNull => {
            MacroAssembler::allocate_stack_space_i32(assm as *mut MacroAssembler, padding);
            Assembler::pushq(assm as *mut Assembler, reg.gp());
        }
        ValueKind::F32 => {
            MacroAssembler::allocate_stack_space_i32(
                assm as *mut MacroAssembler,
                SYSTEM_POINTER_SIZE.wrapping_add(padding),
            );
            SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
                assm as *mut SharedMacroAssemblerBase,
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                reg.fp(),
            );
        }
        ValueKind::F64 => {
            MacroAssembler::allocate_stack_space_i32(
                assm as *mut MacroAssembler,
                SYSTEM_POINTER_SIZE.wrapping_add(padding),
            );
            SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
                assm as *mut SharedMacroAssemblerBase,
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                reg.fp(),
            );
        }
        ValueKind::S128 => {
            MacroAssembler::allocate_stack_space_i32(
                assm as *mut MacroAssembler,
                (SYSTEM_POINTER_SIZE * 2).wrapping_add(padding),
            );
            SharedMacroAssemblerBase::movdqu::<Operand, XMMRegister>(
                assm as *mut SharedMacroAssemblerBase,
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
    //

    /// This function emits machine code to prepare the stack frame, before the
    /// size of the stack frame is known. It returns an offset in the machine code
    /// which can later be patched (via {patch_prepare_stack_frame)} when the size of
    /// the frame is known.
    #[inline]
    pub unsafe fn prepare_stack_frame(this: *mut Self) -> i32 {
        let offset = AssemblerBase::pc_offset(this as *const AssemblerBase);
        // Next we reserve the memory for the whole stack frame. We do not know yet
        // how big the stack frame will be so we just emit a placeholder instruction.
        // patch_prepare_stack_frame will patch this in order to increase the stack
        // appropriately.
        Assembler::sub_sp_32(this as *mut Assembler, 0);
        offset
    }

    #[inline]
    pub unsafe fn call_frame_setup_stub(this: *mut Self, declared_function_index: i32) {
        // The standard library used by gcc tryjobs does not consider `std::find` to be
        // `constexpr`, so wrap it in a `#ifdef __clang__` block.

        Self::load_constant(this, LiftoffRegister::new(LIFTOFF_FRAME_SETUP_FUNCTION_REG), {
            rt::local!(v = WasmValue::construct_from_i32(declared_function_index));
            *v
        });
        Self::call_builtin(this, builtin::WasmLiftoffFrameSetup);
    }

    #[inline]
    pub unsafe fn prepare_tail_call(this: *mut Self, num_callee_stack_params: i32, stack_param_delta: i32) {
        // Push the return address and frame pointer to complete the stack frame.
        Assembler::pushq_operand(this as *mut Assembler, {
            rt::local!(v = Operand::construct(RBP, 8));
            *v
        });
        Assembler::pushq_operand(this as *mut Assembler, {
            rt::local!(v = Operand::construct(RBP, 0));
            *v
        });
        // Shift the whole frame upwards.
        let slot_count = num_callee_stack_params.wrapping_add(2);
        let mut i = slot_count.wrapping_sub(1);
        while i >= 0 {
            Assembler::movq::<Register, Operand>(this as *mut Assembler, SCRATCH_REGISTER, {
                rt::local!(v = Operand::construct(RSP, i.wrapping_mul(8)));
                *v
            });
            Assembler::movq::<Operand, Register>(
                this as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RBP, i.wrapping_sub(stack_param_delta).wrapping_mul(8)));
                    *v
                },
                SCRATCH_REGISTER,
            );
            i -= 1;
        }
        // Set the new stack and frame pointer.
        Assembler::leaq(this as *mut Assembler, RSP, {
            rt::local!(v = Operand::construct(RBP, stack_param_delta.wrapping_neg().wrapping_mul(8)));
            *v
        });
        Assembler::popq(this as *mut Assembler, RBP);
    }

    #[inline]
    pub unsafe fn align_frame_size(this: *mut Self) {
        let alignment = SYSTEM_POINTER_SIZE;
        (*this).max_used_spill_offset = round_up_x_i32((*this).max_used_spill_offset, alignment as isize);
    }

    #[inline]
    pub unsafe fn patch_prepare_stack_frame(
        this: *mut Self,
        offset: i32,
        safepoint_table_builder: *mut SafepointTableBuilder,
        feedback_vector_slot: bool,
        stack_param_slots: usize,
        stack_return_slots: usize,
    ) {
        // The frame_size includes the frame marker and the instance slot. Both are
        // pushed as part of frame construction, so we don't need to allocate memory
        // for them anymore.
        let mut frame_size = Self::get_total_frame_size(this).wrapping_sub(2 * SYSTEM_POINTER_SIZE);
        if feedback_vector_slot {
            // WasmLiftoffFrameSetup also pushes the feedback vector, and (with 16-byte
            // alignment) a zero into the OSR target slot so that sp stays aligned.
            const { assert!(OSR_TARGET_OFFSET == 4 * SYSTEM_POINTER_SIZE) };
            frame_size = frame_size.wrapping_sub(SYSTEM_POINTER_SIZE);
        }
        // We can't run out of space when patching, just pass anything big enough to
        // not cause the assembler to try to grow the buffer.
        let available_space: i32 = 64;
        rt::object!(
            patching_assembler = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                external_assembler_buffer(
                    (*this).base.base.buffer_start.offset(offset as isize) as *mut rt::c_void,
                    available_space
                )
            )
        );
        let max_stack_space =
            frame_size.wrapping_add((*this).max_pushed_argument_slots.wrapping_mul(SYSTEM_POINTER_SIZE));
        // The threshold here must match the DCHECK in {Isolate::stack_overflow}:
        // we could use up this limit once for parameters in a caller, once for the
        // fixed frame size in its callee, plus we must leave some space for the
        // runtime call that leads to the DCHECK.
        if max_stack_space < 3 * KB {
            // This is the standard case for small frames: just subtract from SP and be
            // done with it.
            Assembler::sub_sp_32(patching_assembler, frame_size as u32);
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
        Assembler::jmp_rel(
            patching_assembler,
            AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(offset),
        );
        Assembler::nop_with_n(
            patching_assembler,
            SUB_SP_SIZE.wrapping_sub(AssemblerBase::pc_offset(patching_assembler as *const AssemblerBase)),
        );
        // If the frame is bigger than the stack, we throw the stack overflow
        // exception unconditionally. Thereby we can avoid the integer overflow
        // check in the condition code.
        AssemblerBase::record_comment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"OOL: stack check for large frame".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_192_VALUE.p() }),
        );
        let mut continuation = Label::new();
        if max_stack_space < (*V8_FLAGS.p()).stack_size.to_i32().wrapping_mul(1024) {
            Assembler::movq::<Register, Operand>(
                this as *mut Assembler,
                SCRATCH_REGISTER,
                MacroAssembler::stack_limit_as_operand(this as *mut MacroAssembler, StackLimitKind::RealStackLimit),
            );
            Assembler::addq::<Register, Immediate>(
                this as *mut Assembler,
                SCRATCH_REGISTER,
                Immediate::new(max_stack_space),
            );
            Assembler::cmpq::<Register, Register>(this as *mut Assembler, RSP, SCRATCH_REGISTER);
            Assembler::j(this as *mut Assembler, Condition::above_equal, &raw mut continuation, LabelDistance::Near);
        }
        if (*V8_FLAGS.p()).wasm_growable_stacks.to_bool() {
            let mut regs_to_save = LiftoffRegList::new();
            LiftoffRegList::set(&raw mut regs_to_save, WasmHandleStackOverflowDescriptor::gap_register());
            LiftoffRegList::set(&raw mut regs_to_save, WasmHandleStackOverflowDescriptor::frame_base_register());
            LiftoffRegList::set(
                &raw mut regs_to_save,
                WasmHandleStackOverflowDescriptor::parameter_slots_size_register(),
            );
            for reg in rt::values_in(GP_PARAM_REGISTERS.p()) {
                LiftoffRegList::set(&raw mut regs_to_save, reg);
            }
            for reg in rt::values_in(FP_PARAM_REGISTERS.p()) {
                LiftoffRegList::set_xmm_register(&raw mut regs_to_save, reg);
            }
            Self::push_registers(this, regs_to_save);
            Assembler::movq::<Register, Immediate>(
                this as *mut Assembler,
                WasmHandleStackOverflowDescriptor::gap_register(),
                Immediate::new(max_stack_space),
            );
            Assembler::movq::<Register, Register>(
                this as *mut Assembler,
                WasmHandleStackOverflowDescriptor::frame_base_register(),
                RBP,
            );
            Assembler::addq::<Register, Immediate>(
                this as *mut Assembler,
                WasmHandleStackOverflowDescriptor::frame_base_register(),
                Immediate::new(
                    (stack_param_slots as i32)
                        .wrapping_add(stack_return_slots as i32)
                        .wrapping_mul(SYSTEM_POINTER_SIZE)
                        .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP),
                ),
            );
            Assembler::movq::<Register, Immediate>(
                this as *mut Assembler,
                WasmHandleStackOverflowDescriptor::parameter_slots_size_register(),
                Immediate::new((stack_param_slots as i32).wrapping_mul(SYSTEM_POINTER_SIZE)),
            );
            Self::call_builtin(this, builtin::WasmHandleStackOverflow);
            {
                rt::temp!(t, SafepointTableBuilderSafepoint);
                SafepointTableBuilder::define_safepoint(t.p(), safepoint_table_builder, this as *mut Assembler, 0);
                t.live();
            }
            Self::pop_registers(this, regs_to_save);
        } else {
            Assembler::near_call(
                this as *mut Assembler,
                builtin::WasmStackOverflow as isize,
                RelocInfoMode::WASM_STUB_CALL,
            );
            // The call will not return; just define an empty safepoint.
            {
                rt::temp!(t, SafepointTableBuilderSafepoint);
                SafepointTableBuilder::define_safepoint(t.p(), safepoint_table_builder, this as *mut Assembler, 0);
                t.live();
            }
        }
        Assembler::bind(this as *mut Assembler, &raw mut continuation);
        // Now allocate the stack space. Note that this might do more than just
        // decrementing the SP; consult {MacroAssembler::allocate_stack_space}.
        MacroAssembler::allocate_stack_space_i32(this as *mut MacroAssembler, frame_size);
        // Jump back to the start of the function, from {pc_offset()} to
        // right after the reserved space for the {__ sub(sp, sp, framesize)} (which
        // is a branch now).
        let func_start_offset = offset.wrapping_add(SUB_SP_SIZE);
        Assembler::jmp_rel(
            this as *mut Assembler,
            func_start_offset.wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase)),
        );
    }

    #[inline]
    pub unsafe fn static_stack_frame_size() -> i32 { OSR_TARGET_OFFSET }

    #[inline]
    pub unsafe fn slot_size_for_type(kind: ValueKind) -> i32 { value_kind_full_size(kind) }

    #[inline]
    pub unsafe fn needs_alignment(kind: ValueKind) -> bool { is_reference(kind) }

    #[inline]
    pub unsafe fn check_tier_up(
        this: *mut Self,
        declared_func_index: i32,
        budget_used: i32,
        ool_label: *mut Label,
        frozen: FreezeCacheState,
    ) {
        let mut instance_data = (*this).cache_state.cached_instance_data;
        if instance_data.base.eq(NO_REG.base) {
            instance_data = SCRATCH_REGISTER;
            Self::load_instance_data_from_frame(this, instance_data);
        }
        let budget_array = SCRATCH_REGISTER; // Overwriting {instance_data}.
        Assembler::movq::<Register, Operand>(
            this as *mut Assembler,
            budget_array,
            field_mem_operand(instance_data, WasmTrustedInstanceData::TIERING_BUDGET_ARRAY_OFFSET as i32),
        );
        let offset = INT32_SIZE.wrapping_mul(declared_func_index);
        Assembler::subl::<Operand, Immediate>(
            this as *mut Assembler,
            {
                rt::local!(v = Operand::construct(budget_array, offset));
                *v
            },
            Immediate::new(budget_used),
        );
        Assembler::j(this as *mut Assembler, Condition::negative, ool_label, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn load_constant(this: *mut Self, reg: LiftoffRegister, value: WasmValue) {
        match WasmValue::type_(&raw const value).base.kind() {
            ValueKind::I32 => {
                if WasmValue::to_i32(&raw const value) == 0 {
                    Assembler::xorl_register::<Register>(this as *mut Assembler, reg.gp(), reg.gp());
                } else {
                    Assembler::movl::<Register, Immediate>(
                        this as *mut Assembler,
                        reg.gp(),
                        Immediate::new(WasmValue::to_i32(&raw const value)),
                    );
                }
            }
            ValueKind::I64 => {
                MacroAssembler::move_(this as *mut MacroAssembler, reg.gp(), WasmValue::to_i64(&raw const value));
            }
            ValueKind::F32 => {
                MacroAssembler::move_xmm_register_u32(
                    this as *mut MacroAssembler,
                    reg.fp(),
                    WasmValue::to_f32_boxed(&raw const value).get_bits(),
                );
            }
            ValueKind::F64 => {
                MacroAssembler::move_xmm_register_usize(
                    this as *mut MacroAssembler,
                    reg.fp(),
                    WasmValue::to_f64_boxed(&raw const value).get_bits(),
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn prepare_debug_trap(this: *mut Self, message: MessageTemplate) {
        MacroAssembler::push_smi(this as *mut MacroAssembler, Smi::from_int(message as i32));
    }

    #[inline]
    pub unsafe fn load_instance_data_from_frame(this: *mut Self, dst: Register) {
        Assembler::movq::<Register, Operand>(this as *mut Assembler, dst, *INSTANCE_DATA_OPERAND.p());
    }

    #[inline]
    pub unsafe fn load_trusted_pointer(
        this: *mut Self,
        dst: Register,
        src_addr: Register,
        offset: i32,
        tag: TrustedPointerTag,
    ) {
        MacroAssembler::load_trusted_pointer_field(
            this as *mut MacroAssembler,
            dst,
            {
                rt::local!(v = Operand::construct(src_addr, offset));
                *v
            },
            TagRange::new(tag),
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn load_from_instance(this: *mut Self, dst: Register, instance: Register, offset: i32, size: i32) {
        let src = field_mem_operand(instance, offset);
        match size {
            1 => {
                Assembler::movzxbl::<Operand>(this as *mut Assembler, dst, src);
            }
            4 => {
                Assembler::movl::<Register, Operand>(this as *mut Assembler, dst, src);
            }
            8 => {
                Assembler::movq::<Register, Operand>(this as *mut Assembler, dst, src);
            }
            _ => {
                unimplemented!();
            }
        }
    }

    #[inline]
    pub unsafe fn load_tagged_pointer_from_instance(this: *mut Self, dst: Register, instance: Register, offset: i32) {
        MacroAssembler::load_tagged_field(this as *mut MacroAssembler, dst, field_mem_operand(instance, offset));
    }

    #[inline]
    pub unsafe fn reset_osr_target(this: *mut Self) {
        Assembler::movq::<Operand, Immediate>(this as *mut Assembler, *OSR_TARGET_SLOT.p(), Immediate::new(0));
    }

    #[inline]
    pub unsafe fn load_tagged_pointer(
        this: *mut Self,
        dst: Register,
        src_addr: Register,
        offset_reg: Register,
        offset_imm: i32,
        trapping_load_pc: *mut u32,
        needs_shift: bool,
    ) {
        offset_reg.base.ne(NO_REG.base);
        let scale_factor: ScaleFactor = if !needs_shift { ScaleFactor::times_1 } else { ScaleFactor::times_4 };
        let src_op = get_mem_op(this, src_addr, offset_reg, offset_imm as u32 as usize, scale_factor);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        MacroAssembler::load_tagged_field(this as *mut MacroAssembler, dst, src_op);
    }

    #[inline]
    pub unsafe fn atomic_load_tagged_pointer(
        this: *mut Self,
        dst: Register,
        src_addr: Register,
        offset_reg: Register,
        offset_imm: i32,
        memory_order: AtomicMemoryOrder,
        trapping_load_pc: *mut u32,
        needs_shift: bool,
    ) {
        Self::load_tagged_pointer(this, dst, src_addr, offset_reg, offset_imm, trapping_load_pc, needs_shift);
    }

    #[inline]
    pub unsafe fn load_protected_pointer(this: *mut Self, dst: Register, src_addr: Register, field_offset: i32) {
        MacroAssembler::load_protected_pointer_field(
            this as *mut MacroAssembler,
            dst,
            field_mem_operand(src_addr, field_offset),
        );
    }

    #[inline]
    pub unsafe fn load_full_pointer(this: *mut Self, dst: Register, src_addr: Register, offset_imm: i32) {
        let src_op = get_mem_op(this, src_addr, NO_REG, offset_imm as u32 as usize, ScaleFactor::times_1);
        Assembler::movq::<Register, Operand>(this as *mut Assembler, dst, src_op);
    }

    #[inline]
    pub unsafe fn emit_write_barrier(
        this: *mut Self,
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
        MacroAssembler::check_page_flag(
            this as *mut MacroAssembler,
            target_object,
            SCRATCH_REGISTER,
            MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING_MASK.to_usize() as i32,
            Condition::zero,
            &raw mut exit,
            distance,
        );
        MacroAssembler::jump_if_smi(this as *mut MacroAssembler, stored_value, &raw mut exit, distance);
        MacroAssembler::check_page_flag(
            this as *mut MacroAssembler,
            stored_value,
            SCRATCH_REGISTER,
            MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING_MASK.to_usize() as i32,
            Condition::zero,
            &raw mut exit,
            distance,
        );
        Assembler::leaq(this as *mut Assembler, SCRATCH_REGISTER, store_location);
        MacroAssembler::call_record_write_stub_save_registers(
            this as *mut MacroAssembler,
            target_object,
            SCRATCH_REGISTER,
            SaveFPRegsMode::Save,
            StubCallMode::CallWasmRuntimeStub,
        );
        Assembler::bind(this as *mut Assembler, &raw mut exit);
    }

    #[inline]
    pub unsafe fn store_tagged_pointer(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: i32,
        src: Register,
        pinned: LiftoffRegList,
        trapping_store_pc: *mut u32,
        write_barrier: WriteBarrierKind,
    ) {
        let dst_op = get_mem_op(this, dst_addr, offset_reg, offset_imm as u32 as usize, ScaleFactor::times_1);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        MacroAssembler::store_tagged_field_register(this as *mut MacroAssembler, dst_op, src);
        if FlagValues::DISABLE_WRITE_BARRIERS.to_bool() {
            return;
        }
        if matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) {
            if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
                MacroAssembler::call_verify_skipped_write_barrier_stub_save_registers(
                    this as *mut MacroAssembler,
                    dst_addr,
                    src,
                    SaveFPRegsMode::Save,
                );
            }
            return;
        }
        Self::emit_write_barrier(this, dst_addr, dst_op, src, pinned);
    }

    #[inline]
    pub unsafe fn atomic_store_tagged_pointer(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: i32,
        src: Register,
        pinned: LiftoffRegList,
        memory_order: AtomicMemoryOrder,
        trapping_store_pc: *mut u32,
    ) {
        if memory_order != atomic_memory_order::SEQ_CST {
            Self::store_tagged_pointer(
                this,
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
        let dst_op = get_mem_op(this, dst_addr, offset_reg, offset_imm as u32 as usize, ScaleFactor::times_1);
        Assembler::movq::<Register, Register>(this as *mut Assembler, SCRATCH_REGISTER, src);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        Assembler::xchgl(this as *mut Assembler, SCRATCH_REGISTER, dst_op);
        if FlagValues::DISABLE_WRITE_BARRIERS.to_bool() {
            return;
        }
        Self::emit_write_barrier(this, dst_addr, dst_op, src, pinned);
    }

    #[inline]
    pub unsafe fn atomic_load(
        this: *mut Self,
        dst: LiftoffRegister,
        src_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        type_: LoadType,
        trapping_load_pc: *mut u32,
        p7: AtomicMemoryOrder,
        p8: LiftoffRegList,
        i64_offset: bool,
    ) {
        // x64 loads are suitable for both acquire and seqcst loads.
        Self::load(this, dst, src_addr, offset_reg, offset_imm, type_, trapping_load_pc, true, i64_offset, false);
    }

    #[inline]
    pub unsafe fn load(
        this: *mut Self,
        dst: LiftoffRegister,
        src_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        type_: LoadType,
        trapping_load_pc: *mut u32,
        p7: bool,
        i64_offset: bool,
        needs_shift: bool,
    ) {
        if offset_reg.base.ne(NO_REG.base) && !i64_offset {}
        const { assert!(ScaleFactor::times_4 as i32 == 2) };
        let scale_factor: ScaleFactor =
            if needs_shift { ScaleFactor::scale_factor(type_.size_log_2() as i8) } else { ScaleFactor::times_1 };
        let src_op = get_mem_op(this, src_addr, offset_reg, offset_imm, scale_factor);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        match type_.value() {
            LoadTypeValue::I32Load8U | LoadTypeValue::I64Load8U => {
                Assembler::movzxbl::<Operand>(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadTypeValue::I32Load8S => {
                Assembler::movsxbl_operand(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadTypeValue::I64Load8S => {
                Assembler::movsxbq(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadTypeValue::I32Load16U | LoadTypeValue::I64Load16U => {
                Assembler::movzxwl(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadTypeValue::I32Load16S => {
                Assembler::movsxwl_operand(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadTypeValue::I64Load16S => {
                Assembler::movsxwq(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadTypeValue::I32Load | LoadTypeValue::I64Load32U => {
                Assembler::movl::<Register, Operand>(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadTypeValue::I64Load32S => {
                Assembler::movsxlq_operand(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadTypeValue::I64Load => {
                Assembler::movq::<Register, Operand>(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadTypeValue::F32Load => {
                SharedMacroAssemblerBase::movss::<XMMRegister, Operand>(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            }
            LoadTypeValue::F32LoadF16 => {
                if CpuFeatures::is_supported(CpuFeature::AVX2) {
                    Assembler::vpbroadcastw_xmm_register::<Operand>(this as *mut Assembler, dst.fp(), src_op);
                } else {
                    Assembler::vxorps(this as *mut Assembler, dst.fp(), dst.fp(), dst.fp());
                    if !trapping_load_pc.is_null() {
                        *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
                    }
                    Assembler::vpinsrw_operand(this as *mut Assembler, dst.fp(), dst.fp(), src_op, 0);
                }
                Assembler::vcvtph2ps(this as *mut Assembler, dst.fp(), dst.fp());
            }
            LoadTypeValue::F64Load => {
                SharedMacroAssemblerBase::movsd::<XMMRegister, Operand>(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            }
            LoadTypeValue::S128Load => {
                SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn store(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        src: LiftoffRegister,
        type_: StoreType,
        p6: LiftoffRegList,
        trapping_store_pc: *mut u32,
        p8: bool,
        i64_offset: bool,
    ) {
        if offset_reg.base.ne(NO_REG.base) && !i64_offset {}
        let dst_op = get_mem_op(this, dst_addr, offset_reg, offset_imm, ScaleFactor::times_1);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                Assembler::movb_operand(this as *mut Assembler, dst_op, src.gp());
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                Assembler::movw_operand(this as *mut Assembler, dst_op, src.gp());
            }
            StoreTypeValue::I32Store | StoreTypeValue::I64Store32 => {
                Assembler::movl::<Operand, Register>(this as *mut Assembler, dst_op, src.gp());
            }
            StoreTypeValue::I64Store => {
                Assembler::movq::<Operand, Register>(this as *mut Assembler, dst_op, src.gp());
            }
            StoreTypeValue::F32Store => {
                SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
                    this as *mut SharedMacroAssemblerBase,
                    dst_op,
                    src.fp(),
                );
            }
            StoreTypeValue::F32StoreF16 => {
                Assembler::vcvtps2ph_xmm_register(this as *mut Assembler, SCRATCH_DOUBLE_REG, src.fp(), 0);
                if !trapping_store_pc.is_null() {
                    *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
                }
                SharedMacroAssemblerBase::pextrw::<Operand>(
                    this as *mut SharedMacroAssemblerBase,
                    dst_op,
                    SCRATCH_DOUBLE_REG,
                    0,
                );
            }
            StoreTypeValue::F64Store => {
                SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
                    this as *mut SharedMacroAssemblerBase,
                    dst_op,
                    src.fp(),
                );
            }
            StoreTypeValue::S128Store => {
                SharedMacroAssemblerBase::movdqu::<Operand, XMMRegister>(
                    this as *mut SharedMacroAssemblerBase,
                    dst_op,
                    src.fp(),
                );
            }
        }
    }

    // Store the integer or float constant {value} (sign-extended for 64-bit
    // stores) as an immediate. Only implemented on architectures where
    // {can_store_const} can return true.

    #[inline]
    pub unsafe fn store_const(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: i32,
        type_: StoreType,
        trapping_store_pc: *mut u32,
        i64_offset: bool,
    ) {
        if offset_reg.base.ne(NO_REG.base) && !i64_offset {}
        let dst_op = get_mem_op(this, dst_addr, offset_reg, offset_imm, ScaleFactor::times_1);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                Assembler::movb_operand_immediate(this as *mut Assembler, dst_op, Immediate::new(value));
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                Assembler::movw_operand_immediate(this as *mut Assembler, dst_op, Immediate::new(value));
            }
            StoreTypeValue::I32Store | StoreTypeValue::I64Store32 | StoreTypeValue::F32Store => {
                Assembler::movl::<Operand, Immediate>(this as *mut Assembler, dst_op, Immediate::new(value));
            }
            StoreTypeValue::I64Store | StoreTypeValue::F64Store => {
                // The 32-bit immediate is sign-extended, matching how Liftoff keeps
                // 64-bit constants.
                Assembler::movq::<Operand, Immediate>(this as *mut Assembler, dst_op, Immediate::new(value));
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn atomic_store(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        src: LiftoffRegister,
        type_: StoreType,
        trapping_store_pc: *mut u32,
        memory_order: AtomicMemoryOrder,
        p8: LiftoffRegList,
        i64_offset: bool,
    ) {
        if memory_order == atomic_memory_order::ACQ_REL {
            // x64 stores have release semantics.
            Self::store(
                this,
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
        if offset_reg.base.ne(NO_REG.base) && !i64_offset {}
        let dst_op = get_mem_op(this, dst_addr, offset_reg, offset_imm, ScaleFactor::times_1);
        let mut src_reg = src.gp();
        if CacheState::is_used(Self::cache_state(this), src) {
            Assembler::movq::<Register, Register>(this as *mut Assembler, SCRATCH_REGISTER, src_reg);
            src_reg = SCRATCH_REGISTER;
        }
        if !trapping_store_pc.is_null() {
            *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                Assembler::xchgb(this as *mut Assembler, src_reg, dst_op);
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                Assembler::xchgw(this as *mut Assembler, src_reg, dst_op);
            }
            StoreTypeValue::I32Store | StoreTypeValue::I64Store32 => {
                Assembler::xchgl(this as *mut Assembler, src_reg, dst_op);
            }
            StoreTypeValue::I64Store => {
                Assembler::xchgq::<Operand>(this as *mut Assembler, src_reg, dst_op);
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn atomic_add(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        mut value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
    ) {
        if offset_reg.base.ne(NO_REG.base) && !i64_offset {}
        if CacheState::is_used(Self::cache_state(this), value) {
            // We cannot overwrite {value}, but the {value} register is changed in the
            // code we generate. Therefore we copy {value} to {result} and use the
            // {result} register in the code below.
            Assembler::movq::<Register, Register>(this as *mut Assembler, result.gp(), value.gp());
            value = result;
        }
        let dst_op = get_mem_op(this, dst_addr, offset_reg, offset_imm, ScaleFactor::times_1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        Assembler::lock(this as *mut Assembler);
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                Assembler::xaddb(this as *mut Assembler, dst_op, value.gp());
                Assembler::movzxbq_register(this as *mut Assembler, result.gp(), value.gp());
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                Assembler::xaddw(this as *mut Assembler, dst_op, value.gp());
                Assembler::movzxwq::<Register>(this as *mut Assembler, result.gp(), value.gp());
            }
            StoreTypeValue::I32Store | StoreTypeValue::I64Store32 => {
                Assembler::xaddl(this as *mut Assembler, dst_op, value.gp());
                if !value.eq(result) {
                    Assembler::movq::<Register, Register>(this as *mut Assembler, result.gp(), value.gp());
                }
            }
            StoreTypeValue::I64Store => {
                Assembler::xaddq(this as *mut Assembler, dst_op, value.gp());
                if !value.eq(result) {
                    Assembler::movq::<Register, Register>(this as *mut Assembler, result.gp(), value.gp());
                }
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn atomic_sub(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        mut value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
    ) {
        if offset_reg.base.ne(NO_REG.base) && !i64_offset {}
        let mut dont_overwrite =
            (*Self::cache_state(this)).used_registers.bitor(LiftoffRegList::with_regs::<Register>(dst_addr));
        if offset_reg.base.ne(NO_REG.base) {
            LiftoffRegList::set(&raw mut dont_overwrite, offset_reg);
        }
        if dont_overwrite.has(value) {
            // We cannot overwrite {value}, but the {value} register is changed in the
            // code we generate. Therefore we copy {value} to {result} and use the
            // {result} register in the code below.
            Assembler::movq::<Register, Register>(this as *mut Assembler, result.gp(), value.gp());
            value = result;
        }
        let dst_op = get_mem_op(this, dst_addr, offset_reg, offset_imm, ScaleFactor::times_1);
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                Assembler::negb(this as *mut Assembler, value.gp());
                Assembler::lock(this as *mut Assembler);
                Assembler::xaddb(this as *mut Assembler, dst_op, value.gp());
                Assembler::movzxbq_register(this as *mut Assembler, result.gp(), value.gp());
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                Assembler::negw(this as *mut Assembler, value.gp());
                Assembler::lock(this as *mut Assembler);
                Assembler::xaddw(this as *mut Assembler, dst_op, value.gp());
                Assembler::movzxwq::<Register>(this as *mut Assembler, result.gp(), value.gp());
            }
            StoreTypeValue::I32Store | StoreTypeValue::I64Store32 => {
                Assembler::negl(this as *mut Assembler, value.gp());
                if !trapping_load_pc.is_null() {
                    *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
                }
                Assembler::lock(this as *mut Assembler);
                Assembler::xaddl(this as *mut Assembler, dst_op, value.gp());
                if !value.eq(result) {
                    Assembler::movq::<Register, Register>(this as *mut Assembler, result.gp(), value.gp());
                }
            }
            StoreTypeValue::I64Store => {
                Assembler::negq(this as *mut Assembler, value.gp());
                if !trapping_load_pc.is_null() {
                    *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
                }
                Assembler::lock(this as *mut Assembler);
                Assembler::xaddq(this as *mut Assembler, dst_op, value.gp());
                if !value.eq(result) {
                    Assembler::movq::<Register, Register>(this as *mut Assembler, result.gp(), value.gp());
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
    lasm: *mut LiftoffAssembler,
    opl: rt::MemberFn,
    opq: rt::MemberFn,
    mut dst_addr: Register,
    mut offset_reg: Register,
    offset_imm: usize,
    value: LiftoffRegister,
    result: LiftoffRegister,
    type_: StoreType,
    trapping_load_pc: *mut u32,
    i64_offset: bool,
) {
    if offset_reg.base.ne(NO_REG.base) && !i64_offset {}
    let mut value_reg = value.gp();
    // The cmpxchg instruction uses rax to store the old value of the
    // compare-exchange primitive. Therefore we have to spill the register and
    // move any use to another register.
    let mut pinned = LiftoffRegList::with_regs_3::<Register>(dst_addr, value_reg);
    if offset_reg.base.ne(NO_REG.base) {
        LiftoffRegList::set(&raw mut pinned, offset_reg);
    }
    LiftoffAssembler::clear_register(
        lasm,
        RAX,
        initializer_list::<*mut Register> {
            __begin: &[&raw mut dst_addr, &raw mut offset_reg, &raw mut value_reg] as *const [*mut Register; 3]
                as *const *mut Register,
            __size: 3,
        },
        &raw mut pinned,
    );
    let dst_op = get_mem_op(lasm, dst_addr, offset_reg, offset_imm, ScaleFactor::times_1);
    match type_.value() {
        StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
            let mut binop = Label::new();
            Assembler::xorq_register::<Register>(lasm as *mut Assembler, RAX, RAX);
            Assembler::movb(lasm as *mut Assembler, RAX, dst_op);
            Assembler::bind(lasm as *mut Assembler, &raw mut binop);
            Assembler::movl::<Register, Register>(lasm as *mut Assembler, SCRATCH_REGISTER, RAX);
            opl.get::<unsafe fn(*mut Assembler, u8, u8), _>(lasm as *mut Assembler)(
                opl.adjust(lasm as *mut Assembler),
                rt::same_bytes(SCRATCH_REGISTER),
                rt::same_bytes(value_reg),
            );
            Assembler::lock(lasm as *mut Assembler);
            Assembler::cmpxchgb(lasm as *mut Assembler, dst_op, SCRATCH_REGISTER);
            Assembler::j(lasm as *mut Assembler, Condition::not_equal, &raw mut binop, LabelDistance::Far);
        }
        StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
            let mut binop = Label::new();
            Assembler::xorq_register::<Register>(lasm as *mut Assembler, RAX, RAX);
            Assembler::movw(lasm as *mut Assembler, RAX, dst_op);
            Assembler::bind(lasm as *mut Assembler, &raw mut binop);
            Assembler::movl::<Register, Register>(lasm as *mut Assembler, SCRATCH_REGISTER, RAX);
            opl.get::<unsafe fn(*mut Assembler, u8, u8), _>(lasm as *mut Assembler)(
                opl.adjust(lasm as *mut Assembler),
                rt::same_bytes(SCRATCH_REGISTER),
                rt::same_bytes(value_reg),
            );
            Assembler::lock(lasm as *mut Assembler);
            Assembler::cmpxchgw(lasm as *mut Assembler, dst_op, SCRATCH_REGISTER);
            Assembler::j(lasm as *mut Assembler, Condition::not_equal, &raw mut binop, LabelDistance::Far);
        }
        StoreTypeValue::I32Store | StoreTypeValue::I64Store32 => {
            let mut binop = Label::new();
            if !trapping_load_pc.is_null() {
                *trapping_load_pc = AssemblerBase::pc_offset(lasm as *const AssemblerBase) as u32;
            }
            Assembler::movl::<Register, Operand>(lasm as *mut Assembler, RAX, dst_op);
            Assembler::bind(lasm as *mut Assembler, &raw mut binop);
            Assembler::movl::<Register, Register>(lasm as *mut Assembler, SCRATCH_REGISTER, RAX);
            opl.get::<unsafe fn(*mut Assembler, u8, u8), _>(lasm as *mut Assembler)(
                opl.adjust(lasm as *mut Assembler),
                rt::same_bytes(SCRATCH_REGISTER),
                rt::same_bytes(value_reg),
            );
            Assembler::lock(lasm as *mut Assembler);
            Assembler::cmpxchgl(lasm as *mut Assembler, dst_op, SCRATCH_REGISTER);
            Assembler::j(lasm as *mut Assembler, Condition::not_equal, &raw mut binop, LabelDistance::Far);
        }
        StoreTypeValue::I64Store => {
            let mut binop = Label::new();
            if !trapping_load_pc.is_null() {
                *trapping_load_pc = AssemblerBase::pc_offset(lasm as *const AssemblerBase) as u32;
            }
            Assembler::movq::<Register, Operand>(lasm as *mut Assembler, RAX, dst_op);
            Assembler::bind(lasm as *mut Assembler, &raw mut binop);
            Assembler::movq::<Register, Register>(lasm as *mut Assembler, SCRATCH_REGISTER, RAX);
            opq.get::<unsafe fn(*mut Assembler, u8, u8), _>(lasm as *mut Assembler)(
                opq.adjust(lasm as *mut Assembler),
                rt::same_bytes(SCRATCH_REGISTER),
                rt::same_bytes(value_reg),
            );
            Assembler::lock(lasm as *mut Assembler);
            Assembler::cmpxchgq(lasm as *mut Assembler, dst_op, SCRATCH_REGISTER);
            Assembler::j(lasm as *mut Assembler, Condition::not_equal, &raw mut binop, LabelDistance::Far);
        }
        _ => {
            unreachable!();
        }
    }
    if result.gp().base.ne(RAX.base) {
        Assembler::movq::<Register, Register>(lasm as *mut Assembler, result.gp(), RAX);
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn atomic_and(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
    ) {
        atomic_binop(
            this,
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
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
    ) {
        atomic_binop(
            this,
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
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
    ) {
        atomic_binop(
            this,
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
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        mut value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
    ) {
        if offset_reg.base.ne(NO_REG.base) && !i64_offset {}
        if CacheState::is_used(Self::cache_state(this), value) {
            // We cannot overwrite {value}, but the {value} register is changed in the
            // code we generate. Therefore we copy {value} to {result} and use the
            // {result} register in the code below.
            Assembler::movq::<Register, Register>(this as *mut Assembler, result.gp(), value.gp());
            value = result;
        }
        let dst_op = get_mem_op(this, dst_addr, offset_reg, offset_imm, ScaleFactor::times_1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                Assembler::xchgb(this as *mut Assembler, value.gp(), dst_op);
                Assembler::movzxbq_register(this as *mut Assembler, result.gp(), value.gp());
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                Assembler::xchgw(this as *mut Assembler, value.gp(), dst_op);
                Assembler::movzxwq::<Register>(this as *mut Assembler, result.gp(), value.gp());
            }
            StoreTypeValue::I32Store | StoreTypeValue::I64Store32 => {
                Assembler::xchgl(this as *mut Assembler, value.gp(), dst_op);
                if !value.eq(result) {
                    Assembler::movq::<Register, Register>(this as *mut Assembler, result.gp(), value.gp());
                }
            }
            StoreTypeValue::I64Store => {
                Assembler::xchgq::<Operand>(this as *mut Assembler, value.gp(), dst_op);
                if !value.eq(result) {
                    Assembler::movq::<Register, Register>(this as *mut Assembler, result.gp(), value.gp());
                }
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn atomic_exchange_tagged_pointer(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: LiftoffRegister,
        result: LiftoffRegister,
        trapping_load_pc: *mut u32,
        pinned: LiftoffRegList,
    ) {
        offset_reg.base.ne(NO_REG.base);
        Assembler::movq::<Register, Register>(this as *mut Assembler, result.gp(), value.gp());
        let dst_op = get_mem_op(this, dst_addr, offset_reg, offset_imm, ScaleFactor::times_1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        Assembler::xchgl(this as *mut Assembler, result.gp(), dst_op);
        Assembler::orq_register::<Register>(this as *mut Assembler, result.gp(), PTR_COMPR_CAGE_BASE_REGISTER);
        if FlagValues::DISABLE_WRITE_BARRIERS.to_bool() {
            return;
        }
        Self::emit_write_barrier(this, dst_addr, dst_op, value.gp(), pinned);
    }

    #[inline]
    pub unsafe fn atomic_compare_exchange(
        this: *mut Self,
        mut dst_addr: Register,
        mut offset_reg: Register,
        offset_imm: usize,
        expected: LiftoffRegister,
        new_value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
    ) {
        if offset_reg.base.ne(NO_REG.base) && !i64_offset {}
        let mut value_reg = new_value.gp();
        // The cmpxchg instruction uses rax to store the old value of the
        // compare-exchange primitive. Therefore we have to spill the register and
        // move any use to another register.
        let mut pinned = LiftoffRegList::with_regs_2::<Register>(dst_addr, expected, value_reg);
        if offset_reg.base.ne(NO_REG.base) {
            LiftoffRegList::set(&raw mut pinned, offset_reg);
        }
        Self::clear_register(
            this,
            RAX,
            initializer_list::<*mut Register> {
                __begin: &[&raw mut dst_addr, &raw mut offset_reg, &raw mut value_reg] as *const [*mut Register; 3]
                    as *const *mut Register,
                __size: 3,
            },
            &raw mut pinned,
        );
        if expected.gp().base.ne(RAX.base) {
            Assembler::movq::<Register, Register>(this as *mut Assembler, RAX, expected.gp());
        }
        let dst_op = get_mem_op(this, dst_addr, offset_reg, offset_imm, ScaleFactor::times_1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        Assembler::lock(this as *mut Assembler);
        match type_.value() {
            StoreTypeValue::I32Store8 | StoreTypeValue::I64Store8 => {
                Assembler::cmpxchgb(this as *mut Assembler, dst_op, value_reg);
                Assembler::movzxbq_register(this as *mut Assembler, result.gp(), RAX);
            }
            StoreTypeValue::I32Store16 | StoreTypeValue::I64Store16 => {
                Assembler::cmpxchgw(this as *mut Assembler, dst_op, value_reg);
                Assembler::movzxwq::<Register>(this as *mut Assembler, result.gp(), RAX);
            }
            StoreTypeValue::I32Store => {
                Assembler::cmpxchgl(this as *mut Assembler, dst_op, value_reg);
                if result.gp().base.ne(RAX.base) {
                    Assembler::movl::<Register, Register>(this as *mut Assembler, result.gp(), RAX);
                }
            }
            StoreTypeValue::I64Store32 => {
                Assembler::cmpxchgl(this as *mut Assembler, dst_op, value_reg);
                // Zero extension.
                Assembler::movl::<Register, Register>(this as *mut Assembler, result.gp(), RAX);
            }
            StoreTypeValue::I64Store => {
                Assembler::cmpxchgq(this as *mut Assembler, dst_op, value_reg);
                if result.gp().base.ne(RAX.base) {
                    Assembler::movq::<Register, Register>(this as *mut Assembler, result.gp(), RAX);
                }
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn atomic_compare_exchange_tagged_pointer(
        this: *mut Self,
        mut dst_addr: Register,
        mut offset_reg: Register,
        offset_imm: usize,
        expected: LiftoffRegister,
        new_value: LiftoffRegister,
        result: LiftoffRegister,
        trapping_load_pc: *mut u32,
        mut pinned: LiftoffRegList,
    ) {
        offset_reg.base.ne(NO_REG.base);
        // "Save" the value to be stored as it is needed for the write barrier.
        let mut new_value_for_write_barrier = LiftoffRegList::set_liftoff_register(
            &raw mut pinned,
            Self::get_unused_register_reg_class(this, RegClass::GpReg, pinned),
        )
        .gp();
        Assembler::movq::<Register, Register>(this as *mut Assembler, new_value_for_write_barrier, new_value.gp());
        let mut value_reg = new_value.gp();
        // The cmpxchg instruction uses rax to store the old value of the
        // compare-exchange primitive. Therefore we have to spill the register and
        // move any use to another register.
        Self::clear_register(
            this,
            RAX,
            initializer_list::<*mut Register> {
                __begin: &[
                    &raw mut dst_addr,
                    &raw mut offset_reg,
                    &raw mut value_reg,
                    &raw mut new_value_for_write_barrier,
                ] as *const [*mut Register; 4] as *const *mut Register,
                __size: 4,
            },
            &raw mut pinned,
        );
        if expected.gp().base.ne(RAX.base) {
            Assembler::movq::<Register, Register>(this as *mut Assembler, RAX, expected.gp());
        }
        let dst_op = get_mem_op(this, dst_addr, offset_reg, offset_imm, ScaleFactor::times_1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        Assembler::lock(this as *mut Assembler);
        Assembler::cmpxchgl(this as *mut Assembler, dst_op, value_reg);
        if result.gp().base.ne(RAX.base) {
            Assembler::movl::<Register, Register>(this as *mut Assembler, result.gp(), RAX);
        }
        if !FlagValues::DISABLE_WRITE_BARRIERS.to_bool() {
            let mut done = Label::new();
            let distance = LabelDistance::Near;
            Assembler::j(this as *mut Assembler, Condition::not_equal, &raw mut done, distance);
            Self::emit_write_barrier(this, dst_addr, dst_op, new_value_for_write_barrier, pinned);
            Assembler::bind(this as *mut Assembler, &raw mut done);
        }
        // Pointer decompression needs to use an or instead of an add as
        // value_reg is a full pointer. If the expected value stored in rax matches
        // the expected value, rax is left unmodified which already contains a
        // decompressed pointer. Now, if result.gp() is rax, we don't emit the movl
        // above and result.gp() holds the full decompressed pointer and doing an
        // add here would decompress twice. Using an or means decompressing the
        // value if it isn't already decompressed but keeping it unmodified
        // otherwise.
        Assembler::orq_register::<Register>(this as *mut Assembler, result.gp(), PTR_COMPR_CAGE_BASE_REGISTER);
    }

    #[inline]
    pub unsafe fn atomic_fence(this: *mut Self, order: AtomicMemoryOrder) {
        if order == atomic_memory_order::SEQ_CST {
            Assembler::mfence(this as *mut Assembler);
        }
    }

    #[inline]
    pub unsafe fn pause(this: *mut Self) { Assembler::pause(this as *mut Assembler); }

    #[inline]
    pub unsafe fn load_caller_frame_slot(this: *mut Self, dst: LiftoffRegister, caller_slot_idx: u32, kind: ValueKind) {
        rt::local!(
            src = Operand::construct(RBP, SYSTEM_POINTER_SIZE.wrapping_mul((caller_slot_idx as i32).wrapping_add(1)))
        );
        load_from_stack(this, dst, *src, kind);
    }

    #[inline]
    pub unsafe fn store_caller_frame_slot(
        this: *mut Self,
        src: LiftoffRegister,
        caller_slot_idx: u32,
        kind: ValueKind,
    ) {
        rt::local!(
            dst = Operand::construct(RBP, SYSTEM_POINTER_SIZE.wrapping_mul((caller_slot_idx as i32).wrapping_add(1)))
        );
        store_to_memory_liftoff_register(this, *dst, src, kind);
    }

    #[inline]
    pub unsafe fn load_return_stack_slot(this: *mut Self, reg: LiftoffRegister, offset: i32, kind: ValueKind) {
        rt::local!(src = Operand::construct(RSP, offset));
        load_from_stack(this, reg, *src, kind);
    }

    #[inline]
    pub unsafe fn move_stack_value(this: *mut Self, dst_offset: u32, src_offset: u32, kind: ValueKind) {
        let dst = get_stack_slot(dst_offset as i32);
        let src = get_stack_slot(src_offset as i32);
        match Self::slot_size_for_type(kind) {
            4 => {
                Assembler::movl::<Register, Operand>(this as *mut Assembler, SCRATCH_REGISTER, src);
                Assembler::movl::<Operand, Register>(this as *mut Assembler, dst, SCRATCH_REGISTER);
            }
            8 => {
                Assembler::movq::<Register, Operand>(this as *mut Assembler, SCRATCH_REGISTER, src);
                Assembler::movq::<Operand, Register>(this as *mut Assembler, dst, SCRATCH_REGISTER);
            }
            16 => {
                SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
                    this as *mut SharedMacroAssemblerBase,
                    SCRATCH_DOUBLE_REG,
                    src,
                );
                SharedMacroAssemblerBase::movdqu::<Operand, XMMRegister>(
                    this as *mut SharedMacroAssemblerBase,
                    dst,
                    SCRATCH_DOUBLE_REG,
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn move_(this: *mut Self, dst: Register, src: Register, kind: ValueKind) {
        if matches!(kind, ValueKind::I32) {
            Assembler::movl::<Register, Register>(this as *mut Assembler, dst, src);
        } else {
            Assembler::movq::<Register, Register>(this as *mut Assembler, dst, src);
        }
    }

    #[inline]
    pub unsafe fn move_xmm_register(this: *mut Self, dst: XMMRegister, src: XMMRegister, kind: ValueKind) {
        if matches!(kind, ValueKind::F32) {
            SharedMacroAssemblerBase::movss_xmm_register(this as *mut SharedMacroAssemblerBase, dst, src);
        } else if matches!(kind, ValueKind::F64) {
            SharedMacroAssemblerBase::movsd_xmm_register(this as *mut SharedMacroAssemblerBase, dst, src);
        } else {
            SharedMacroAssemblerBase::movapd(this as *mut SharedMacroAssemblerBase, dst, src);
        }
    }

    #[inline]
    pub unsafe fn spill_i32_liftoff_register(this: *mut Self, offset: i32, reg: LiftoffRegister, kind: ValueKind) {
        Self::record_used_spill_offset(this, offset);
        let dst = get_stack_slot(offset);
        match kind {
            ValueKind::I32 => {
                Assembler::movl::<Operand, Register>(this as *mut Assembler, dst, reg.gp());
            }
            ValueKind::I64 | ValueKind::RefNull | ValueKind::Ref => {
                Assembler::movq::<Operand, Register>(this as *mut Assembler, dst, reg.gp());
            }
            ValueKind::F32 => {
                SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
                    this as *mut SharedMacroAssemblerBase,
                    dst,
                    reg.fp(),
                );
            }
            ValueKind::F64 => {
                SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
                    this as *mut SharedMacroAssemblerBase,
                    dst,
                    reg.fp(),
                );
            }
            ValueKind::S128 => {
                SharedMacroAssemblerBase::movdqu::<Operand, XMMRegister>(
                    this as *mut SharedMacroAssemblerBase,
                    dst,
                    reg.fp(),
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn spill_i32(this: *mut Self, offset: i32, value: WasmValue) {
        Self::record_used_spill_offset(this, offset);
        let dst = get_stack_slot(offset);
        match WasmValue::type_(&raw const value).base.kind() {
            ValueKind::I32 => {
                Assembler::movl::<Operand, Immediate>(
                    this as *mut Assembler,
                    dst,
                    Immediate::new(WasmValue::to_i32(&raw const value)),
                );
            }
            ValueKind::F32 => {
                Assembler::movl::<Operand, Immediate>(
                    this as *mut Assembler,
                    dst,
                    Immediate::new(WasmValue::to_f32_boxed(&raw const value).get_bits() as i32),
                );
            }
            ValueKind::I64 | ValueKind::F64 => {
                let val64 = if matches!(WasmValue::type_(&raw const value).base.kind(), ValueKind::I64) {
                    WasmValue::to_i64(&raw const value) as usize
                } else {
                    WasmValue::to_f64_boxed(&raw const value).get_bits()
                } as isize;
                if is_int32(val64) {
                    // Sign extend low word.
                    Assembler::movq::<Operand, Immediate>(this as *mut Assembler, dst, Immediate::new(val64 as i32));
                } else if is_uint32_isize(val64) {
                    // Zero extend low word.
                    Assembler::movl::<Register, Immediate>(
                        this as *mut Assembler,
                        SCRATCH_REGISTER,
                        Immediate::new(val64 as i32),
                    );
                    Assembler::movq::<Operand, Register>(this as *mut Assembler, dst, SCRATCH_REGISTER);
                } else {
                    Assembler::movq_register(this as *mut Assembler, SCRATCH_REGISTER, val64);
                    Assembler::movq::<Operand, Register>(this as *mut Assembler, dst, SCRATCH_REGISTER);
                }
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn fill(this: *mut Self, reg: LiftoffRegister, offset: i32, kind: ValueKind) {
        load_from_stack(this, reg, get_stack_slot(offset), kind);
    }

    /// Only used on 32-bit systems: Fill a register from a "half stack slot", i.e.
    /// 4 bytes on the stack holding half of a 64-bit value.
    #[inline]
    pub unsafe fn fill_i64_half(this: *mut Self, p1: Register, offset: i32, p3: RegPairHalf) { unreachable!() }

    #[inline]
    pub unsafe fn fill_stack_slots_with_zero(this: *mut Self, start: i32, size: i32) {
        Self::record_used_spill_offset(this, start.wrapping_add(size));
        if size <= 3 * Self::STACK_SLOT_SIZE {
            // Special straight-line code for up to three slots
            // (7-10 bytes per slot: REX C7 <1-4 bytes op> <4 bytes imm>),
            // And a movd (6-9 byte) when size % 8 != 0;
            let mut remainder = size as u32;
            while remainder >= Self::STACK_SLOT_SIZE as u32 {
                Assembler::movq::<Operand, Immediate>(
                    this as *mut Assembler,
                    get_stack_slot(start.wrapping_add(remainder as i32)),
                    Immediate::new(0),
                );
                remainder -= Self::STACK_SLOT_SIZE as u32;
            }
            if remainder != 0 {
                Assembler::movl::<Operand, Immediate>(
                    this as *mut Assembler,
                    get_stack_slot(start.wrapping_add(remainder as i32)),
                    Immediate::new(0),
                );
            }
        } else {
            // General case for bigger counts.
            // This sequence takes 19-22 bytes (3 for pushes, 4-7 for lea, 2 for xor, 5
            // for mov, 2 for repstosl, 3 for pops).
            Assembler::pushq(this as *mut Assembler, RAX);
            Assembler::pushq(this as *mut Assembler, RCX);
            Assembler::pushq(this as *mut Assembler, RDI);
            Assembler::leaq(this as *mut Assembler, RDI, get_stack_slot(start.wrapping_add(size)));
            Assembler::xorl_register::<Register>(this as *mut Assembler, RAX, RAX);
            // Convert size (bytes) to doublewords (4-bytes).
            Assembler::movl::<Register, Immediate>(this as *mut Assembler, RCX, Immediate::new(size / 4));
            Assembler::repstosl(this as *mut Assembler);
            Assembler::popq(this as *mut Assembler, RDI);
            Assembler::popq(this as *mut Assembler, RCX);
            Assembler::popq(this as *mut Assembler, RAX);
        }
    }

    #[inline]
    pub unsafe fn load_spill_address(this: *mut Self, dst: Register, offset: i32, p3: ValueKind) {
        Assembler::leaq(this as *mut Assembler, dst, get_stack_slot(offset));
    }

    #[inline]
    pub unsafe fn emit_trace_instruction(this: *mut Self, markid: u32) {
        Assembler::emit_trace_instruction(this as *mut Assembler, Immediate::new(markid as i32));
    }

    /// i32 binops.
    #[inline]
    pub unsafe fn emit_i32_add(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        if lhs.base.ne(dst.base) {
            Assembler::leal(this as *mut Assembler, dst, {
                rt::local!(v = Operand::construct_with_index(lhs, rhs, ScaleFactor::times_1, 0));
                *v
            });
        } else {
            Assembler::addl::<Register, Register>(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_i32_addi(this: *mut Self, dst: Register, lhs: Register, imm: i32) {
        if lhs.base.ne(dst.base) {
            Assembler::leal(this as *mut Assembler, dst, {
                rt::local!(v = Operand::construct(lhs, imm));
                *v
            });
        } else {
            Assembler::addl::<Register, Immediate>(this as *mut Assembler, dst, Immediate::new(imm));
        }
    }

    #[inline]
    pub unsafe fn emit_i32_sub(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        if dst.base.ne(rhs.base) {
            // Default path.
            if dst.base.ne(lhs.base) {
                Assembler::movl::<Register, Register>(this as *mut Assembler, dst, lhs);
            }
            Assembler::subl::<Register, Register>(this as *mut Assembler, dst, rhs);
        } else if lhs.base.eq(rhs.base) {
            // Degenerate case.
            Assembler::xorl_register::<Register>(this as *mut Assembler, dst, dst);
        } else {
            // Emit {dst = lhs + -rhs} if dst == rhs.
            Assembler::negl(this as *mut Assembler, dst);
            Assembler::addl::<Register, Register>(this as *mut Assembler, dst, lhs);
        }
    }

    #[inline]
    pub unsafe fn emit_i32_subi(this: *mut Self, dst: Register, lhs: Register, imm: i32) {
        if dst.base.ne(lhs.base) {
            Assembler::leal(this as *mut Assembler, dst, {
                rt::local!(v = Operand::construct(lhs, negate_with_wraparound(imm)));
                *v
            });
        } else {
            Assembler::subl::<Register, Immediate>(this as *mut Assembler, dst, Immediate::new(imm));
        }
    }
}

pub unsafe fn emit_commutative_bin_op_andl(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.eq(rhs.base) {
        Assembler::andl_register::<Register>(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.ne(lhs.base) {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, dst, lhs);
        }
        Assembler::andl_register::<Register>(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_andq(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.eq(rhs.base) {
        Assembler::andq_register::<Register>(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.ne(lhs.base) {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, dst, lhs);
        }
        Assembler::andq_register::<Register>(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_imull(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.eq(rhs.base) {
        Assembler::imull_register_with_ps_register(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.ne(lhs.base) {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, dst, lhs);
        }
        Assembler::imull_register_with_ps_register(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_imulq(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.eq(rhs.base) {
        Assembler::imulq_register_with_ps_register(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.ne(lhs.base) {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, dst, lhs);
        }
        Assembler::imulq_register_with_ps_register(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_orl(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.eq(rhs.base) {
        Assembler::orl_register::<Register>(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.ne(lhs.base) {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, dst, lhs);
        }
        Assembler::orl_register::<Register>(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_orq(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.eq(rhs.base) {
        Assembler::orq_register::<Register>(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.ne(lhs.base) {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, dst, lhs);
        }
        Assembler::orq_register::<Register>(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_xorl(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.eq(rhs.base) {
        Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.ne(lhs.base) {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, dst, lhs);
        }
        Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_xorq(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.eq(rhs.base) {
        Assembler::xorq_register::<Register>(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.ne(lhs.base) {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, dst, lhs);
        }
        Assembler::xorq_register::<Register>(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn emit_commutative_bin_op_imm_andl(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, imm: i32) {
    if dst.base.ne(lhs.base) {
        Assembler::movl::<Register, Register>(assm as *mut Assembler, dst, lhs);
    }
    Assembler::andl_register::<Immediate>(assm as *mut Assembler, dst, Immediate::new(imm));
}

pub unsafe fn emit_commutative_bin_op_imm_andq(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, imm: i32) {
    if dst.base.ne(lhs.base) {
        Assembler::movq::<Register, Register>(assm as *mut Assembler, dst, lhs);
    }
    Assembler::andq_register::<Immediate>(assm as *mut Assembler, dst, Immediate::new(imm));
}

pub unsafe fn emit_commutative_bin_op_imm_orl(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, imm: i32) {
    if dst.base.ne(lhs.base) {
        Assembler::movl::<Register, Register>(assm as *mut Assembler, dst, lhs);
    }
    Assembler::orl_register::<Immediate>(assm as *mut Assembler, dst, Immediate::new(imm));
}

pub unsafe fn emit_commutative_bin_op_imm_orq(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, imm: i32) {
    if dst.base.ne(lhs.base) {
        Assembler::movq::<Register, Register>(assm as *mut Assembler, dst, lhs);
    }
    Assembler::orq_register::<Immediate>(assm as *mut Assembler, dst, Immediate::new(imm));
}

pub unsafe fn emit_commutative_bin_op_imm_xorl(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, imm: i32) {
    if dst.base.ne(lhs.base) {
        Assembler::movl::<Register, Register>(assm as *mut Assembler, dst, lhs);
    }
    Assembler::xorl_register::<Immediate>(assm as *mut Assembler, dst, Immediate::new(imm));
}

pub unsafe fn emit_commutative_bin_op_imm_xorq(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, imm: i32) {
    if dst.base.ne(lhs.base) {
        Assembler::movq::<Register, Register>(assm as *mut Assembler, dst, lhs);
    }
    Assembler::xorq_register::<Immediate>(assm as *mut Assembler, dst, Immediate::new(imm));
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i32_mul(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        emit_commutative_bin_op_imull(this, dst, lhs, rhs);
    }

    // Some architectures need certain fixed registers to be available for
    // division instructions. We need the ability to spill them before freezing
    // the cache state.

    #[inline]
    pub unsafe fn spill_div_registers(this: *mut Self) { Self::spill_registers(this, RAX, RDX); }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DivOrRem {
    Div,
    Rem,
}

pub unsafe fn emit_int_div_or_rem<const DIV_OR_REM: u8, const N: i8>(
    assm: *mut LiftoffAssembler,
    dst: Register,
    lhs: Register,
    mut rhs: Register,
    trap_div_by_zero: *mut Label,
    trap_div_unrepresentable: *mut Label,
) {
    let needs_unrepresentable_check = DIV_OR_REM as u8 == DivOrRem::Div as u8;
    let special_case_minus_1 = DIV_OR_REM as u8 == DivOrRem::Rem as u8;
    // For division, the lhs is always taken from {rdx:rax}. Callers need to
    // make sure these registers are unused. If {rhs} is stored in one of them,
    // move it to another temporary register.
    if rhs.base.eq(RAX.base) || rhs.base.eq(RDX.base) {
        iop!(SCRATCH_REGISTER, rhs, assm);
        rhs = SCRATCH_REGISTER;
    }
    // Check for division by zero.
    if size_of::<i32>() == 4 {
        Assembler::testl::<Register, Register>(assm as *mut Assembler, rhs, rhs);
    } else {
        Assembler::testq_register::<Register>(assm as *mut Assembler, rhs, rhs);
    }
    Assembler::j(assm as *mut Assembler, Condition::zero, trap_div_by_zero, LabelDistance::Far);
    let mut done = Label::new();
    if needs_unrepresentable_check {
        // Check for {MIN_INT / -1}. This is unrepresentable.
        let mut do_div = Label::new();
        if size_of::<i32>() == 4 {
            Assembler::cmpl::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j(assm as *mut Assembler, Condition::not_equal, &raw mut do_div, LabelDistance::Far);
        // {lhs} is min int if {lhs - 1} overflows.
        if size_of::<i32>() == 4 {
            Assembler::cmpl::<Register, Immediate>(assm as *mut Assembler, lhs, Immediate::new(1));
        } else {
            Assembler::cmpq::<Register, Immediate>(assm as *mut Assembler, lhs, Immediate::new(1));
        }
        Assembler::j(assm as *mut Assembler, Condition::overflow, trap_div_unrepresentable, LabelDistance::Far);
        Assembler::bind(assm as *mut Assembler, &raw mut do_div);
    } else if special_case_minus_1 {
        // {lhs % -1} is always 0 (needs to be special cased because {MIN_INT / -1}
        // cannot be computed).
        let mut do_rem = Label::new();
        if size_of::<i32>() == 4 {
            Assembler::cmpl::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j(assm as *mut Assembler, Condition::not_equal, &raw mut do_rem, LabelDistance::Far);
        // clang-format off
        // (conflicts with presubmit checks because it is confused about "xor")
        if size_of::<i32>() == 4 {
            Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, dst);
        } else {
            Assembler::xorq_register::<Register>(assm as *mut Assembler, dst, dst);
        }
        // clang-format on
        Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
        Assembler::bind(assm as *mut Assembler, &raw mut do_rem);
    }
    // Now move {lhs} into {eax}, then zero-extend or sign-extend into {edx}, then
    // do the division.
    if lhs.base.ne(RAX.base) {
        iop!(RAX, lhs, assm);
    }
    // i32
    Assembler::cdq(assm as *mut Assembler);
    Assembler::idivl(assm as *mut Assembler, rhs);
    // Move back the result (in {eax} or {edx}) into the {dst} register.
    let result_reg = Register { base: RegisterBase::<Register> { reg_code: N, _of: std::marker::PhantomData } };
    if dst.base.ne(result_reg.base) {
        iop!(dst, result_reg, assm);
    }
    if special_case_minus_1 {
        Assembler::bind(assm as *mut Assembler, &raw mut done);
    }
}

pub unsafe fn emit_int_div_or_rem_isize<const DIV_OR_REM: u8, const N: i8>(
    assm: *mut LiftoffAssembler,
    dst: Register,
    lhs: Register,
    mut rhs: Register,
    trap_div_by_zero: *mut Label,
    trap_div_unrepresentable: *mut Label,
) {
    let needs_unrepresentable_check = DIV_OR_REM as u8 == DivOrRem::Div as u8;
    let special_case_minus_1 = DIV_OR_REM as u8 == DivOrRem::Rem as u8;
    // For division, the lhs is always taken from {rdx:rax}. Callers need to
    // make sure these registers are unused. If {rhs} is stored in one of them,
    // move it to another temporary register.
    if rhs.base.eq(RAX.base) || rhs.base.eq(RDX.base) {
        if size_of::<isize>() == 4 {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, rhs);
        } else {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, rhs);
        }
        rhs = SCRATCH_REGISTER;
    }
    // Check for division by zero.
    if size_of::<isize>() == 4 {
        Assembler::testl::<Register, Register>(assm as *mut Assembler, rhs, rhs);
    } else {
        Assembler::testq_register::<Register>(assm as *mut Assembler, rhs, rhs);
    }
    Assembler::j(assm as *mut Assembler, Condition::zero, trap_div_by_zero, LabelDistance::Far);
    let mut done = Label::new();
    if needs_unrepresentable_check {
        // Check for {MIN_INT / -1}. This is unrepresentable.
        let mut do_div = Label::new();
        if size_of::<isize>() == 4 {
            Assembler::cmpl::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j(assm as *mut Assembler, Condition::not_equal, &raw mut do_div, LabelDistance::Far);
        // {lhs} is min int if {lhs - 1} overflows.
        if size_of::<isize>() == 4 {
            Assembler::cmpl::<Register, Immediate>(assm as *mut Assembler, lhs, Immediate::new(1));
        } else {
            Assembler::cmpq::<Register, Immediate>(assm as *mut Assembler, lhs, Immediate::new(1));
        }
        Assembler::j(assm as *mut Assembler, Condition::overflow, trap_div_unrepresentable, LabelDistance::Far);
        Assembler::bind(assm as *mut Assembler, &raw mut do_div);
    } else if special_case_minus_1 {
        // {lhs % -1} is always 0 (needs to be special cased because {MIN_INT / -1}
        // cannot be computed).
        let mut do_rem = Label::new();
        if size_of::<isize>() == 4 {
            Assembler::cmpl::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j(assm as *mut Assembler, Condition::not_equal, &raw mut do_rem, LabelDistance::Far);
        // clang-format off
        // (conflicts with presubmit checks because it is confused about "xor")
        if size_of::<isize>() == 4 {
            Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, dst);
        } else {
            Assembler::xorq_register::<Register>(assm as *mut Assembler, dst, dst);
        }
        // clang-format on
        Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
        Assembler::bind(assm as *mut Assembler, &raw mut do_rem);
    }
    // Now move {lhs} into {eax}, then zero-extend or sign-extend into {edx}, then
    // do the division.
    if lhs.base.ne(RAX.base) {
        if size_of::<isize>() == 4 {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, RAX, lhs);
        } else {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, RAX, lhs);
        }
    }
    // i64
    Assembler::cqo(assm as *mut Assembler);
    Assembler::idivq(assm as *mut Assembler, rhs);
    // Move back the result (in {eax} or {edx}) into the {dst} register.
    let result_reg = Register { base: RegisterBase::<Register> { reg_code: N, _of: std::marker::PhantomData } };
    if dst.base.ne(result_reg.base) {
        if size_of::<isize>() == 4 {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, dst, result_reg);
        } else {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, dst, result_reg);
        }
    }
    if special_case_minus_1 {
        Assembler::bind(assm as *mut Assembler, &raw mut done);
    }
}

pub unsafe fn emit_int_div_or_rem_u32<const N: i8>(
    assm: *mut LiftoffAssembler,
    dst: Register,
    lhs: Register,
    mut rhs: Register,
    trap_div_by_zero: *mut Label,
    trap_div_unrepresentable: *mut Label,
) {
    let needs_unrepresentable_check = false;
    let special_case_minus_1 = false;
    // For division, the lhs is always taken from {rdx:rax}. Callers need to
    // make sure these registers are unused. If {rhs} is stored in one of them,
    // move it to another temporary register.
    if rhs.base.eq(RAX.base) || rhs.base.eq(RDX.base) {
        if size_of::<u32>() == 4 {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, rhs);
        } else {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, rhs);
        }
        rhs = SCRATCH_REGISTER;
    }
    // Check for division by zero.
    if size_of::<u32>() == 4 {
        Assembler::testl::<Register, Register>(assm as *mut Assembler, rhs, rhs);
    } else {
        Assembler::testq_register::<Register>(assm as *mut Assembler, rhs, rhs);
    }
    Assembler::j(assm as *mut Assembler, Condition::zero, trap_div_by_zero, LabelDistance::Far);
    let mut done = Label::new();
    if needs_unrepresentable_check {
        // Check for {MIN_INT / -1}. This is unrepresentable.
        let mut do_div = Label::new();
        if size_of::<u32>() == 4 {
            Assembler::cmpl::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j(assm as *mut Assembler, Condition::not_equal, &raw mut do_div, LabelDistance::Far);
        // {lhs} is min int if {lhs - 1} overflows.
        if size_of::<u32>() == 4 {
            Assembler::cmpl::<Register, Immediate>(assm as *mut Assembler, lhs, Immediate::new(1));
        } else {
            Assembler::cmpq::<Register, Immediate>(assm as *mut Assembler, lhs, Immediate::new(1));
        }
        Assembler::j(assm as *mut Assembler, Condition::overflow, trap_div_unrepresentable, LabelDistance::Far);
        Assembler::bind(assm as *mut Assembler, &raw mut do_div);
    } else if special_case_minus_1 {
        // {lhs % -1} is always 0 (needs to be special cased because {MIN_INT / -1}
        // cannot be computed).
        let mut do_rem = Label::new();
        if size_of::<u32>() == 4 {
            Assembler::cmpl::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j(assm as *mut Assembler, Condition::not_equal, &raw mut do_rem, LabelDistance::Far);
        // clang-format off
        // (conflicts with presubmit checks because it is confused about "xor")
        if size_of::<u32>() == 4 {
            Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, dst);
        } else {
            Assembler::xorq_register::<Register>(assm as *mut Assembler, dst, dst);
        }
        // clang-format on
        Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
        Assembler::bind(assm as *mut Assembler, &raw mut do_rem);
    }
    // Now move {lhs} into {eax}, then zero-extend or sign-extend into {edx}, then
    // do the division.
    if lhs.base.ne(RAX.base) {
        if size_of::<u32>() == 4 {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, RAX, lhs);
        } else {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, RAX, lhs);
        }
    }
    // u32
    Assembler::xorl_register::<Register>(assm as *mut Assembler, RDX, RDX);
    Assembler::divl(assm as *mut Assembler, rhs);
    // Move back the result (in {eax} or {edx}) into the {dst} register.
    let result_reg = Register { base: RegisterBase::<Register> { reg_code: N, _of: std::marker::PhantomData } };
    if dst.base.ne(result_reg.base) {
        if size_of::<u32>() == 4 {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, dst, result_reg);
        } else {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, dst, result_reg);
        }
    }
    if special_case_minus_1 {
        Assembler::bind(assm as *mut Assembler, &raw mut done);
    }
}

pub unsafe fn emit_int_div_or_rem_usize<const N: i8>(
    assm: *mut LiftoffAssembler,
    dst: Register,
    lhs: Register,
    mut rhs: Register,
    trap_div_by_zero: *mut Label,
    trap_div_unrepresentable: *mut Label,
) {
    let needs_unrepresentable_check = false;
    let special_case_minus_1 = false;
    // For division, the lhs is always taken from {rdx:rax}. Callers need to
    // make sure these registers are unused. If {rhs} is stored in one of them,
    // move it to another temporary register.
    if rhs.base.eq(RAX.base) || rhs.base.eq(RDX.base) {
        if size_of::<usize>() == 4 {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, rhs);
        } else {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, rhs);
        }
        rhs = SCRATCH_REGISTER;
    }
    // Check for division by zero.
    if size_of::<usize>() == 4 {
        Assembler::testl::<Register, Register>(assm as *mut Assembler, rhs, rhs);
    } else {
        Assembler::testq_register::<Register>(assm as *mut Assembler, rhs, rhs);
    }
    Assembler::j(assm as *mut Assembler, Condition::zero, trap_div_by_zero, LabelDistance::Far);
    let mut done = Label::new();
    if needs_unrepresentable_check {
        // Check for {MIN_INT / -1}. This is unrepresentable.
        let mut do_div = Label::new();
        if size_of::<usize>() == 4 {
            Assembler::cmpl::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j(assm as *mut Assembler, Condition::not_equal, &raw mut do_div, LabelDistance::Far);
        // {lhs} is min int if {lhs - 1} overflows.
        if size_of::<usize>() == 4 {
            Assembler::cmpl::<Register, Immediate>(assm as *mut Assembler, lhs, Immediate::new(1));
        } else {
            Assembler::cmpq::<Register, Immediate>(assm as *mut Assembler, lhs, Immediate::new(1));
        }
        Assembler::j(assm as *mut Assembler, Condition::overflow, trap_div_unrepresentable, LabelDistance::Far);
        Assembler::bind(assm as *mut Assembler, &raw mut do_div);
    } else if special_case_minus_1 {
        // {lhs % -1} is always 0 (needs to be special cased because {MIN_INT / -1}
        // cannot be computed).
        let mut do_rem = Label::new();
        if size_of::<usize>() == 4 {
            Assembler::cmpl::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq::<Register, Immediate>(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j(assm as *mut Assembler, Condition::not_equal, &raw mut do_rem, LabelDistance::Far);
        // clang-format off
        // (conflicts with presubmit checks because it is confused about "xor")
        if size_of::<usize>() == 4 {
            Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, dst);
        } else {
            Assembler::xorq_register::<Register>(assm as *mut Assembler, dst, dst);
        }
        // clang-format on
        Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
        Assembler::bind(assm as *mut Assembler, &raw mut do_rem);
    }
    // Now move {lhs} into {eax}, then zero-extend or sign-extend into {edx}, then
    // do the division.
    if lhs.base.ne(RAX.base) {
        if size_of::<usize>() == 4 {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, RAX, lhs);
        } else {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, RAX, lhs);
        }
    }
    // u64
    Assembler::xorq_register::<Register>(assm as *mut Assembler, RDX, RDX);
    Assembler::divq(assm as *mut Assembler, rhs);
    // Move back the result (in {eax} or {edx}) into the {dst} register.
    let result_reg = Register { base: RegisterBase::<Register> { reg_code: N, _of: std::marker::PhantomData } };
    if dst.base.ne(result_reg.base) {
        if size_of::<usize>() == 4 {
            Assembler::movl::<Register, Register>(assm as *mut Assembler, dst, result_reg);
        } else {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, dst, result_reg);
        }
    }
    if special_case_minus_1 {
        Assembler::bind(assm as *mut Assembler, &raw mut done);
    }
}

macro_rules! iop {
    ($a:expr, $a_2:expr, $assm:expr) => {
        if size_of::<i32>() == 4 {
            crate::src::codegen::x64::assembler_x64::Assembler::movl::<
                crate::src::codegen::x64::register_x64::Register,
                crate::src::codegen::x64::register_x64::Register,
            >($assm as *mut crate::src::codegen::x64::assembler_x64::Assembler, $a, $a_2);
        } else {
            crate::src::codegen::x64::assembler_x64::Assembler::movq::<
                crate::src::codegen::x64::register_x64::Register,
                crate::src::codegen::x64::register_x64::Register,
            >($assm as *mut crate::src::codegen::x64::assembler_x64::Assembler, $a, $a_2);
        }
    };
}
pub(crate) use iop;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i32_divs(
        this: *mut Self,
        dst: Register,
        lhs: Register,
        rhs: Register,
        trap_div_by_zero: *mut Label,
        trap_div_unrepresentable: *mut Label,
    ) {
        emit_int_div_or_rem::<{ DivOrRem::Div as u8 }, 0>(
            this,
            dst,
            lhs,
            rhs,
            trap_div_by_zero,
            trap_div_unrepresentable,
        );
    }

    #[inline]
    pub unsafe fn emit_i32_divu(
        this: *mut Self,
        dst: Register,
        lhs: Register,
        rhs: Register,
        trap_div_by_zero: *mut Label,
    ) {
        emit_int_div_or_rem_u32::<0>(this, dst, lhs, rhs, trap_div_by_zero, std::ptr::null_mut::<Label>());
    }

    #[inline]
    pub unsafe fn emit_i32_rems(
        this: *mut Self,
        dst: Register,
        lhs: Register,
        rhs: Register,
        trap_div_by_zero: *mut Label,
    ) {
        emit_int_div_or_rem::<{ DivOrRem::Rem as u8 }, 2>(
            this,
            dst,
            lhs,
            rhs,
            trap_div_by_zero,
            std::ptr::null_mut::<Label>(),
        );
    }

    #[inline]
    pub unsafe fn emit_i32_remu(
        this: *mut Self,
        dst: Register,
        lhs: Register,
        rhs: Register,
        trap_div_by_zero: *mut Label,
    ) {
        emit_int_div_or_rem_u32::<2>(this, dst, lhs, rhs, trap_div_by_zero, std::ptr::null_mut::<Label>());
    }

    #[inline]
    pub unsafe fn emit_i32_and(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        emit_commutative_bin_op_andl(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32_andi(this: *mut Self, dst: Register, lhs: Register, imm: i32) {
        emit_commutative_bin_op_imm_andl(this, dst, lhs, imm);
    }

    #[inline]
    pub unsafe fn emit_i32_or(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        emit_commutative_bin_op_orl(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32_ori(this: *mut Self, dst: Register, lhs: Register, imm: i32) {
        emit_commutative_bin_op_imm_orl(this, dst, lhs, imm);
    }

    #[inline]
    pub unsafe fn emit_i32_xor(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        emit_commutative_bin_op_xorl(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32_xori(this: *mut Self, dst: Register, lhs: Register, imm: i32) {
        emit_commutative_bin_op_imm_xorl(this, dst, lhs, imm);
    }
}

#[inline]
pub unsafe fn emit_shift_operation<const KIND: u8>(
    assm: *mut LiftoffAssembler,
    dst: Register,
    mut src: Register,
    amount: Register,
    emit_shift: rt::MemberFn,
) {
    // If dst is rcx, compute into the scratch register first, then move to rcx.
    if dst.base.eq(RCX.base) {
        LiftoffAssembler::move_(assm, SCRATCH_REGISTER, src, ValueKind::value_kind(KIND));
        if amount.base.ne(RCX.base) {
            LiftoffAssembler::move_(assm, RCX, amount, ValueKind::value_kind(KIND));
        }
        emit_shift.get::<unsafe fn(*mut Assembler, u8), _>(assm as *mut Assembler)(
            emit_shift.adjust(assm as *mut Assembler),
            rt::same_bytes(SCRATCH_REGISTER),
        );
        LiftoffAssembler::move_(assm, RCX, SCRATCH_REGISTER, ValueKind::value_kind(KIND));
        return;
    }
    // Move amount into rcx. If rcx is in use, move its content into the scratch
    // register. If src is rcx, src is now the scratch register.
    let mut use_scratch = false;
    if amount.base.ne(RCX.base) {
        use_scratch = src.base.eq(RCX.base)
            || CacheState::is_used(LiftoffAssembler::cache_state(assm), LiftoffRegister::new(RCX));
        if use_scratch {
            Assembler::movq::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, RCX);
        }
        if src.base.eq(RCX.base) {
            src = SCRATCH_REGISTER;
        }
        LiftoffAssembler::move_(assm, RCX, amount, ValueKind::value_kind(KIND));
    }
    // Do the actual shift.
    if dst.base.ne(src.base) {
        LiftoffAssembler::move_(assm, dst, src, ValueKind::value_kind(KIND));
    }
    emit_shift.get::<unsafe fn(*mut Assembler, u8), _>(assm as *mut Assembler)(
        emit_shift.adjust(assm as *mut Assembler),
        rt::same_bytes(dst),
    );
    // Restore rcx if needed.
    if use_scratch {
        Assembler::movq::<Register, Register>(assm as *mut Assembler, RCX, SCRATCH_REGISTER);
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i32_shl(this: *mut Self, dst: Register, src: Register, amount: Register) {
        emit_shift_operation::<{ ValueKind::I32 as u8 }>(
            this,
            dst,
            src,
            amount,
            rt::MemberFn::new(Assembler::shll_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i32_shli(this: *mut Self, dst: Register, src: Register, amount: i32) {
        if dst.base.ne(src.base) {
            Assembler::movl::<Register, Register>(this as *mut Assembler, dst, src);
        }
        Assembler::shll_register(this as *mut Assembler, dst, Immediate::new(amount & 31));
    }

    #[inline]
    pub unsafe fn emit_i32_sar(this: *mut Self, dst: Register, src: Register, amount: Register) {
        emit_shift_operation::<{ ValueKind::I32 as u8 }>(
            this,
            dst,
            src,
            amount,
            rt::MemberFn::new(Assembler::sarl_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i32_sari(this: *mut Self, dst: Register, src: Register, amount: i32) {
        if dst.base.ne(src.base) {
            Assembler::movl::<Register, Register>(this as *mut Assembler, dst, src);
        }
        Assembler::sarl_register(this as *mut Assembler, dst, Immediate::new(amount & 31));
    }

    #[inline]
    pub unsafe fn emit_i32_shr(this: *mut Self, dst: Register, src: Register, amount: Register) {
        emit_shift_operation::<{ ValueKind::I32 as u8 }>(
            this,
            dst,
            src,
            amount,
            rt::MemberFn::new(Assembler::shrl_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i32_shri(this: *mut Self, dst: Register, src: Register, amount: i32) {
        if dst.base.ne(src.base) {
            Assembler::movl::<Register, Register>(this as *mut Assembler, dst, src);
        }
        Assembler::shrl_register(this as *mut Assembler, dst, Immediate::new(amount & 31));
    }

    /// i32 unops.
    #[inline]
    pub unsafe fn emit_i32_clz(this: *mut Self, dst: Register, src: Register) {
        MacroAssembler::lzcntl(this as *mut MacroAssembler, dst, src);
    }

    #[inline]
    pub unsafe fn emit_i32_ctz(this: *mut Self, dst: Register, src: Register) {
        MacroAssembler::tzcntl(this as *mut MacroAssembler, dst, src);
    }

    #[inline]
    pub unsafe fn emit_i32_popcnt(this: *mut Self, dst: Register, src: Register) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::POPCNT) {
            return false;
        }
        Assembler::popcntl(this as *mut Assembler, dst, src);
        true
    }

    /// i64 binops.
    /// Most variants taking an immediate as second input only need to support
    /// 32-bit immediates, because that't the only type of constant we track.
    /// Some (like addition) are also called in other situation where we can have
    /// bigger immediates. In that case we type the immediate as int64_t.
    #[inline]
    pub unsafe fn emit_i64_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        if lhs.gp().base.ne(dst.gp().base) {
            Assembler::leaq(this as *mut Assembler, dst.gp(), {
                rt::local!(v = Operand::construct_with_index(lhs.gp(), rhs.gp(), ScaleFactor::times_1, 0));
                *v
            });
        } else {
            Assembler::addq::<Register, Register>(this as *mut Assembler, dst.gp(), rhs.gp());
        }
    }

    #[inline]
    pub unsafe fn emit_i64_addi(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: isize) {
        if !is_int32(imm) {
            MacroAssembler::move_(this as *mut MacroAssembler, SCRATCH_REGISTER, imm);
            if lhs.gp().base.eq(dst.gp().base) {
                Assembler::addq::<Register, Register>(this as *mut Assembler, dst.gp(), SCRATCH_REGISTER);
            } else {
                Assembler::leaq(this as *mut Assembler, dst.gp(), {
                    rt::local!(v = Operand::construct_with_index(lhs.gp(), SCRATCH_REGISTER, ScaleFactor::times_1, 0));
                    *v
                });
            }
        } else if lhs.gp().base.eq(dst.gp().base) {
            Assembler::addq::<Register, Immediate>(this as *mut Assembler, dst.gp(), Immediate::new(imm as i32));
        } else {
            Assembler::leaq(this as *mut Assembler, dst.gp(), {
                rt::local!(v = Operand::construct(lhs.gp(), imm as i32));
                *v
            });
        }
    }
}

pub unsafe fn emit_i64_mul_wide_imulq(assm: *mut LiftoffAssembler) {
    let lrax = LiftoffRegister::new(RAX);
    let lrdx = LiftoffRegister::new(RDX);
    // For simplicity, force the input into rdx (the explicit input to the
    // multiply). We have to free up rdx anyway because the machine instruction
    // will overwrite it.
    LiftoffAssembler::pop_to_fixed_register(assm, lrdx);
    LiftoffAssembler::pop_to_fixed_register(assm, lrax);
    // pop_to_fixed_register can return without spilling the register.
    LiftoffAssembler::spill_registers(assm, RAX, RDX);
    // lhs = rax is implicit. Result is in [rdx:rax].
    Assembler::imulq_register(assm as *mut Assembler, RDX);
    LiftoffAssembler::push_register(assm, ValueKind::I64, lrax);
    LiftoffAssembler::push_register(assm, ValueKind::I64, lrdx);
}

pub unsafe fn emit_i64_mul_wide_mulq(assm: *mut LiftoffAssembler) {
    let lrax = LiftoffRegister::new(RAX);
    let lrdx = LiftoffRegister::new(RDX);
    // For simplicity, force the input into rdx (the explicit input to the
    // multiply). We have to free up rdx anyway because the machine instruction
    // will overwrite it.
    LiftoffAssembler::pop_to_fixed_register(assm, lrdx);
    LiftoffAssembler::pop_to_fixed_register(assm, lrax);
    // pop_to_fixed_register can return without spilling the register.
    LiftoffAssembler::spill_registers(assm, RAX, RDX);
    // lhs = rax is implicit. Result is in [rdx:rax].
    Assembler::mulq(assm as *mut Assembler, RDX);
    LiftoffAssembler::push_register(assm, ValueKind::I64, lrax);
    LiftoffAssembler::push_register(assm, ValueKind::I64, lrdx);
}

impl LiftoffAssembler {
    /// i64 wide ops
    #[inline]
    pub unsafe fn emit_i64_mul_wide_s(this: *mut Self) { emit_i64_mul_wide_imulq(this); }

    #[inline]
    pub unsafe fn emit_i64_mul_wide_u(this: *mut Self) { emit_i64_mul_wide_mulq(this); }

    #[inline]
    pub unsafe fn emit_i64_add128(
        this: *mut Self,
        dst_low: Register,
        dst_high: Register,
        al: Register,
        ah: Register,
        bl: Register,
        bh: Register,
    ) {
        if dst_low.base.eq(al.base) {
            Assembler::addq::<Register, Register>(this as *mut Assembler, dst_low, bl);
        } else {
            Assembler::movq::<Register, Register>(this as *mut Assembler, dst_low, al);
            Assembler::addq::<Register, Register>(this as *mut Assembler, dst_low, bl);
        }
        if dst_high.base.eq(ah.base) {
            Assembler::adcq_register(this as *mut Assembler, dst_high, bh);
        } else {
            Assembler::movq::<Register, Register>(this as *mut Assembler, dst_high, ah);
            Assembler::adcq_register(this as *mut Assembler, dst_high, bh);
        }
    }

    #[inline]
    pub unsafe fn emit_i64_sub128(
        this: *mut Self,
        dst_low: Register,
        dst_high: Register,
        al: Register,
        ah: Register,
        bl: Register,
        bh: Register,
    ) {
        if dst_low.base.eq(al.base) {
            Assembler::subq_ps::<Register, Register>(this as *mut Assembler, dst_low, bl);
        } else {
            Assembler::movq::<Register, Register>(this as *mut Assembler, dst_low, al);
            Assembler::subq_ps::<Register, Register>(this as *mut Assembler, dst_low, bl);
        }
        if dst_high.base.eq(ah.base) {
            Assembler::sbbq_register(this as *mut Assembler, dst_high, bh);
        } else {
            Assembler::movq::<Register, Register>(this as *mut Assembler, dst_high, ah);
            Assembler::sbbq_register(this as *mut Assembler, dst_high, bh);
        }
    }

    #[inline]
    pub unsafe fn emit_i64_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        if lhs.gp().base.eq(rhs.gp().base) {
            Assembler::xorq_register::<Register>(this as *mut Assembler, dst.gp(), dst.gp());
        } else if dst.gp().base.eq(rhs.gp().base) {
            Assembler::negq(this as *mut Assembler, dst.gp());
            Assembler::addq::<Register, Register>(this as *mut Assembler, dst.gp(), lhs.gp());
        } else {
            if dst.gp().base.ne(lhs.gp().base) {
                Assembler::movq::<Register, Register>(this as *mut Assembler, dst.gp(), lhs.gp());
            }
            Assembler::subq_ps::<Register, Register>(this as *mut Assembler, dst.gp(), rhs.gp());
        }
    }

    #[inline]
    pub unsafe fn emit_i64_mul(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_commutative_bin_op_imulq(this, dst.gp(), lhs.gp(), rhs.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_muli(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: i32) {
        if is_power_of_two_i32(imm) {
            Self::emit_i64_shli(this, dst, lhs, which_power_of_two_i32(imm));
        } else {
            Assembler::imulq_register_with_ps_register_with_ps(
                this as *mut Assembler,
                dst.gp(),
                lhs.gp(),
                Immediate::new(imm),
            );
        }
    }

    #[inline]
    pub unsafe fn emit_i64_divs(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
        trap_div_by_zero: *mut Label,
        trap_div_unrepresentable: *mut Label,
    ) -> bool {
        emit_int_div_or_rem_isize::<{ DivOrRem::Div as u8 }, 0>(
            this,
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
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
        trap_div_by_zero: *mut Label,
    ) -> bool {
        emit_int_div_or_rem_usize::<0>(
            this,
            dst.gp(),
            lhs.gp(),
            rhs.gp(),
            trap_div_by_zero,
            std::ptr::null_mut::<Label>(),
        );
        true
    }

    #[inline]
    pub unsafe fn emit_i64_rems(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
        trap_div_by_zero: *mut Label,
    ) -> bool {
        emit_int_div_or_rem_isize::<{ DivOrRem::Rem as u8 }, 2>(
            this,
            dst.gp(),
            lhs.gp(),
            rhs.gp(),
            trap_div_by_zero,
            std::ptr::null_mut::<Label>(),
        );
        true
    }

    #[inline]
    pub unsafe fn emit_i64_remu(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
        trap_div_by_zero: *mut Label,
    ) -> bool {
        emit_int_div_or_rem_usize::<2>(
            this,
            dst.gp(),
            lhs.gp(),
            rhs.gp(),
            trap_div_by_zero,
            std::ptr::null_mut::<Label>(),
        );
        true
    }

    #[inline]
    pub unsafe fn emit_i64_and(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_commutative_bin_op_andq(this, dst.gp(), lhs.gp(), rhs.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_andi(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: i32) {
        emit_commutative_bin_op_imm_andq(this, dst.gp(), lhs.gp(), imm);
    }

    #[inline]
    pub unsafe fn emit_i64_or(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_commutative_bin_op_orq(this, dst.gp(), lhs.gp(), rhs.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_ori(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: i32) {
        emit_commutative_bin_op_imm_orq(this, dst.gp(), lhs.gp(), imm);
    }

    #[inline]
    pub unsafe fn emit_i64_xor(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_commutative_bin_op_xorq(this, dst.gp(), lhs.gp(), rhs.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_xori(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: i32) {
        emit_commutative_bin_op_imm_xorq(this, dst.gp(), lhs.gp(), imm);
    }

    #[inline]
    pub unsafe fn emit_i64_shl(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        emit_shift_operation::<{ ValueKind::I64 as u8 }>(
            this,
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::shlq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_shli(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if dst.gp().base.ne(src.gp().base) {
            Assembler::movq::<Register, Register>(this as *mut Assembler, dst.gp(), src.gp());
        }
        Assembler::shlq_register(this as *mut Assembler, dst.gp(), Immediate::new(amount & 63));
    }

    #[inline]
    pub unsafe fn emit_i64_rol(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        emit_shift_operation::<{ ValueKind::I64 as u8 }>(
            this,
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::rolq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_roli(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if dst.gp().base.ne(src.gp().base) {
            Assembler::movq::<Register, Register>(this as *mut Assembler, dst.gp(), src.gp());
        }
        Assembler::rolq_register(this as *mut Assembler, dst.gp(), Immediate::new(amount & 63));
    }

    #[inline]
    pub unsafe fn emit_i64_ror(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        emit_shift_operation::<{ ValueKind::I64 as u8 }>(
            this,
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::rorq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_rori(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if dst.gp().base.ne(src.gp().base) {
            Assembler::movq::<Register, Register>(this as *mut Assembler, dst.gp(), src.gp());
        }
        Assembler::rorq_register(this as *mut Assembler, dst.gp(), Immediate::new(amount & 63));
    }

    #[inline]
    pub unsafe fn emit_i64_sar(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        emit_shift_operation::<{ ValueKind::I64 as u8 }>(
            this,
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::sarq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_sari(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if dst.gp().base.ne(src.gp().base) {
            Assembler::movq::<Register, Register>(this as *mut Assembler, dst.gp(), src.gp());
        }
        Assembler::sarq_register(this as *mut Assembler, dst.gp(), Immediate::new(amount & 63));
    }

    #[inline]
    pub unsafe fn emit_i64_shr(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        emit_shift_operation::<{ ValueKind::I64 as u8 }>(
            this,
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::shrq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_shri(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if !dst.eq(src) {
            Assembler::movq::<Register, Register>(this as *mut Assembler, dst.gp(), src.gp());
        }
        Assembler::shrq_register(this as *mut Assembler, dst.gp(), Immediate::new(amount & 63));
    }

    /// i64 unops.
    #[inline]
    pub unsafe fn emit_i64_clz(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        MacroAssembler::lzcntq(this as *mut MacroAssembler, dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_ctz(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        MacroAssembler::tzcntq(this as *mut MacroAssembler, dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_popcnt(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::POPCNT) {
            return false;
        }
        Assembler::popcntq(this as *mut Assembler, dst.gp(), src.gp());
        true
    }

    /// Warning: may clobber {dst} on some architectures!
    #[inline]
    pub unsafe fn increment_smi(this: *mut Self, dst: LiftoffRegister, offset: i32) {
        MacroAssembler::smi_add_constant(
            this as *mut MacroAssembler,
            {
                rt::local!(v = Operand::construct(dst.gp(), offset));
                *v
            },
            Smi::from_int(1),
        );
    }

    #[inline]
    pub unsafe fn decrement_max_steps(
        this: *mut Self,
        max_steps_ptr: *mut i32,
        mut steps: VariantRegister,
        trap_label: *mut Label,
        mut pinned: LiftoffRegList,
    ) {
        let addr = SCRATCH_REGISTER;
        Assembler::movq::<Register, Immediate64>(
            this as *mut Assembler,
            addr,
            Immediate64::new(max_steps_ptr as usize as isize),
        );
        let steps_const =
            get_if_4::<VariantRegister, i32, 0, pair<Register, ValueKind>, CopyAssignmentRegister>(&raw mut steps);
        if !steps_const.is_null() {
            Assembler::subl::<Operand, Immediate>(
                this as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(addr, 0));
                    *v
                },
                Immediate::new(*steps_const),
            );
            Assembler::j(this as *mut Assembler, Condition::negative, trap_label, LabelDistance::Far);
            return;
        }
        let pair { first: reg, second: kind } = *get_register(&raw mut steps);
        let max_steps = SCRATCH_REGISTER2;
        let scratch = LiftoffRegList::set_liftoff_register(
            &raw mut pinned,
            Self::get_unused_register_reg_class(this, RegClass::GpReg, pinned),
        )
        .gp();
        // Decrement the counter. If it underflows, clamp to -1 to prevent
        // wraparound into positive range. {sbbq} sets {scratch} to -1 if there was
        // a borrow (CF=1), and 0 otherwise. {orq}/{orl} then sets {max_steps} to -1
        // if there was a borrow.
        if matches!(kind, ValueKind::I64) {
            Assembler::movsxlq_operand(this as *mut Assembler, max_steps, {
                rt::local!(v = Operand::construct(addr, 0));
                *v
            });
            Assembler::subq_ps::<Register, Register>(this as *mut Assembler, max_steps, reg);
            Assembler::sbbq_register(this as *mut Assembler, scratch, scratch);
            Assembler::orq_register::<Register>(this as *mut Assembler, max_steps, scratch);
        } else {
            Assembler::movl::<Register, Operand>(this as *mut Assembler, max_steps, {
                rt::local!(v = Operand::construct(addr, 0));
                *v
            });
            Assembler::subl::<Register, Register>(this as *mut Assembler, max_steps, reg);
            Assembler::sbbl(this as *mut Assembler, scratch, scratch);
            Assembler::orl_register::<Register>(this as *mut Assembler, max_steps, scratch);
        }
        Assembler::movl::<Operand, Register>(
            this as *mut Assembler,
            {
                rt::local!(v = Operand::construct(addr, 0));
                *v
            },
            max_steps,
        );
        // Now trap if the (possibly capped) result is negative.
        Assembler::j(this as *mut Assembler, Condition::negative, trap_label, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn emit_u32_to_uintptr(this: *mut Self, dst: Register, src: Register) {
        if dst.base.ne(src.base) {
            Assembler::movl::<Register, Register>(this as *mut Assembler, dst, src);
        }
    }

    /// For security hardening: unconditionally clear {dst}'s high word.
    #[inline]
    pub unsafe fn clear_i32_upper_half(this: *mut Self, dst: Register) {
        Assembler::movl::<Register, Register>(this as *mut Assembler, dst, dst);
    }

    /// f32 binops.
    #[inline]
    pub unsafe fn emit_f32_add(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vaddss(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.eq(rhs.base) {
            Assembler::addss(this as *mut Assembler, dst, lhs);
        } else {
            if dst.base.ne(lhs.base) {
                Assembler::movss(this as *mut Assembler, dst, lhs);
            }
            Assembler::addss(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f32_sub(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vsubss(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.eq(rhs.base) {
            Assembler::movss(this as *mut Assembler, SCRATCH_DOUBLE_REG, rhs);
            Assembler::movss(this as *mut Assembler, dst, lhs);
            Assembler::subss(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG);
        } else {
            if dst.base.ne(lhs.base) {
                Assembler::movss(this as *mut Assembler, dst, lhs);
            }
            Assembler::subss(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f32_mul(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmulss(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.eq(rhs.base) {
            Assembler::mulss(this as *mut Assembler, dst, lhs);
        } else {
            if dst.base.ne(lhs.base) {
                Assembler::movss(this as *mut Assembler, dst, lhs);
            }
            Assembler::mulss(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f32_div(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vdivss(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.eq(rhs.base) {
            Assembler::movss(this as *mut Assembler, SCRATCH_DOUBLE_REG, rhs);
            Assembler::movss(this as *mut Assembler, dst, lhs);
            Assembler::divss(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG);
        } else {
            if dst.base.ne(lhs.base) {
                Assembler::movss(this as *mut Assembler, dst, lhs);
            }
            Assembler::divss(this as *mut Assembler, dst, rhs);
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
    assm: *mut LiftoffAssembler,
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
        SharedMacroAssemblerBase::ucomiss::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, lhs, rhs);
    } else {
        SharedMacroAssemblerBase::ucomisd::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, lhs, rhs);
    }
    Assembler::j(assm as *mut Assembler, Condition::parity_even, &raw mut is_nan, LabelDistance::Near); // PF=1
    Assembler::j(assm as *mut Assembler, Condition::below, &raw mut lhs_below_rhs, LabelDistance::Near); // CF=1
    Assembler::j(assm as *mut Assembler, Condition::above, &raw mut lhs_above_rhs, LabelDistance::Near); // CF=0 && ZF=0
    // If we get here, then either
    // a) {lhs == rhs},
    // b) {lhs == -0.0} and {rhs == 0.0}, or
    // c) {lhs == 0.0} and {rhs == -0.0}.
    // For a), it does not matter whether we return {lhs} or {rhs}. Check the sign
    // bit of {rhs} to differentiate b) and c).
    if size_of::<type_>() == 4 {
        SharedMacroAssemblerBase::movmskps(assm as *mut SharedMacroAssemblerBase, SCRATCH_REGISTER, rhs);
    } else {
        SharedMacroAssemblerBase::movmskpd(assm as *mut SharedMacroAssemblerBase, SCRATCH_REGISTER, rhs);
    }
    Assembler::testl::<Register, Immediate>(assm as *mut Assembler, SCRATCH_REGISTER, Immediate::new(1));
    Assembler::j(assm as *mut Assembler, Condition::zero, &raw mut lhs_below_rhs, LabelDistance::Near);
    Assembler::jmp(assm as *mut Assembler, &raw mut lhs_above_rhs, LabelDistance::Near);
    Assembler::bind(assm as *mut Assembler, &raw mut is_nan);
    // Create a NaN output.
    if size_of::<type_>() == 4 {
        SharedMacroAssemblerBase::xorps(assm as *mut SharedMacroAssemblerBase, dst, dst);
    } else {
        SharedMacroAssemblerBase::xorpd(assm as *mut SharedMacroAssemblerBase, dst, dst);
    }
    if size_of::<type_>() == 4 {
        SharedMacroAssemblerBase::divss(assm as *mut SharedMacroAssemblerBase, dst, dst);
    } else {
        SharedMacroAssemblerBase::divsd(assm as *mut SharedMacroAssemblerBase, dst, dst);
    }
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Near);
    Assembler::bind(assm as *mut Assembler, &raw mut lhs_below_rhs);
    let lhs_below_rhs_src = *if matches!(min_or_max, MinOrMax::Min) { &raw mut lhs } else { &raw mut rhs };
    if dst.base.ne(lhs_below_rhs_src.base) {
        if size_of::<type_>() == 4 {
            SharedMacroAssemblerBase::movss_xmm_register(assm as *mut SharedMacroAssemblerBase, dst, lhs_below_rhs_src);
        } else {
            SharedMacroAssemblerBase::movsd_xmm_register(assm as *mut SharedMacroAssemblerBase, dst, lhs_below_rhs_src);
        }
    }
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Near);
    Assembler::bind(assm as *mut Assembler, &raw mut lhs_above_rhs);
    let lhs_above_rhs_src = *if matches!(min_or_max, MinOrMax::Min) { &raw mut rhs } else { &raw mut lhs };
    if dst.base.ne(lhs_above_rhs_src.base) {
        if size_of::<type_>() == 4 {
            SharedMacroAssemblerBase::movss_xmm_register(assm as *mut SharedMacroAssemblerBase, dst, lhs_above_rhs_src);
        } else {
            SharedMacroAssemblerBase::movsd_xmm_register(assm as *mut SharedMacroAssemblerBase, dst, lhs_above_rhs_src);
        }
    }
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f32_min(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        emit_float_min_or_max::<f32>(this, dst, lhs, rhs, MinOrMax::Min);
    }

    #[inline]
    pub unsafe fn emit_f32_max(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        emit_float_min_or_max::<f32>(this, dst, lhs, rhs, MinOrMax::Max);
    }

    #[inline]
    pub unsafe fn emit_f32_copysign(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        SharedMacroAssemblerBase::movd::<Register, XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_REGISTER,
            lhs,
        );
        Assembler::andl_register::<Immediate>(this as *mut Assembler, SCRATCH_REGISTER, Immediate::new(!F32_SIGN_BIT));
        SharedMacroAssemblerBase::movd::<Register, XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_REGISTER2,
            rhs,
        );
        Assembler::andl_register::<Immediate>(this as *mut Assembler, SCRATCH_REGISTER2, Immediate::new(F32_SIGN_BIT));
        Assembler::orl_register::<Register>(this as *mut Assembler, SCRATCH_REGISTER, SCRATCH_REGISTER2);
        SharedMacroAssemblerBase::movd::<XMMRegister, Register>(
            this as *mut SharedMacroAssemblerBase,
            dst,
            SCRATCH_REGISTER,
        );
    }
}

pub const F32_SIGN_BIT: i32 = 1 << 31;

impl LiftoffAssembler {
    /// f32 unops.
    #[inline]
    pub unsafe fn emit_f32_abs(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if dst.base.eq(src.base) {
            MacroAssembler::move_xmm_register_u32(this as *mut MacroAssembler, SCRATCH_DOUBLE_REG, (1 << 31) - 1);
            SharedMacroAssemblerBase::andps(this as *mut SharedMacroAssemblerBase, dst, SCRATCH_DOUBLE_REG);
        } else {
            MacroAssembler::move_xmm_register_u32(this as *mut MacroAssembler, dst, (1 << 31) - 1);
            SharedMacroAssemblerBase::andps(this as *mut SharedMacroAssemblerBase, dst, src);
        }
    }

    #[inline]
    pub unsafe fn emit_f32_neg(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if dst.base.eq(src.base) {
            MacroAssembler::move_xmm_register_u32(this as *mut MacroAssembler, SCRATCH_DOUBLE_REG, SIGN_BIT);
            SharedMacroAssemblerBase::xorps(this as *mut SharedMacroAssemblerBase, dst, SCRATCH_DOUBLE_REG);
        } else {
            MacroAssembler::move_xmm_register_u32(this as *mut MacroAssembler, dst, SIGN_BIT);
            SharedMacroAssemblerBase::xorps(this as *mut SharedMacroAssemblerBase, dst, src);
        }
    }
}

pub const SIGN_BIT: u32 = 1 << 31;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f32_ceil(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::roundss::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            RoundingMode::RoundUp,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32_floor(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::roundss::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            RoundingMode::RoundDown,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32_trunc(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::roundss::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            RoundingMode::RoundToZero,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32_nearest_int(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::roundss::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            RoundingMode::RoundToNearest,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32_sqrt(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        SharedMacroAssemblerBase::sqrtss(this as *mut SharedMacroAssemblerBase, dst, src);
    }

    /// f64 binops.
    #[inline]
    pub unsafe fn emit_f64_add(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vaddsd(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.eq(rhs.base) {
            Assembler::addsd(this as *mut Assembler, dst, lhs);
        } else {
            if dst.base.ne(lhs.base) {
                Assembler::movsd_xmm_register(this as *mut Assembler, dst, lhs);
            }
            Assembler::addsd(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_sub(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vsubsd(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.eq(rhs.base) {
            Assembler::movsd_xmm_register(this as *mut Assembler, SCRATCH_DOUBLE_REG, rhs);
            Assembler::movsd_xmm_register(this as *mut Assembler, dst, lhs);
            Assembler::subsd(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG);
        } else {
            if dst.base.ne(lhs.base) {
                Assembler::movsd_xmm_register(this as *mut Assembler, dst, lhs);
            }
            Assembler::subsd(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_mul(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vmulsd(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.eq(rhs.base) {
            Assembler::mulsd(this as *mut Assembler, dst, lhs);
        } else {
            if dst.base.ne(lhs.base) {
                Assembler::movsd_xmm_register(this as *mut Assembler, dst, lhs);
            }
            Assembler::mulsd(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_div(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vdivsd(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.eq(rhs.base) {
            Assembler::movsd_xmm_register(this as *mut Assembler, SCRATCH_DOUBLE_REG, rhs);
            Assembler::movsd_xmm_register(this as *mut Assembler, dst, lhs);
            Assembler::divsd(this as *mut Assembler, dst, SCRATCH_DOUBLE_REG);
        } else {
            if dst.base.ne(lhs.base) {
                Assembler::movsd_xmm_register(this as *mut Assembler, dst, lhs);
            }
            Assembler::divsd(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_min(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        emit_float_min_or_max::<f64>(this, dst, lhs, rhs, MinOrMax::Min);
    }

    #[inline]
    pub unsafe fn emit_f64_copysign(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        // Extract sign bit from {rhs} into {SCRATCH_REGISTER2}.
        MacroAssembler::movq_register(this as *mut MacroAssembler, SCRATCH_REGISTER2, rhs);
        Assembler::shrq_register(this as *mut Assembler, SCRATCH_REGISTER2, Immediate::new(63));
        Assembler::shlq_register(this as *mut Assembler, SCRATCH_REGISTER2, Immediate::new(63));
        // Reset sign bit of {lhs} (in {SCRATCH_REGISTER}).
        MacroAssembler::movq_register(this as *mut MacroAssembler, SCRATCH_REGISTER, lhs);
        Assembler::btrq(this as *mut Assembler, SCRATCH_REGISTER, Immediate::new(63));
        // Combine both values into {SCRATCH_REGISTER} and move into {dst}.
        Assembler::orq_register::<Register>(this as *mut Assembler, SCRATCH_REGISTER, SCRATCH_REGISTER2);
        MacroAssembler::movq(this as *mut MacroAssembler, dst, SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_f64_max(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        emit_float_min_or_max::<f64>(this, dst, lhs, rhs, MinOrMax::Max);
    }

    /// f64 unops.
    #[inline]
    pub unsafe fn emit_f64_abs(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if dst.base.eq(src.base) {
            MacroAssembler::move_xmm_register_usize(this as *mut MacroAssembler, SCRATCH_DOUBLE_REG, (1 << 63) - 1);
            SharedMacroAssemblerBase::andpd(this as *mut SharedMacroAssemblerBase, dst, SCRATCH_DOUBLE_REG);
        } else {
            MacroAssembler::move_xmm_register_usize(this as *mut MacroAssembler, dst, (1 << 63) - 1);
            SharedMacroAssemblerBase::andpd(this as *mut SharedMacroAssemblerBase, dst, src);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_neg(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if dst.base.eq(src.base) {
            MacroAssembler::move_xmm_register_usize(
                this as *mut MacroAssembler,
                SCRATCH_DOUBLE_REG,
                EMIT_F64_NEG_SIGN_BIT,
            );
            SharedMacroAssemblerBase::xorpd(this as *mut SharedMacroAssemblerBase, dst, SCRATCH_DOUBLE_REG);
        } else {
            MacroAssembler::move_xmm_register_usize(this as *mut MacroAssembler, dst, EMIT_F64_NEG_SIGN_BIT);
            SharedMacroAssemblerBase::xorpd(this as *mut SharedMacroAssemblerBase, dst, src);
        }
    }
}

pub const EMIT_F64_NEG_SIGN_BIT: usize = 1 << 63;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f64_ceil(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::roundsd::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            RoundingMode::RoundUp,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64_floor(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::roundsd::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            RoundingMode::RoundDown,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64_trunc(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::roundsd::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            RoundingMode::RoundToZero,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64_nearest_int(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::roundsd::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            RoundingMode::RoundToNearest,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64_sqrt(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        SharedMacroAssemblerBase::sqrtsd::<XMMRegister>(this as *mut SharedMacroAssemblerBase, dst, src);
    }
}

pub trait ConvertFloatToIntAndBack<dst_type>: Sized {
    unsafe fn convert_float_to_int_and_back(
        assm: *mut LiftoffAssembler,
        dst: Register,
        src: XMMRegister,
        converted_back: XMMRegister,
    );
}

/// Used for float to int conversions. If the value in {converted_back} equals
/// {src} afterwards, the conversion succeeded.
#[inline]
pub unsafe fn convert_float_to_int_and_back_i32_f64(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f64
    // f64 -> i32
    MacroAssembler::cvttsd2si(assm as *mut MacroAssembler, dst, src);
    MacroAssembler::cvtlsi2sd(assm as *mut MacroAssembler, converted_back, dst);
}

pub trait ConvertFloatToIntAndBack_2<dst_type>: Sized {
    unsafe fn convert_float_to_int_and_back(
        assm: *mut LiftoffAssembler,
        dst: Register,
        src: XMMRegister,
        converted_back: XMMRegister,
    );
}

#[inline]
pub unsafe fn convert_float_to_int_and_back_i32_f32(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f32
    // f32 -> i32
    MacroAssembler::cvttss2si(assm as *mut MacroAssembler, dst, src);
    MacroAssembler::cvtlsi2ss(assm as *mut MacroAssembler, converted_back, dst);
}

#[inline]
pub unsafe fn convert_float_to_int_and_back_isize_f64(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f64
    // f64 -> i64
    MacroAssembler::cvttsd2siq(assm as *mut MacroAssembler, dst, src);
    MacroAssembler::cvtqsi2sd(assm as *mut MacroAssembler, converted_back, dst);
}

#[inline]
pub unsafe fn convert_float_to_int_and_back_isize_f32(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f32
    // f32 -> i64
    MacroAssembler::cvttss2siq(assm as *mut MacroAssembler, dst, src);
    MacroAssembler::cvtqsi2ss(assm as *mut MacroAssembler, converted_back, dst);
}

#[inline]
pub unsafe fn convert_float_to_int_and_back_u32_f64(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f64
    // f64 -> u32
    MacroAssembler::cvttsd2siq(assm as *mut MacroAssembler, dst, src);
    Assembler::movl::<Register, Register>(assm as *mut Assembler, dst, dst);
    MacroAssembler::cvtqsi2sd(assm as *mut MacroAssembler, converted_back, dst);
}

#[inline]
pub unsafe fn convert_float_to_int_and_back_u32_f32(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f32
    // f32 -> u32
    MacroAssembler::cvttss2siq(assm as *mut MacroAssembler, dst, src);
    Assembler::movl::<Register, Register>(assm as *mut Assembler, dst, dst);
    MacroAssembler::cvtqsi2ss(assm as *mut MacroAssembler, converted_back, dst);
}

impl ConvertFloatToIntAndBack<i32> for *mut LiftoffAssembler {
    #[inline(always)]
    unsafe fn convert_float_to_int_and_back(assm: Self, dst: Register, src: XMMRegister, converted_back: XMMRegister) {
        convert_float_to_int_and_back_i32_f64(assm, dst, src, converted_back)
    }
}

impl ConvertFloatToIntAndBack_2<i32> for *mut LiftoffAssembler {
    #[inline(always)]
    unsafe fn convert_float_to_int_and_back(assm: Self, dst: Register, src: XMMRegister, converted_back: XMMRegister) {
        convert_float_to_int_and_back_i32_f32(assm, dst, src, converted_back)
    }
}

impl ConvertFloatToIntAndBack<isize> for *mut LiftoffAssembler {
    #[inline(always)]
    unsafe fn convert_float_to_int_and_back(assm: Self, dst: Register, src: XMMRegister, converted_back: XMMRegister) {
        convert_float_to_int_and_back_isize_f64(assm, dst, src, converted_back)
    }
}

impl ConvertFloatToIntAndBack_2<isize> for *mut LiftoffAssembler {
    #[inline(always)]
    unsafe fn convert_float_to_int_and_back(assm: Self, dst: Register, src: XMMRegister, converted_back: XMMRegister) {
        convert_float_to_int_and_back_isize_f32(assm, dst, src, converted_back)
    }
}

impl ConvertFloatToIntAndBack<u32> for *mut LiftoffAssembler {
    #[inline(always)]
    unsafe fn convert_float_to_int_and_back(assm: Self, dst: Register, src: XMMRegister, converted_back: XMMRegister) {
        convert_float_to_int_and_back_u32_f64(assm, dst, src, converted_back)
    }
}

impl ConvertFloatToIntAndBack_2<u32> for *mut LiftoffAssembler {
    #[inline(always)]
    unsafe fn convert_float_to_int_and_back(assm: Self, dst: Register, src: XMMRegister, converted_back: XMMRegister) {
        convert_float_to_int_and_back_u32_f32(assm, dst, src, converted_back)
    }
}

#[inline]
pub unsafe fn emit_truncate_float_to_int<dst_type: Copy>(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    trap: *mut Label,
) where
    *mut LiftoffAssembler: ConvertFloatToIntAndBack<dst_type>,
{
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        LiftoffAssembler::bailout(assm, LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    // f64
    SharedMacroAssemblerBase::roundsd::<XMMRegister>(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        RoundingMode::RoundToZero,
    );
    <*mut LiftoffAssembler as ConvertFloatToIntAndBack<dst_type>>::convert_float_to_int_and_back(
        assm,
        dst,
        rounded,
        converted_back,
    );
    // f64
    SharedMacroAssemblerBase::ucomisd::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, converted_back, rounded);
    // Jump to trap if PF is 0 (one of the operands was NaN) or they are not
    // equal.
    Assembler::j(assm as *mut Assembler, Condition::parity_even, trap, LabelDistance::Far);
    Assembler::j(assm as *mut Assembler, Condition::not_equal, trap, LabelDistance::Far);
}

#[inline]
pub unsafe fn emit_truncate_float_to_int_f32<dst_type: Copy>(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    trap: *mut Label,
) where
    *mut LiftoffAssembler: ConvertFloatToIntAndBack_2<dst_type>,
{
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        LiftoffAssembler::bailout(assm, LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    // f32
    SharedMacroAssemblerBase::roundss::<XMMRegister>(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        RoundingMode::RoundToZero,
    );
    <*mut LiftoffAssembler as ConvertFloatToIntAndBack_2<dst_type>>::convert_float_to_int_and_back(
        assm,
        dst,
        rounded,
        converted_back,
    );
    // f32
    SharedMacroAssemblerBase::ucomiss::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, converted_back, rounded);
    // Jump to trap if PF is 0 (one of the operands was NaN) or they are not
    // equal.
    Assembler::j(assm as *mut Assembler, Condition::parity_even, trap, LabelDistance::Far);
    Assembler::j(assm as *mut Assembler, Condition::not_equal, trap, LabelDistance::Far);
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_int_i32_f64(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        LiftoffAssembler::bailout(assm, LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    let zero_reg = SCRATCH_DOUBLE_REG;
    // f64
    SharedMacroAssemblerBase::roundsd::<XMMRegister>(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        RoundingMode::RoundToZero,
    );
    convert_float_to_int_and_back_i32_f64(assm, dst, rounded, converted_back);
    // f64
    SharedMacroAssemblerBase::ucomisd::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, converted_back, rounded);
    // Return 0 if PF is 0 (one of the operands was NaN)
    Assembler::j(assm as *mut Assembler, Condition::parity_odd, &raw mut not_nan, LabelDistance::Far);
    Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, dst);
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    // If rounding is as expected, return result
    Assembler::j(assm as *mut Assembler, Condition::equal, &raw mut done, LabelDistance::Far);
    Assembler::xorpd(assm as *mut Assembler, zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f64
    SharedMacroAssemblerBase::ucomisd::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    Assembler::j(assm as *mut Assembler, Condition::above, &raw mut src_positive, LabelDistance::Far);
    // i32
    Assembler::movl::<Register, Immediate>(assm as *mut Assembler, dst, Immediate::new(i32::MIN));
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut src_positive);
    // i32
    Assembler::movl::<Register, Immediate>(assm as *mut Assembler, dst, Immediate::new(i32::MAX));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_int_i32_f32(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        LiftoffAssembler::bailout(assm, LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    let zero_reg = SCRATCH_DOUBLE_REG;
    // f32
    SharedMacroAssemblerBase::roundss::<XMMRegister>(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        RoundingMode::RoundToZero,
    );
    convert_float_to_int_and_back_i32_f32(assm, dst, rounded, converted_back);
    // f32
    SharedMacroAssemblerBase::ucomiss::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, converted_back, rounded);
    // Return 0 if PF is 0 (one of the operands was NaN)
    Assembler::j(assm as *mut Assembler, Condition::parity_odd, &raw mut not_nan, LabelDistance::Far);
    Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, dst);
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    // If rounding is as expected, return result
    Assembler::j(assm as *mut Assembler, Condition::equal, &raw mut done, LabelDistance::Far);
    Assembler::xorpd(assm as *mut Assembler, zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f32
    SharedMacroAssemblerBase::ucomiss::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    Assembler::j(assm as *mut Assembler, Condition::above, &raw mut src_positive, LabelDistance::Far);
    // i32
    Assembler::movl::<Register, Immediate>(assm as *mut Assembler, dst, Immediate::new(i32::MIN));
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut src_positive);
    // i32
    Assembler::movl::<Register, Immediate>(assm as *mut Assembler, dst, Immediate::new(i32::MAX));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_int_isize_f64(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        LiftoffAssembler::bailout(assm, LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    let zero_reg = SCRATCH_DOUBLE_REG;
    // f64
    SharedMacroAssemblerBase::roundsd::<XMMRegister>(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        RoundingMode::RoundToZero,
    );
    convert_float_to_int_and_back_isize_f64(assm, dst, rounded, converted_back);
    // f64
    SharedMacroAssemblerBase::ucomisd::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, converted_back, rounded);
    // Return 0 if PF is 0 (one of the operands was NaN)
    Assembler::j(assm as *mut Assembler, Condition::parity_odd, &raw mut not_nan, LabelDistance::Far);
    Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, dst);
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    // If rounding is as expected, return result
    Assembler::j(assm as *mut Assembler, Condition::equal, &raw mut done, LabelDistance::Far);
    Assembler::xorpd(assm as *mut Assembler, zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f64
    SharedMacroAssemblerBase::ucomisd::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    Assembler::j(assm as *mut Assembler, Condition::above, &raw mut src_positive, LabelDistance::Far);
    // i64s
    Assembler::movq::<Register, Immediate64>(assm as *mut Assembler, dst, Immediate64::new(isize::MIN));
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut src_positive);
    // i64s
    Assembler::movq::<Register, Immediate64>(assm as *mut Assembler, dst, Immediate64::new(isize::MAX));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_int_isize_f32(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        LiftoffAssembler::bailout(assm, LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    let zero_reg = SCRATCH_DOUBLE_REG;
    // f32
    SharedMacroAssemblerBase::roundss::<XMMRegister>(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        RoundingMode::RoundToZero,
    );
    convert_float_to_int_and_back_isize_f32(assm, dst, rounded, converted_back);
    // f32
    SharedMacroAssemblerBase::ucomiss::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, converted_back, rounded);
    // Return 0 if PF is 0 (one of the operands was NaN)
    Assembler::j(assm as *mut Assembler, Condition::parity_odd, &raw mut not_nan, LabelDistance::Far);
    Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, dst);
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    // If rounding is as expected, return result
    Assembler::j(assm as *mut Assembler, Condition::equal, &raw mut done, LabelDistance::Far);
    Assembler::xorpd(assm as *mut Assembler, zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f32
    SharedMacroAssemblerBase::ucomiss::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    Assembler::j(assm as *mut Assembler, Condition::above, &raw mut src_positive, LabelDistance::Far);
    // i64s
    Assembler::movq::<Register, Immediate64>(assm as *mut Assembler, dst, Immediate64::new(isize::MIN));
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut src_positive);
    // i64s
    Assembler::movq::<Register, Immediate64>(assm as *mut Assembler, dst, Immediate64::new(isize::MAX));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_int_u32_f64(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        LiftoffAssembler::bailout(assm, LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    let zero_reg = SCRATCH_DOUBLE_REG;
    // f64
    SharedMacroAssemblerBase::roundsd::<XMMRegister>(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        RoundingMode::RoundToZero,
    );
    convert_float_to_int_and_back_u32_f64(assm, dst, rounded, converted_back);
    // f64
    SharedMacroAssemblerBase::ucomisd::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, converted_back, rounded);
    // Return 0 if PF is 0 (one of the operands was NaN)
    Assembler::j(assm as *mut Assembler, Condition::parity_odd, &raw mut not_nan, LabelDistance::Far);
    Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, dst);
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    // If rounding is as expected, return result
    Assembler::j(assm as *mut Assembler, Condition::equal, &raw mut done, LabelDistance::Far);
    Assembler::xorpd(assm as *mut Assembler, zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f64
    SharedMacroAssemblerBase::ucomisd::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    Assembler::j(assm as *mut Assembler, Condition::above, &raw mut src_positive, LabelDistance::Far);
    // i32
    Assembler::movl::<Register, Immediate>(assm as *mut Assembler, dst, Immediate::new(u32::MIN as i32));
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut src_positive);
    // i32
    Assembler::movl::<Register, Immediate>(assm as *mut Assembler, dst, Immediate::new(u32::MAX as i32));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_int_u32_f32(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        LiftoffAssembler::bailout(assm, LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = SCRATCH_DOUBLE_REG;
    let converted_back = SCRATCH_DOUBLE_REG2;
    let zero_reg = SCRATCH_DOUBLE_REG;
    // f32
    SharedMacroAssemblerBase::roundss::<XMMRegister>(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        RoundingMode::RoundToZero,
    );
    convert_float_to_int_and_back_u32_f32(assm, dst, rounded, converted_back);
    // f32
    SharedMacroAssemblerBase::ucomiss::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, converted_back, rounded);
    // Return 0 if PF is 0 (one of the operands was NaN)
    Assembler::j(assm as *mut Assembler, Condition::parity_odd, &raw mut not_nan, LabelDistance::Far);
    Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, dst);
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    // If rounding is as expected, return result
    Assembler::j(assm as *mut Assembler, Condition::equal, &raw mut done, LabelDistance::Far);
    Assembler::xorpd(assm as *mut Assembler, zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f32
    SharedMacroAssemblerBase::ucomiss::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    Assembler::j(assm as *mut Assembler, Condition::above, &raw mut src_positive, LabelDistance::Far);
    // i32
    Assembler::movl::<Register, Immediate>(assm as *mut Assembler, dst, Immediate::new(u32::MIN as i32));
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut src_positive);
    // i32
    Assembler::movl::<Register, Immediate>(assm as *mut Assembler, dst, Immediate::new(u32::MAX as i32));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_uint64_f64(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        LiftoffAssembler::bailout(assm, LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut neg_or_nan = Label::new();
    let mut overflow = Label::new();
    let zero_reg = SCRATCH_DOUBLE_REG;
    Assembler::xorpd(assm as *mut Assembler, zero_reg, zero_reg);
    // f64
    SharedMacroAssemblerBase::ucomisd::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    // Check if NaN
    Assembler::j(assm as *mut Assembler, Condition::parity_even, &raw mut neg_or_nan, LabelDistance::Far);
    Assembler::j(assm as *mut Assembler, Condition::below, &raw mut neg_or_nan, LabelDistance::Far);
    // f64
    MacroAssembler::cvttsd2uiq_xmm_register(assm as *mut MacroAssembler, dst, src, &raw mut overflow);
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut neg_or_nan);
    Assembler::movq_register_xmm_register(assm as *mut Assembler, dst, zero_reg);
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut overflow);
    Assembler::movq::<Register, Immediate64>(assm as *mut Assembler, dst, Immediate64::new(usize::MAX as isize));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn emit_sat_truncate_float_to_uint64_f32(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
        LiftoffAssembler::bailout(assm, LiftoffBailoutReason::MissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut neg_or_nan = Label::new();
    let mut overflow = Label::new();
    let zero_reg = SCRATCH_DOUBLE_REG;
    Assembler::xorpd(assm as *mut Assembler, zero_reg, zero_reg);
    // f32
    SharedMacroAssemblerBase::ucomiss::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    // Check if NaN
    Assembler::j(assm as *mut Assembler, Condition::parity_even, &raw mut neg_or_nan, LabelDistance::Far);
    Assembler::j(assm as *mut Assembler, Condition::below, &raw mut neg_or_nan, LabelDistance::Far);
    // f32
    MacroAssembler::cvttss2uiq_xmm_register(assm as *mut MacroAssembler, dst, src, &raw mut overflow);
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut neg_or_nan);
    Assembler::movq_register_xmm_register(assm as *mut Assembler, dst, zero_reg);
    Assembler::jmp(assm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(assm as *mut Assembler, &raw mut overflow);
    Assembler::movq::<Register, Immediate64>(assm as *mut Assembler, dst, Immediate64::new(usize::MAX as isize));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_type_conversion(
        this: *mut Self,
        opcode: WasmOpcode,
        dst: LiftoffRegister,
        src: LiftoffRegister,
        trap: *mut Label,
    ) -> bool {
        match opcode {
            EXPR_I32_CONVERT_I64 => {
                Assembler::movl::<Register, Register>(this as *mut Assembler, dst.gp(), src.gp());
            }
            EXPR_I32_S_CONVERT_F32 => {
                emit_truncate_float_to_int_f32::<i32>(this, dst.gp(), src.fp(), trap);
            }
            EXPR_I32_U_CONVERT_F32 => {
                emit_truncate_float_to_int_f32::<u32>(this, dst.gp(), src.fp(), trap);
            }
            EXPR_I32_S_CONVERT_F64 => {
                emit_truncate_float_to_int::<i32>(this, dst.gp(), src.fp(), trap);
            }
            EXPR_I32_U_CONVERT_F64 => {
                emit_truncate_float_to_int::<u32>(this, dst.gp(), src.fp(), trap);
            }
            EXPR_I32_S_CONVERT_SAT_F32 => {
                emit_sat_truncate_float_to_int_i32_f32(this, dst.gp(), src.fp());
            }
            EXPR_I32_U_CONVERT_SAT_F32 => {
                emit_sat_truncate_float_to_int_u32_f32(this, dst.gp(), src.fp());
            }
            EXPR_I32_S_CONVERT_SAT_F64 => {
                emit_sat_truncate_float_to_int_i32_f64(this, dst.gp(), src.fp());
            }
            EXPR_I32_U_CONVERT_SAT_F64 => {
                emit_sat_truncate_float_to_int_u32_f64(this, dst.gp(), src.fp());
            }
            EXPR_I32_REINTERPRET_F32 => {
                SharedMacroAssemblerBase::movd::<Register, XMMRegister>(
                    this as *mut SharedMacroAssemblerBase,
                    dst.gp(),
                    src.fp(),
                );
            }
            EXPR_I64_S_CONVERT_I32 => {
                Assembler::movsxlq(this as *mut Assembler, dst.gp(), src.gp());
            }
            EXPR_I64_S_CONVERT_F32 => {
                emit_truncate_float_to_int_f32::<isize>(this, dst.gp(), src.fp(), trap);
            }
            EXPR_I64_U_CONVERT_F32 => {
                if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
                    return false;
                }
                MacroAssembler::cvttss2uiq_xmm_register(this as *mut MacroAssembler, dst.gp(), src.fp(), trap);
            }
            EXPR_I64_S_CONVERT_F64 => {
                emit_truncate_float_to_int::<isize>(this, dst.gp(), src.fp(), trap);
            }
            EXPR_I64_U_CONVERT_F64 => {
                if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
                    return false;
                }
                MacroAssembler::cvttsd2uiq_xmm_register(this as *mut MacroAssembler, dst.gp(), src.fp(), trap);
            }
            EXPR_I64_S_CONVERT_SAT_F32 => {
                emit_sat_truncate_float_to_int_isize_f32(this, dst.gp(), src.fp());
            }
            EXPR_I64_U_CONVERT_SAT_F32 => {
                emit_sat_truncate_float_to_uint64_f32(this, dst.gp(), src.fp());
            }
            EXPR_I64_S_CONVERT_SAT_F64 => {
                emit_sat_truncate_float_to_int_isize_f64(this, dst.gp(), src.fp());
            }
            EXPR_I64_U_CONVERT_SAT_F64 => {
                emit_sat_truncate_float_to_uint64_f64(this, dst.gp(), src.fp());
            }
            EXPR_I64_U_CONVERT_I32 => {
                Self::emit_u32_to_uintptr(this, dst.gp(), src.gp());
            }
            EXPR_I64_REINTERPRET_F64 => {
                MacroAssembler::movq_register(this as *mut MacroAssembler, dst.gp(), src.fp());
            }
            EXPR_F32_S_CONVERT_I32 => {
                MacroAssembler::cvtlsi2ss(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            EXPR_F32_U_CONVERT_I32 => {
                Assembler::movl::<Register, Register>(this as *mut Assembler, SCRATCH_REGISTER, src.gp());
                MacroAssembler::cvtqsi2ss(this as *mut MacroAssembler, dst.fp(), SCRATCH_REGISTER);
            }
            EXPR_F32_S_CONVERT_I64 => {
                MacroAssembler::cvtqsi2ss(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            EXPR_F32_U_CONVERT_I64 => {
                MacroAssembler::cvtqui2ss(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            EXPR_F32_CONVERT_F64 => {
                MacroAssembler::cvtsd2ss(this as *mut MacroAssembler, dst.fp(), src.fp());
            }
            EXPR_F32_REINTERPRET_I32 => {
                SharedMacroAssemblerBase::movd::<XMMRegister, Register>(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src.gp(),
                );
            }
            EXPR_F64_S_CONVERT_I32 => {
                MacroAssembler::cvtlsi2sd(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            EXPR_F64_U_CONVERT_I32 => {
                Assembler::movl::<Register, Register>(this as *mut Assembler, SCRATCH_REGISTER, src.gp());
                MacroAssembler::cvtqsi2sd(this as *mut MacroAssembler, dst.fp(), SCRATCH_REGISTER);
            }
            EXPR_F64_S_CONVERT_I64 => {
                MacroAssembler::cvtqsi2sd(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            EXPR_F64_U_CONVERT_I64 => {
                MacroAssembler::cvtqui2sd(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            EXPR_F64_CONVERT_F32 => {
                MacroAssembler::cvtss2sd(this as *mut MacroAssembler, dst.fp(), src.fp());
            }
            EXPR_F64_REINTERPRET_I64 => {
                MacroAssembler::movq(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            _ => {
                unreachable!();
            }
        }
        true
    }

    #[inline]
    pub unsafe fn emit_i32_signextend_i8(this: *mut Self, dst: Register, src: Register) {
        Assembler::movsxbl(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn emit_i32_signextend_i16(this: *mut Self, dst: Register, src: Register) {
        Assembler::movsxwl(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn emit_i64_signextend_i8(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        Assembler::movsxbq_register(this as *mut Assembler, dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_signextend_i16(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        Assembler::movsxwq_register(this as *mut Assembler, dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_signextend_i32(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        Assembler::movsxlq(this as *mut Assembler, dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_jump(this: *mut Self, label: *mut Label) {
        Assembler::jmp(this as *mut Assembler, label, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn emit_cond_jump(
        this: *mut Self,
        cond: Condition,
        label: *mut Label,
        kind: ValueKind,
        lhs: Register,
        rhs: Register,
        frozen: FreezeCacheState,
    ) {
        if rhs.base.ne(NO_REG.base) {
            match kind {
                ValueKind::I32 => {
                    Assembler::cmpl::<Register, Register>(this as *mut Assembler, lhs, rhs);
                }
                ValueKind::Ref | ValueKind::RefNull => {
                    // It's enough to do a 32-bit comparison. This is also necessary for
                    // null checks which only compare against a 32 bit value, not a full
                    // pointer.
                    Assembler::cmpl::<Register, Register>(this as *mut Assembler, lhs, rhs);
                }
                ValueKind::I64 => {
                    Assembler::cmpq::<Register, Register>(this as *mut Assembler, lhs, rhs);
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            Assembler::testl::<Register, Register>(this as *mut Assembler, lhs, lhs);
        }
        Assembler::j(this as *mut Assembler, cond, label, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn emit_i32_cond_jumpi(
        this: *mut Self,
        cond: Condition,
        label: *mut Label,
        lhs: Register,
        imm: i32,
        frozen: FreezeCacheState,
    ) {
        MacroAssembler::cmp(this as *mut MacroAssembler, lhs, imm);
        Assembler::j(this as *mut Assembler, cond, label, LabelDistance::Far);
    }

    /// ptrsize compare+jump, but with 32-bit immediate. This will get
    /// sign-extended on 64-bit architectures before the comparison.
    #[inline]
    pub unsafe fn emit_ptrsize_cond_jumpi(
        this: *mut Self,
        cond: Condition,
        label: *mut Label,
        lhs: Register,
        imm: i32,
        frozen: FreezeCacheState,
    ) {
        MacroAssembler::cmpq(this as *mut MacroAssembler, lhs, imm);
        Assembler::j(this as *mut Assembler, cond, label, LabelDistance::Far);
    }

    /// Set {dst} to 1 if condition holds, 0 otherwise.
    #[inline]
    pub unsafe fn emit_i32_eqz(this: *mut Self, dst: Register, src: Register) {
        Assembler::testl::<Register, Register>(this as *mut Assembler, src, src);
        if use_apx_setzucc() {
            Assembler::setzucc(this as *mut Assembler, Condition::equal, dst);
        } else {
            Assembler::setcc(this as *mut Assembler, Condition::equal, dst);
            Assembler::movzxbl::<Register>(this as *mut Assembler, dst, dst);
        }
    }

    #[inline]
    pub unsafe fn emit_i32_set_cond(this: *mut Self, cond: Condition, dst: Register, lhs: Register, rhs: Register) {
        Assembler::cmpl::<Register, Register>(this as *mut Assembler, lhs, rhs);
        if use_apx_setzucc() {
            Assembler::setzucc(this as *mut Assembler, cond, dst);
        } else {
            Assembler::setcc(this as *mut Assembler, cond, dst);
            Assembler::movzxbl::<Register>(this as *mut Assembler, dst, dst);
        }
    }

    #[inline]
    pub unsafe fn emit_i64_eqz(this: *mut Self, dst: Register, src: LiftoffRegister) {
        Assembler::testq_register::<Register>(this as *mut Assembler, src.gp(), src.gp());
        if use_apx_setzucc() {
            Assembler::setzucc(this as *mut Assembler, Condition::equal, dst);
        } else {
            Assembler::setcc(this as *mut Assembler, Condition::equal, dst);
            Assembler::movzxbl::<Register>(this as *mut Assembler, dst, dst);
        }
    }

    #[inline]
    pub unsafe fn emit_i64_set_cond(
        this: *mut Self,
        cond: Condition,
        dst: Register,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        Assembler::cmpq::<Register, Register>(this as *mut Assembler, lhs.gp(), rhs.gp());
        if use_apx_setzucc() {
            Assembler::setzucc(this as *mut Assembler, cond, dst);
        } else {
            Assembler::setcc(this as *mut Assembler, cond, dst);
            Assembler::movzxbl::<Register>(this as *mut Assembler, dst, dst);
        }
    }
}

pub unsafe fn emit_float_set_cond_ucomisd(
    assm: *mut LiftoffAssembler,
    cond: Condition,
    dst: Register,
    lhs: XMMRegister,
    rhs: XMMRegister,
) {
    let mut cont = Label::new();
    let mut not_nan = Label::new();
    SharedMacroAssemblerBase::ucomisd::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, lhs, rhs);
    // If PF is one, one of the operands was NaN. This needs special handling.
    Assembler::j(assm as *mut Assembler, Condition::parity_odd, &raw mut not_nan, LabelDistance::Near);
    // Return 1 for f32.ne, 0 for all other cases.
    if matches!(cond, Condition::not_equal) {
        Assembler::movl::<Register, Immediate>(assm as *mut Assembler, dst, Immediate::new(1));
    } else {
        Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, dst);
    }
    Assembler::jmp(assm as *mut Assembler, &raw mut cont, LabelDistance::Near);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    if use_apx_setzucc() {
        Assembler::setzucc(assm as *mut Assembler, cond, dst);
    } else {
        Assembler::setcc(assm as *mut Assembler, cond, dst);
        Assembler::movzxbl::<Register>(assm as *mut Assembler, dst, dst);
    }
    Assembler::bind(assm as *mut Assembler, &raw mut cont);
}

pub unsafe fn emit_float_set_cond_ucomiss(
    assm: *mut LiftoffAssembler,
    cond: Condition,
    dst: Register,
    lhs: XMMRegister,
    rhs: XMMRegister,
) {
    let mut cont = Label::new();
    let mut not_nan = Label::new();
    SharedMacroAssemblerBase::ucomiss::<XMMRegister>(assm as *mut SharedMacroAssemblerBase, lhs, rhs);
    // If PF is one, one of the operands was NaN. This needs special handling.
    Assembler::j(assm as *mut Assembler, Condition::parity_odd, &raw mut not_nan, LabelDistance::Near);
    // Return 1 for f32.ne, 0 for all other cases.
    if matches!(cond, Condition::not_equal) {
        Assembler::movl::<Register, Immediate>(assm as *mut Assembler, dst, Immediate::new(1));
    } else {
        Assembler::xorl_register::<Register>(assm as *mut Assembler, dst, dst);
    }
    Assembler::jmp(assm as *mut Assembler, &raw mut cont, LabelDistance::Near);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    if use_apx_setzucc() {
        Assembler::setzucc(assm as *mut Assembler, cond, dst);
    } else {
        Assembler::setcc(assm as *mut Assembler, cond, dst);
        Assembler::movzxbl::<Register>(assm as *mut Assembler, dst, dst);
    }
    Assembler::bind(assm as *mut Assembler, &raw mut cont);
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f32_set_cond(
        this: *mut Self,
        cond: Condition,
        dst: Register,
        lhs: XMMRegister,
        rhs: XMMRegister,
    ) {
        emit_float_set_cond_ucomiss(this, cond, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_f64_set_cond(
        this: *mut Self,
        cond: Condition,
        dst: Register,
        lhs: XMMRegister,
        rhs: XMMRegister,
    ) {
        emit_float_set_cond_ucomisd(this, cond, dst, lhs, rhs);
    }

    /// Optional select support: Returns false if generic code (via branches)
    /// should be emitted instead.
    #[inline]
    pub unsafe fn emit_select(
        this: *mut Self,
        dst: LiftoffRegister,
        condition: Register,
        true_value: LiftoffRegister,
        false_value: LiftoffRegister,
        kind: ValueKind,
    ) -> bool {
        if !matches!(kind, ValueKind::I32 | ValueKind::I64) {
            return false;
        }
        Assembler::testl::<Register, Register>(this as *mut Assembler, condition, condition);
        if use_apx_cmovcc() {
            if matches!(kind, ValueKind::I32) {
                Assembler::cfcmovl_register(
                    this as *mut Assembler,
                    Condition::not_zero,
                    dst.gp(),
                    false_value.gp(),
                    true_value.gp(),
                );
            } else {
                Assembler::cfcmovq_register(
                    this as *mut Assembler,
                    Condition::not_zero,
                    dst.gp(),
                    false_value.gp(),
                    true_value.gp(),
                );
            }
        } else if matches!(kind, ValueKind::I32) {
            if dst.eq(false_value) {
                Assembler::cmovl(this as *mut Assembler, Condition::not_zero, dst.gp(), true_value.gp());
            } else {
                if !dst.eq(true_value) {
                    Assembler::movl::<Register, Register>(this as *mut Assembler, dst.gp(), true_value.gp());
                }
                Assembler::cmovl(this as *mut Assembler, Condition::zero, dst.gp(), false_value.gp());
            }
        } else if dst.eq(false_value) {
            Assembler::cmovq(this as *mut Assembler, Condition::not_zero, dst.gp(), true_value.gp());
        } else {
            if !dst.eq(true_value) {
                Assembler::movq::<Register, Register>(this as *mut Assembler, dst.gp(), true_value.gp());
            }
            Assembler::cmovq(this as *mut Assembler, Condition::zero, dst.gp(), false_value.gp());
        }
        true
    }

    #[inline]
    pub unsafe fn emit_smi_check(
        this: *mut Self,
        obj: Register,
        target: *mut Label,
        mode: SmiCheckMode,
        frozen: FreezeCacheState,
    ) {
        Assembler::testb_immediate(this as *mut Assembler, obj, Immediate::new(SMI_TAG_MASK as i32));
        let condition: Condition =
            if matches!(mode, SmiCheckMode::JumpOnSmi) { Condition::zero } else { Condition::not_zero };
        Assembler::j(this as *mut Assembler, condition, target, LabelDistance::Far);
    }
}

// TODO(fanchenk): Distinguish mov* if data bypass delay matter.

pub unsafe fn emit_simd_commutative_bin_op_vaddpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vaddpd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::addpd(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::addpd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vcmpeqpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vcmpeqpd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::cmpeqpd(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpeqpd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vcmpeqps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vcmpeqps(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::cmpeqps(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpeqps(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vcmpneqpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vcmpneqpd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::cmpneqpd(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpneqpd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vcmpneqps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vcmpneqps(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::cmpneqps(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpneqps(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vmulpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vmulpd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::mulpd(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::mulpd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vmulps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vmulps(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::mulps(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::mulps(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpaddb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::paddb(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpaddd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::paddd(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddq(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpaddq(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::paddq(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddq(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddsb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpaddsb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::paddsb(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddsb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddsw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpaddsw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::paddsw(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddsw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddusb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpaddusb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::paddusb(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddusb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddusw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpaddusw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::paddusw(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddusw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpaddw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpaddw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::paddw(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpand(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpand(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pand(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pand(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpavgb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpavgb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pavgb(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pavgb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpavgw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpavgw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pavgw(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pavgw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpcmpeqb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpcmpeqb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pcmpeqb(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpeqb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpcmpeqd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpcmpeqd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pcmpeqd(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpeqd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpcmpeqq(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpcmpeqq(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pcmpeqq(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpeqq(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpcmpeqw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpcmpeqw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pcmpeqw(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpeqw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaddwd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpmaddwd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pmaddwd(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaddwd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaxsb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpmaxsb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pmaxsb(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaxsb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaxsd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpmaxsd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pmaxsd(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaxsd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaxsw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpmaxsw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pmaxsw(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaxsw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaxub(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpmaxub(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pmaxub(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaxub(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaxud(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpmaxud(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pmaxud(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaxud(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmaxuw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpmaxuw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pmaxuw(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaxuw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpminsb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpminsb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pminsb(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pminsb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpminsd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpminsd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pminsd(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pminsd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpminsw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpminsw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pminsw(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pminsw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpminub(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpminub(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pminub(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pminub(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpminud(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpminud(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pminud(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pminud(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpminuw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpminuw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pminuw(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pminuw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmulhrsw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpmulhrsw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pmulhrsw(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmulhrsw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmulld(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpmulld(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pmulld(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmulld(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpmullw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpmullw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pmullw(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmullw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpor(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpor(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::por(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::por(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_commutative_bin_op_vpxor(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpxor(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::pxor(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pxor(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vaddps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vaddps(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::addps(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::addps(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vandnps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vandnps(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::andnps(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::andnps(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vcmplepd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vcmplepd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::cmplepd(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmplepd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vcmpleps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vcmpleps(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::cmpleps(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpleps(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vcmpltpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vcmpltpd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::cmpltpd(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpltpd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vcmpltps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vcmpltps(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::cmpltps(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpltps(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vdivpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vdivpd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::divpd(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::divpd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vdivps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vdivps(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::divps(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::divps(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vmaxpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vmaxpd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::maxpd(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::maxpd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vmaxps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vmaxps(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::maxps(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::maxps(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vminpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vminpd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::minpd(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::minpd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vminps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vminps(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::minps(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::minps(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpackssdw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpackssdw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::packssdw(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::packssdw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpacksswb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpacksswb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::packsswb(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::packsswb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpackusdw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpackusdw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::packusdw(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::packusdw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpackuswb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpackuswb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::packuswb(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::packuswb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpcmpgtb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpcmpgtb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::pcmpgtb(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpgtb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpcmpgtd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpcmpgtd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::pcmpgtd(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpgtd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpcmpgtw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpcmpgtw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::pcmpgtw(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpgtw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsubb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubb(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsubd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubd(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubq(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsubq(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubq(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubq(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubsb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsubsb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubsb(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubsb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubsw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsubsw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubsw(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubsw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubusb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsubusb(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubusb(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubusb(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubusw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsubusw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubusw(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubusw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vpsubw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsubw(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubw(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubw(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vsubpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vsubpd(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::subpd(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::subpd(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_non_commutative_bin_op_vsubps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vsubps(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    if dst.fp().base.eq(rhs.fp().base) {
        Assembler::movaps(assm as *mut Assembler, SCRATCH_DOUBLE_REG, rhs.fp());
        Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::subps(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(lhs.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::subps(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn emit_simd_shift_op_vpslld(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 5) - 1;
    Assembler::movq::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, count.gp());
    Assembler::andq_register::<Immediate>(assm as *mut Assembler, SCRATCH_REGISTER, Immediate::new(mask));
    MacroAssembler::movq(assm as *mut MacroAssembler, SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpslld(assm as *mut Assembler, dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::pslld(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsllq(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 6) - 1;
    Assembler::movq::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, count.gp());
    Assembler::andq_register::<Immediate>(assm as *mut Assembler, SCRATCH_REGISTER, Immediate::new(mask));
    MacroAssembler::movq(assm as *mut MacroAssembler, SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsllq(assm as *mut Assembler, dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psllq(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsllw(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 4) - 1;
    Assembler::movq::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, count.gp());
    Assembler::andq_register::<Immediate>(assm as *mut Assembler, SCRATCH_REGISTER, Immediate::new(mask));
    MacroAssembler::movq(assm as *mut MacroAssembler, SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsllw(assm as *mut Assembler, dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psllw(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsrad(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 5) - 1;
    Assembler::movq::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, count.gp());
    Assembler::andq_register::<Immediate>(assm as *mut Assembler, SCRATCH_REGISTER, Immediate::new(mask));
    MacroAssembler::movq(assm as *mut MacroAssembler, SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsrad(assm as *mut Assembler, dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrad(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsraw(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 4) - 1;
    Assembler::movq::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, count.gp());
    Assembler::andq_register::<Immediate>(assm as *mut Assembler, SCRATCH_REGISTER, Immediate::new(mask));
    MacroAssembler::movq(assm as *mut MacroAssembler, SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsraw(assm as *mut Assembler, dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psraw(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsrld(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 5) - 1;
    Assembler::movq::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, count.gp());
    Assembler::andq_register::<Immediate>(assm as *mut Assembler, SCRATCH_REGISTER, Immediate::new(mask));
    MacroAssembler::movq(assm as *mut MacroAssembler, SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsrld(assm as *mut Assembler, dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrld(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsrlq(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 6) - 1;
    Assembler::movq::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, count.gp());
    Assembler::andq_register::<Immediate>(assm as *mut Assembler, SCRATCH_REGISTER, Immediate::new(mask));
    MacroAssembler::movq(assm as *mut MacroAssembler, SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsrlq(assm as *mut Assembler, dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrlq(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_vpsrlw(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 4) - 1;
    Assembler::movq::<Register, Register>(assm as *mut Assembler, SCRATCH_REGISTER, count.gp());
    Assembler::andq_register::<Immediate>(assm as *mut Assembler, SCRATCH_REGISTER, Immediate::new(mask));
    MacroAssembler::movq(assm as *mut MacroAssembler, SCRATCH_DOUBLE_REG, SCRATCH_REGISTER);
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsrlw(assm as *mut Assembler, dst.fp(), operand.fp(), SCRATCH_DOUBLE_REG);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrlw(assm as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpslld(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 5) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpslld_u8(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::pslld_u8(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsllq(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 6) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsllq_u8(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psllq_u8(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsllw(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 4) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsllw_u8(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psllw_u8(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsrad(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 5) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsrad_u8(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrad_u8(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsraw(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 4) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsraw_u8(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psraw_u8(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsrld(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 5) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsrld_u8(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrld_u8(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsrlq(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 6) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsrlq_u8(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrlq_u8(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn emit_simd_shift_op_imm_vpsrlw(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 4) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::is_supported(CpuFeature::AVX) {
        Assembler::vpsrlw_u8(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.ne(operand.fp().base) {
            Assembler::movaps(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrlw_u8(assm as *mut Assembler, dst.fp(), shift);
    }
}

#[inline]
pub unsafe fn emit_any_true(assm: *mut LiftoffAssembler, dst: LiftoffRegister, src: LiftoffRegister) {
    if use_apx_setzucc() {
        SharedMacroAssemblerBase::ptest(assm as *mut SharedMacroAssemblerBase, src.fp(), src.fp());
        Assembler::setzucc(assm as *mut Assembler, Condition::not_equal, dst.gp());
    } else {
        Assembler::xorq_register::<Register>(assm as *mut Assembler, dst.gp(), dst.gp());
        SharedMacroAssemblerBase::ptest(assm as *mut SharedMacroAssemblerBase, src.fp(), src.fp());
        Assembler::setcc(assm as *mut Assembler, Condition::not_equal, dst.gp());
    }
}

#[inline]
pub unsafe fn emit_all_true_pcmpeqb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    src: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    let tmp = SCRATCH_DOUBLE_REG;
    if use_apx_setzucc() {
        SharedMacroAssemblerBase::pxor(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::pcmpeqb(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::ptest(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setzucc(assm as *mut Assembler, Condition::equal, dst.gp());
    } else {
        Assembler::xorq_register::<Register>(assm as *mut Assembler, dst.gp(), dst.gp());
        SharedMacroAssemblerBase::pxor(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::pcmpeqb(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::ptest(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setcc(assm as *mut Assembler, Condition::equal, dst.gp());
    }
}

#[inline]
pub unsafe fn emit_all_true_pcmpeqd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    src: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    let tmp = SCRATCH_DOUBLE_REG;
    if use_apx_setzucc() {
        SharedMacroAssemblerBase::pxor(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::pcmpeqd(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::ptest(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setzucc(assm as *mut Assembler, Condition::equal, dst.gp());
    } else {
        Assembler::xorq_register::<Register>(assm as *mut Assembler, dst.gp(), dst.gp());
        SharedMacroAssemblerBase::pxor(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::pcmpeqd(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::ptest(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setcc(assm as *mut Assembler, Condition::equal, dst.gp());
    }
}

#[inline]
pub unsafe fn emit_all_true_pcmpeqq(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    src: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    let tmp = SCRATCH_DOUBLE_REG;
    if use_apx_setzucc() {
        SharedMacroAssemblerBase::pxor(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::pcmpeqq(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::ptest(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setzucc(assm as *mut Assembler, Condition::equal, dst.gp());
    } else {
        Assembler::xorq_register::<Register>(assm as *mut Assembler, dst.gp(), dst.gp());
        SharedMacroAssemblerBase::pxor(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::pcmpeqq(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::ptest(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setcc(assm as *mut Assembler, Condition::equal, dst.gp());
    }
}

#[inline]
pub unsafe fn emit_all_true_pcmpeqw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    src: LiftoffRegister,
    mut feature: optional<CpuFeature>,
) {
    rt::scoped!(optional_2<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>, sse_scope = optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::new());
    if feature.base.base.base.base.base.has_value() {
        optional_2::<CpuFeatureScope, OptionalMoveBaseCpuFeatureScope>::emplace_liftoff_assembler(
            &raw mut sse_scope,
            &raw mut assm,
            optional::<CpuFeature>::deref_mut(&raw mut feature),
        );
    }
    let tmp = SCRATCH_DOUBLE_REG;
    if use_apx_setzucc() {
        SharedMacroAssemblerBase::pxor(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::pcmpeqw(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::ptest(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setzucc(assm as *mut Assembler, Condition::equal, dst.gp());
    } else {
        Assembler::xorq_register::<Register>(assm as *mut Assembler, dst.gp(), dst.gp());
        SharedMacroAssemblerBase::pxor(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::pcmpeqw(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::ptest(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setcc(assm as *mut Assembler, Condition::equal, dst.gp());
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn load_transform(
        this: *mut Self,
        dst: LiftoffRegister,
        src_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        type_: LoadType,
        transform: LoadTransformationKind,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
    ) {
        let src_op = get_mem_op(this, src_addr, offset_reg, offset_imm, ScaleFactor::times_1);
        *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        let memtype = type_.mem_type();
        if matches!(transform, LoadTransformationKind::Extend) {
            if memtype.op_eq(MachineType::Int8()) {
                SharedMacroAssemblerBase::pmovsxbw::<Operand>(this as *mut SharedMacroAssemblerBase, dst.fp(), src_op);
            } else if memtype.op_eq(MachineType::Uint8()) {
                SharedMacroAssemblerBase::pmovzxbw::<Operand>(this as *mut SharedMacroAssemblerBase, dst.fp(), src_op);
            } else if memtype.op_eq(MachineType::Int16()) {
                SharedMacroAssemblerBase::pmovsxwd::<Operand>(this as *mut SharedMacroAssemblerBase, dst.fp(), src_op);
            } else if memtype.op_eq(MachineType::Uint16()) {
                SharedMacroAssemblerBase::pmovzxwd::<Operand>(this as *mut SharedMacroAssemblerBase, dst.fp(), src_op);
            } else if memtype.op_eq(MachineType::Int32()) {
                SharedMacroAssemblerBase::pmovsxdq::<Operand>(this as *mut SharedMacroAssemblerBase, dst.fp(), src_op);
            } else if memtype.op_eq(MachineType::Uint32()) {
                SharedMacroAssemblerBase::pmovzxdq::<Operand>(this as *mut SharedMacroAssemblerBase, dst.fp(), src_op);
            }
        } else if matches!(transform, LoadTransformationKind::ZeroExtend) {
            if memtype.op_eq(MachineType::Int32()) {
                SharedMacroAssemblerBase::movss::<XMMRegister, Operand>(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            } else {
                SharedMacroAssemblerBase::movsd::<XMMRegister, Operand>(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            }
        } else if memtype.op_eq(MachineType::Int8()) {
            SharedMacroAssemblerBase::s128_load8_splat(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src_op,
                SCRATCH_DOUBLE_REG,
            );
        } else if memtype.op_eq(MachineType::Int16()) {
            SharedMacroAssemblerBase::s128_load16_splat(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src_op,
                SCRATCH_DOUBLE_REG,
            );
        } else if memtype.op_eq(MachineType::Int32()) {
            SharedMacroAssemblerBase::s128_load32_splat(this as *mut SharedMacroAssemblerBase, dst.fp(), src_op);
        } else if memtype.op_eq(MachineType::Int64()) {
            SharedMacroAssemblerBase::movddup::<Operand>(this as *mut SharedMacroAssemblerBase, dst.fp(), src_op);
        }
    }

    #[inline]
    pub unsafe fn load_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        src: LiftoffRegister,
        addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        type_: LoadType,
        laneidx: u8,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
    ) {
        if offset_reg.base.ne(NO_REG.base) && !i64_offset {}
        let src_op = get_mem_op(this, addr, offset_reg, offset_imm, ScaleFactor::times_1);
        let mem_type = type_.mem_type();
        if mem_type.op_eq(MachineType::Int8()) {
            SharedMacroAssemblerBase::pinsrb_operand(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src.fp(),
                src_op,
                laneidx,
                trapping_load_pc,
            );
        } else if mem_type.op_eq(MachineType::Int16()) {
            SharedMacroAssemblerBase::pinsrw_operand(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src.fp(),
                src_op,
                laneidx,
                trapping_load_pc,
            );
        } else if mem_type.op_eq(MachineType::Int32()) {
            SharedMacroAssembler::pinsrd_xmm_register_operand(
                this as *mut SharedMacroAssembler,
                dst.fp(),
                src.fp(),
                src_op,
                laneidx,
                trapping_load_pc,
            );
        } else {
            MacroAssembler::pinsrq_operand(
                this as *mut MacroAssembler,
                dst.fp(),
                src.fp(),
                src_op,
                laneidx,
                trapping_load_pc,
            );
        }
    }

    #[inline]
    pub unsafe fn store_lane(
        this: *mut Self,
        dst: Register,
        offset: Register,
        offset_imm: usize,
        src: LiftoffRegister,
        type_: StoreType,
        lane: u8,
        trapping_store_pc: *mut u32,
        i64_offset: bool,
    ) {
        if offset.base.ne(NO_REG.base) && !i64_offset {}
        let dst_op = get_mem_op(this, dst, offset, offset_imm, ScaleFactor::times_1);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        let rep = type_.mem_rep();
        if matches!(rep, MachineRepresentation::Word8) {
            SharedMacroAssemblerBase::pextrb::<Operand>(this as *mut SharedMacroAssemblerBase, dst_op, src.fp(), lane);
        } else if matches!(rep, MachineRepresentation::Word16) {
            SharedMacroAssemblerBase::pextrw::<Operand>(this as *mut SharedMacroAssemblerBase, dst_op, src.fp(), lane);
        } else if matches!(rep, MachineRepresentation::Word32) {
            SharedMacroAssemblerBase::s128_store32_lane(this as *mut SharedMacroAssemblerBase, dst_op, src.fp(), lane);
        } else {
            SharedMacroAssemblerBase::s128_store64_lane(this as *mut SharedMacroAssemblerBase, dst_op, src.fp(), lane);
        }
    }

    #[inline]
    pub unsafe fn emit_i8x16_shuffle(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
        shuffle: *const u8,
        is_swizzle: bool,
    ) {
        if is_swizzle {
            let mut imms = rt::room!([u32; 4]);
            // Shuffles that use just 1 operand are called swizzles, rhs can be ignored.
            SimdShuffle::pack16_lanes(&raw mut imms as *mut u32, shuffle);
            MacroAssembler::move_xmm_register_usize_with_low(
                this as *mut MacroAssembler,
                SCRATCH_DOUBLE_REG,
                make_uint64(imms[3], imms[2]),
                make_uint64(imms[1], imms[0]),
            );
            SharedMacroAssemblerBase::pshufb_with_mask(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                lhs.fp(),
                SCRATCH_DOUBLE_REG,
            );
            return;
        }
        let mut mask1: [usize; 2] = [0; 2];
        let mut i: i32 = 15;
        while i >= 0 {
            let lane = *shuffle.offset(i as isize);
            let j = i >> 3;
            *(&raw mut mask1 as *mut usize).offset(j as isize) <<= 8;
            *(&raw mut mask1 as *mut usize).offset(j as isize) |=
                if (lane as i32) < SIMD128_SIZE { lane as i32 } else { 0x80i32 } as usize;
            i -= 1;
        }
        MacroAssembler::move_xmm_register_usize_with_low(
            this as *mut MacroAssembler,
            SCRATCH_DOUBLE_REG2,
            mask1[1],
            mask1[0],
        );
        SharedMacroAssemblerBase::pshufb_with_mask(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            lhs.fp(),
            SCRATCH_DOUBLE_REG2,
        );
        let mut mask2: [usize; 2] = [0; 2];
        let mut i: i32 = 15;
        while i >= 0 {
            let lane = *shuffle.offset(i as isize);
            let j = i >> 3;
            *(&raw mut mask2 as *mut usize).offset(j as isize) <<= 8;
            *(&raw mut mask2 as *mut usize).offset(j as isize) |=
                if lane as i32 >= SIMD128_SIZE { (lane & 0x0F) as i32 } else { 0x80i32 } as usize;
            i -= 1;
        }
        MacroAssembler::move_xmm_register_usize_with_low(
            this as *mut MacroAssembler,
            SCRATCH_DOUBLE_REG2,
            mask2[1],
            mask2[0],
        );
        SharedMacroAssemblerBase::pshufb_with_mask(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            rhs.fp(),
            SCRATCH_DOUBLE_REG2,
        );
        SharedMacroAssemblerBase::por(this as *mut SharedMacroAssemblerBase, dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i8x16_swizzle(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        SharedMacroAssembler::i8x16_swizzle(
            this as *mut SharedMacroAssembler,
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_REGISTER,
            false,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_relaxed_swizzle(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        SharedMacroAssembler::i8x16_swizzle(
            this as *mut SharedMacroAssembler,
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_REGISTER,
            true,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_relaxed_trunc_f32x4_s(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::cvttps2dq(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_relaxed_trunc_f32x4_u(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        Self::emit_i32x4_uconvert_f32x4(this, dst, src);
    }

    #[inline]
    pub unsafe fn emit_i32x4_relaxed_trunc_f64x2_s_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::cvttpd2dq(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_relaxed_trunc_f64x2_u_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        Self::emit_i32x4_trunc_sat_f64x2_u_zero(this, dst, src);
    }

    #[inline]
    pub unsafe fn emit_s128_relaxed_laneselect(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        mask: LiftoffRegister,
        lane_width: i32,
    ) {
        // Passing {src2} first is not a typo: the x86 instructions copy from the
        // second operand when the mask is 1, contrary to the Wasm instruction.
        if lane_width == 8 {
            SharedMacroAssemblerBase::pblendvb(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src2.fp(),
                src1.fp(),
                mask.fp(),
            );
        } else if lane_width == 32 {
            SharedMacroAssemblerBase::blendvps(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src2.fp(),
                src1.fp(),
                mask.fp(),
            );
        } else if lane_width == 64 {
            SharedMacroAssemblerBase::blendvpd(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src2.fp(),
                src1.fp(),
                mask.fp(),
            );
        } else {
            unreachable!();
        }
    }

    #[inline]
    pub unsafe fn emit_i8x16_popcnt(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        MacroAssembler::i8x16_popcnt(
            this as *mut MacroAssembler,
            dst.fp(),
            src.fp(),
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG2,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::i8x16_splat(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.gp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::i16x8_splat(this as *mut SharedMacroAssemblerBase, dst.fp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::movd::<XMMRegister, Register>(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.gp(),
        );
        SharedMacroAssemblerBase::pshufd(this as *mut SharedMacroAssemblerBase, dst.fp(), dst.fp(), 0);
    }

    #[inline]
    pub unsafe fn emit_i64x2_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        MacroAssembler::movq(this as *mut MacroAssembler, dst.fp(), src.gp());
        SharedMacroAssemblerBase::movddup::<XMMRegister>(this as *mut SharedMacroAssemblerBase, dst.fp(), dst.fp());
    }

    #[inline]
    pub unsafe fn emit_f32x4_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::f32x4_splat(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_f64x2_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::movddup::<XMMRegister>(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i8x16_eq(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqb(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_ne(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqb(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
        SharedMacroAssemblerBase::pcmpeqb(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG,
        );
        SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i8x16_gt_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpcmpgtb(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_gt_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            SharedMacroAssemblerBase::movaps(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpmaxub(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
        SharedMacroAssemblerBase::pcmpeqb(this as *mut SharedMacroAssemblerBase, dst.fp(), ref_);
        SharedMacroAssemblerBase::pcmpeqb(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG,
        );
        SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i8x16_ge_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            SharedMacroAssemblerBase::movaps(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpminsb(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
        SharedMacroAssemblerBase::pcmpeqb(this as *mut SharedMacroAssemblerBase, dst.fp(), ref_);
    }

    #[inline]
    pub unsafe fn emit_i8x16_ge_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            SharedMacroAssemblerBase::movaps(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpminub(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
        SharedMacroAssemblerBase::pcmpeqb(this as *mut SharedMacroAssemblerBase, dst.fp(), ref_);
    }

    #[inline]
    pub unsafe fn emit_i16x8_eq(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_ne(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
        SharedMacroAssemblerBase::pcmpeqw(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG,
        );
        SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i16x8_gt_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpcmpgtw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_gt_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            SharedMacroAssemblerBase::movaps(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpmaxuw(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
        SharedMacroAssemblerBase::pcmpeqw(this as *mut SharedMacroAssemblerBase, dst.fp(), ref_);
        SharedMacroAssemblerBase::pcmpeqw(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG,
        );
        SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i16x8_ge_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            SharedMacroAssemblerBase::movaps(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpminsw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
        SharedMacroAssemblerBase::pcmpeqw(this as *mut SharedMacroAssemblerBase, dst.fp(), ref_);
    }

    #[inline]
    pub unsafe fn emit_i16x8_ge_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            SharedMacroAssemblerBase::movaps(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpminuw(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
        SharedMacroAssemblerBase::pcmpeqw(this as *mut SharedMacroAssemblerBase, dst.fp(), ref_);
    }

    #[inline]
    pub unsafe fn emit_i32x4_eq(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_ne(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
        SharedMacroAssemblerBase::pcmpeqd(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG,
        );
        SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i32x4_gt_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpcmpgtd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_gt_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            SharedMacroAssemblerBase::movaps(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpmaxud(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
        SharedMacroAssemblerBase::pcmpeqd(this as *mut SharedMacroAssemblerBase, dst.fp(), ref_);
        SharedMacroAssemblerBase::pcmpeqd(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG,
        );
        SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i32x4_ge_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            SharedMacroAssemblerBase::movaps(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpminsd(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
        SharedMacroAssemblerBase::pcmpeqd(this as *mut SharedMacroAssemblerBase, dst.fp(), ref_);
    }

    #[inline]
    pub unsafe fn emit_i32x4_ge_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.eq(rhs) {
            SharedMacroAssemblerBase::movaps(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, rhs.fp());
            ref_ = SCRATCH_DOUBLE_REG;
        }
        emit_simd_commutative_bin_op_vpminud(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
        SharedMacroAssemblerBase::pcmpeqd(this as *mut SharedMacroAssemblerBase, dst.fp(), ref_);
    }

    #[inline]
    pub unsafe fn emit_i64x2_eq(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqq(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i64x2_ne(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpcmpeqq(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
        SharedMacroAssemblerBase::pcmpeqq(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG,
        );
        SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, dst.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i64x2_gt_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Different register alias requirements depending on CpuFeatures supported:
        if CpuFeatures::is_supported(CpuFeature::AVX) || CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            // 1. AVX, or SSE4_2 no requirements (I64x2GtS takes care of aliasing).
            SharedMacroAssemblerBase::i64x2_gt_s(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                lhs.fp(),
                rhs.fp(),
                SCRATCH_DOUBLE_REG,
            );
        } else {
            // 2. Else, dst != lhs && dst != rhs (lhs == rhs is ok).
            if dst.eq(lhs) || dst.eq(rhs) {
                SharedMacroAssemblerBase::i64x2_gt_s(
                    this as *mut SharedMacroAssemblerBase,
                    SCRATCH_DOUBLE_REG2,
                    lhs.fp(),
                    rhs.fp(),
                    SCRATCH_DOUBLE_REG,
                );
                Assembler::movaps(this as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG2);
            } else {
                SharedMacroAssemblerBase::i64x2_gt_s(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    lhs.fp(),
                    rhs.fp(),
                    SCRATCH_DOUBLE_REG,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn emit_i64x2_ge_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Different register alias requirements depending on CpuFeatures supported:
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // 1. AVX, no requirements.
            SharedMacroAssemblerBase::i64x2_ge_s(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                lhs.fp(),
                rhs.fp(),
                SCRATCH_DOUBLE_REG,
            );
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            // 2. SSE4_2, dst != lhs.
            if dst.eq(lhs) {
                SharedMacroAssemblerBase::i64x2_ge_s(
                    this as *mut SharedMacroAssemblerBase,
                    SCRATCH_DOUBLE_REG2,
                    lhs.fp(),
                    rhs.fp(),
                    SCRATCH_DOUBLE_REG,
                );
                Assembler::movaps(this as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG2);
            } else {
                SharedMacroAssemblerBase::i64x2_ge_s(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    lhs.fp(),
                    rhs.fp(),
                    SCRATCH_DOUBLE_REG,
                );
            }
        } else {
            // 3. Else, dst != lhs && dst != rhs (lhs == rhs is ok).
            if dst.eq(lhs) || dst.eq(rhs) {
                SharedMacroAssemblerBase::i64x2_ge_s(
                    this as *mut SharedMacroAssemblerBase,
                    SCRATCH_DOUBLE_REG2,
                    lhs.fp(),
                    rhs.fp(),
                    SCRATCH_DOUBLE_REG,
                );
                Assembler::movaps(this as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG2);
            } else {
                SharedMacroAssemblerBase::i64x2_ge_s(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    lhs.fp(),
                    rhs.fp(),
                    SCRATCH_DOUBLE_REG,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn emit_f32x4_eq(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vcmpeqps(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_ne(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vcmpneqps(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_lt(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vcmpltps(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_le(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vcmpleps(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_eq(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vcmpeqpd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_ne(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vcmpneqpd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_lt(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vcmpltpd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_le(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vcmplepd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_s128_const(this: *mut Self, dst: LiftoffRegister, imms: *const u8) {
        let mut vals = rt::room!([usize; 2]);
        rt::memcpy_inline(&raw mut vals as *mut rt::c_void, imms as *const rt::c_void, size_of::<[usize; 2]>());
        MacroAssembler::move_xmm_register_usize_with_low(this as *mut MacroAssembler, dst.fp(), vals[1], vals[0]);
    }

    #[inline]
    pub unsafe fn emit_s128_not(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        MacroAssembler::s128_not(this as *mut MacroAssembler, dst.fp(), src.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_s128_and(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpand(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_s128_or(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpor(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_s128_xor(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpxor(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_s128_select(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        mask: LiftoffRegister,
    ) {
        // Ensure that we don't overwrite any inputs with the movaps below.
        // AVX10 vpternlogd and non-AVX fallback require dst == mask.
        if (use_avx10_1() || !CpuFeatures::is_supported(CpuFeature::AVX)) && !dst.eq(mask) {
            SharedMacroAssemblerBase::movaps(this as *mut SharedMacroAssemblerBase, dst.fp(), mask.fp());
            MacroAssembler::s128_select(
                this as *mut MacroAssembler,
                dst.fp(),
                dst.fp(),
                src1.fp(),
                src2.fp(),
                SCRATCH_DOUBLE_REG,
            );
        } else {
            MacroAssembler::s128_select(
                this as *mut MacroAssembler,
                dst.fp(),
                mask.fp(),
                src1.fp(),
                src2.fp(),
                SCRATCH_DOUBLE_REG,
            );
        }
    }

    #[inline]
    pub unsafe fn emit_i8x16_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        if dst.fp().base.eq(src.fp().base) {
            SharedMacroAssemblerBase::pcmpeqd(
                this as *mut SharedMacroAssemblerBase,
                SCRATCH_DOUBLE_REG,
                SCRATCH_DOUBLE_REG,
            );
            SharedMacroAssemblerBase::psignb(this as *mut SharedMacroAssemblerBase, dst.fp(), SCRATCH_DOUBLE_REG);
        } else {
            SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, dst.fp(), dst.fp());
            SharedMacroAssemblerBase::psubb(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
        }
    }

    #[inline]
    pub unsafe fn emit_v128_anytrue(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        emit_any_true(this, dst, src);
    }

    #[inline]
    pub unsafe fn emit_i8x16_alltrue(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        emit_all_true_pcmpeqb(this, dst, src, optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i8x16_bitmask(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::pmovmskb(this as *mut SharedMacroAssemblerBase, dst.gp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i8x16_shl(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::i8x16_shl_register(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.gp(),
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG2,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shli(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        SharedMacroAssemblerBase::i8x16_shl(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs as u8,
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shr_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::i8x16_shr_s_register(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.gp(),
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG2,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shri_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        SharedMacroAssemblerBase::i8x16_shr_s(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs as u8,
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shr_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::i8x16_shr_u_register(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.gp(),
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG2,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shri_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        SharedMacroAssemblerBase::i8x16_shr_u(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs as u8,
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpaddb(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_add_sat_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_commutative_bin_op_vpaddsb(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_add_sat_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_commutative_bin_op_vpaddusb(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpsubb(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_sub_sat_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_non_commutative_bin_op_vpsubsb(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_sub_sat_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_non_commutative_bin_op_vpsubusb(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_min_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpminsb(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i8x16_min_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpminub(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_max_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaxsb(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i8x16_max_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaxub(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        if dst.fp().base.eq(src.fp().base) {
            SharedMacroAssemblerBase::pcmpeqd(
                this as *mut SharedMacroAssemblerBase,
                SCRATCH_DOUBLE_REG,
                SCRATCH_DOUBLE_REG,
            );
            SharedMacroAssemblerBase::psignw(this as *mut SharedMacroAssemblerBase, dst.fp(), SCRATCH_DOUBLE_REG);
        } else {
            SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, dst.fp(), dst.fp());
            SharedMacroAssemblerBase::psubw(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
        }
    }

    #[inline]
    pub unsafe fn emit_i16x8_alltrue(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        emit_all_true_pcmpeqw(this, dst, src, optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i16x8_bitmask(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        let tmp = SCRATCH_DOUBLE_REG;
        SharedMacroAssemblerBase::packsswb(this as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::pmovmskb(this as *mut SharedMacroAssemblerBase, dst.gp(), tmp);
        Assembler::shrq_register(this as *mut Assembler, dst.gp(), Immediate::new(8));
    }

    #[inline]
    pub unsafe fn emit_i16x8_shl(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsllw(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shli(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsllw(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shr_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsraw(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shri_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsraw(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shr_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsrlw(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shri_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsrlw(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpaddw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_add_sat_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_commutative_bin_op_vpaddsw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_add_sat_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_commutative_bin_op_vpaddusw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpsubw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_sub_sat_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_non_commutative_bin_op_vpsubsw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_sub_sat_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_non_commutative_bin_op_vpsubusw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_mul(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmullw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_min_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpminsw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_min_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpminuw(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i16x8_max_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaxsw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_max_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaxuw(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i16x8_extadd_pairwise_i8x16_s(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler::i16x8_ext_add_pairwise_i8x16_s(
            this as *mut SharedMacroAssembler,
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extadd_pairwise_i8x16_u(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler::i16x8_ext_add_pairwise_i8x16_u(
            this as *mut SharedMacroAssembler,
            dst.fp(),
            src.fp(),
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extmul_low_i8x16_s(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::i16x8_ext_mul_low(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
            /* is_signed= */ true,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extmul_low_i8x16_u(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::i16x8_ext_mul_low(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
            /* is_signed= */ false,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extmul_high_i8x16_s(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::i16x8_ext_mul_high_s(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extmul_high_i8x16_u(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::i16x8_ext_mul_high_u(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_q15mulr_sat_s(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::i16x8_q15_mul_r_sat_s(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_relaxed_q15mulr_s(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        emit_simd_commutative_bin_op_vpmulhrsw(
            this,
            dst,
            src1,
            src2,
            optional::<CpuFeature>::from_v(CpuFeature::SSSE3),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_dot_i8x16_i7x16_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        let mut lhs_src = lhs.fp();
        if !CpuFeatures::is_supported(CpuFeature::AVX) && dst.eq(lhs) && !dst.eq(rhs) {
            Assembler::movdqa_xmm_register_xmm_register(this as *mut Assembler, SCRATCH_DOUBLE_REG, lhs.fp());
            lhs_src = SCRATCH_DOUBLE_REG;
        }
        SharedMacroAssemblerBase::i16x8_dot_i8x16_i7x16_s(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs_src,
            rhs.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_dot_i8x16_i7x16_add_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
        acc: LiftoffRegister,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX_VNNI) || CpuFeatures::is_supported(CpuFeature::AVX_VNNI_INT8) {
            SharedMacroAssemblerBase::i32x4_dot_i8x16_i7x16_add_s(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                lhs.fp(),
                rhs.fp(),
                acc.fp(),
                SCRATCH_DOUBLE_REG,
                SCRATCH_DOUBLE_REG,
            );
        } else {
            let tmp1 = Self::get_unused_register_reg_class(
                this,
                TMP_RC,
                LiftoffRegList::with_regs_liftoff_register(dst, lhs, rhs, acc),
            );
            let tmp2 = Self::get_unused_register_reg_class(
                this,
                TMP_RC,
                LiftoffRegList::with_regs_liftoff_register_liftoff_register(dst, lhs, rhs, acc, tmp1),
            );
            SharedMacroAssemblerBase::i32x4_dot_i8x16_i7x16_add_s(
                this as *mut SharedMacroAssemblerBase,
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
    pub unsafe fn emit_i32x4_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        if dst.fp().base.eq(src.fp().base) {
            SharedMacroAssemblerBase::pcmpeqd(
                this as *mut SharedMacroAssemblerBase,
                SCRATCH_DOUBLE_REG,
                SCRATCH_DOUBLE_REG,
            );
            SharedMacroAssemblerBase::psignd(this as *mut SharedMacroAssemblerBase, dst.fp(), SCRATCH_DOUBLE_REG);
        } else {
            SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, dst.fp(), dst.fp());
            SharedMacroAssemblerBase::psubd(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
        }
    }

    #[inline]
    pub unsafe fn emit_i32x4_alltrue(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        emit_all_true_pcmpeqd(this, dst, src, optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT));
    }

    #[inline]
    pub unsafe fn emit_i32x4_bitmask(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::movmskps(this as *mut SharedMacroAssemblerBase, dst.gp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_shl(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpslld(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shli(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpslld(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shr_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsrad(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shri_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsrad(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shr_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsrld(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shri_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsrld(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpaddd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpsubd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_mul(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmulld(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i32x4_min_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpminsd(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i32x4_min_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpminud(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i32x4_max_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaxsd(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i32x4_max_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpmaxud(this, dst, lhs, rhs, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i32x4_dot_i16x8_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_commutative_bin_op_vpmaddwd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_extadd_pairwise_i16x8_s(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler::i32x4_ext_add_pairwise_i16x8_s(
            this as *mut SharedMacroAssembler,
            dst.fp(),
            src.fp(),
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_extadd_pairwise_i16x8_u(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::i32x4_ext_add_pairwise_i16x8_u(
            this as *mut SharedMacroAssemblerBase,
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
    assm: *mut LiftoffAssembler,
    dst: XMMRegister,
    src1: XMMRegister,
    src2: XMMRegister,
    low: bool,
    is_signed: bool,
) {
    // i32x4_ext_mul requires dst == src1 if AVX is not supported.
    if CpuFeatures::is_supported(CpuFeature::AVX) || dst.base.eq(src1.base) {
        SharedMacroAssemblerBase::i32x4_ext_mul(
            assm as *mut SharedMacroAssemblerBase,
            dst,
            src1,
            src2,
            SCRATCH_DOUBLE_REG,
            low,
            is_signed,
        );
    } else if dst.base.ne(src2.base) {
        // dst != src1 && dst != src2
        Assembler::movaps(assm as *mut Assembler, dst, src1);
        SharedMacroAssemblerBase::i32x4_ext_mul(
            assm as *mut SharedMacroAssemblerBase,
            dst,
            dst,
            src2,
            SCRATCH_DOUBLE_REG,
            low,
            is_signed,
        );
    } else {
        // dst == src2
        // Extended multiplication is commutative,
        Assembler::movaps(assm as *mut Assembler, dst, src2);
        SharedMacroAssemblerBase::i32x4_ext_mul(
            assm as *mut SharedMacroAssemblerBase,
            dst,
            dst,
            src1,
            SCRATCH_DOUBLE_REG,
            low,
            is_signed,
        );
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i32x4_extmul_low_i16x8_s(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        i32x4_ext_mul_helper(this, dst.fp(), src1.fp(), src2.fp(), /* low= */ true, /* is_signed= */ true);
    }

    #[inline]
    pub unsafe fn emit_i32x4_extmul_low_i16x8_u(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        i32x4_ext_mul_helper(this, dst.fp(), src1.fp(), src2.fp(), /* low= */ true, /* is_signed= */ false);
    }

    #[inline]
    pub unsafe fn emit_i32x4_extmul_high_i16x8_s(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        i32x4_ext_mul_helper(this, dst.fp(), src1.fp(), src2.fp(), /* low= */ false, /* is_signed= */ true);
    }

    #[inline]
    pub unsafe fn emit_i32x4_extmul_high_i16x8_u(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        i32x4_ext_mul_helper(this, dst.fp(), src1.fp(), src2.fp(), /* low= */ false, /* is_signed= */ false);
    }

    #[inline]
    pub unsafe fn emit_i64x2_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::i64x2_neg(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_alltrue(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        emit_all_true_pcmpeqq(this, dst, src, optional::<CpuFeature>::from_v(CpuFeature::SSE4_1));
    }

    #[inline]
    pub unsafe fn emit_i64x2_shl(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsllq(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i64x2_shli(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsllq(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i64x2_shr_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        MacroAssembler::i64x2_shr_s_register(
            this as *mut MacroAssembler,
            dst.fp(),
            lhs.fp(),
            rhs.gp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG2,
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_shri_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        MacroAssembler::i64x2_shr_s(
            this as *mut MacroAssembler,
            dst.fp(),
            lhs.fp(),
            (rhs & 0x3F) as u8,
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_shr_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_shift_op_vpsrlq(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i64x2_shri_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        emit_simd_shift_op_imm_vpsrlq(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i64x2_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vpaddq(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vpsubq(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_mul(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        if use_avx10_1() {
            MacroAssembler::i64x2_mul(
                this as *mut MacroAssembler,
                dst.fp(),
                lhs.fp(),
                rhs.fp(),
                RegisterBase::<XMMRegister>::no_reg(),
                RegisterBase::<XMMRegister>::no_reg(),
            );
        } else {
            let tmp1 = Self::get_unused_register_reg_class(
                this,
                EMIT_I64X2_MUL_TMP_RC,
                LiftoffRegList::with_regs_2::<LiftoffRegister>(dst, lhs, rhs),
            );
            let tmp2 = Self::get_unused_register_reg_class(
                this,
                EMIT_I64X2_MUL_TMP_RC,
                LiftoffRegList::with_regs_liftoff_register(dst, lhs, rhs, tmp1),
            );
            MacroAssembler::i64x2_mul(this as *mut MacroAssembler, dst.fp(), lhs.fp(), rhs.fp(), tmp1.fp(), tmp2.fp());
        }
    }
}

pub const EMIT_I64X2_MUL_TMP_RC: RegClass = RegClass::FpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i64x2_extmul_low_i32x4_s(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::i64x2_ext_mul(
            this as *mut SharedMacroAssemblerBase,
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
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::i64x2_ext_mul(
            this as *mut SharedMacroAssemblerBase,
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
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::i64x2_ext_mul(
            this as *mut SharedMacroAssemblerBase,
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
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::i64x2_ext_mul(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            SCRATCH_DOUBLE_REG,
            /* low= */ false,
            /* is_signed= */ false,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_bitmask(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::movmskpd(this as *mut SharedMacroAssemblerBase, dst.gp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i64x2_sconvert_i32x4_low(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::pmovsxdq::<XMMRegister>(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i64x2_sconvert_i32x4_high(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::i64x2_s_convert_i32x4_high(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i64x2_uconvert_i32x4_low(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::pmovzxdq::<XMMRegister>(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i64x2_uconvert_i32x4_high(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::i64x2_u_convert_i32x4_high(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler::absps(this as *mut SharedMacroAssembler, dst.fp(), src.fp(), SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_f32x4_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler::negps(this as *mut SharedMacroAssembler, dst.fp(), src.fp(), SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_f32x4_sqrt(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::sqrtps(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_f32x4_ceil(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::roundps(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            RoundingMode::RoundUp,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_floor(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::roundps(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            RoundingMode::RoundDown,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_trunc(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::roundps(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            RoundingMode::RoundToZero,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_nearest_int(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::roundps(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            RoundingMode::RoundToNearest,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Addition is not commutative in the presence of NaNs.
        emit_simd_non_commutative_bin_op_vaddps(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vsubps(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_mul(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vmulps(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_div(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vdivps(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_min(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::f32x4_min(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_max(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::f32x4_max(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_pmin(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Due to the way minps works, pmin(a, b) = minps(b, a).
        emit_simd_non_commutative_bin_op_vminps(
            this,
            dst,
            rhs,
            lhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_pmax(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Due to the way maxps works, pmax(a, b) = maxps(b, a).
        emit_simd_non_commutative_bin_op_vmaxps(
            this,
            dst,
            rhs,
            lhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_relaxed_min(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_non_commutative_bin_op_vminps(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_relaxed_max(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_non_commutative_bin_op_vmaxps(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler::abspd(this as *mut SharedMacroAssembler, dst.fp(), src.fp(), SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_f64x2_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler::negpd(this as *mut SharedMacroAssembler, dst.fp(), src.fp(), SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn emit_f64x2_sqrt(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::sqrtpd(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_f64x2_ceil(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::roundpd(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            RoundingMode::RoundUp,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64x2_floor(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::roundpd(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            RoundingMode::RoundDown,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64x2_trunc(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::roundpd(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            RoundingMode::RoundToZero,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64x2_nearest_int(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::roundpd(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            RoundingMode::RoundToNearest,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64x2_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vaddpd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vsubpd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_mul(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_commutative_bin_op_vmulpd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_div(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vdivpd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_min(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::f64x2_min(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_max(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::f64x2_max(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_relaxed_min(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_non_commutative_bin_op_vminpd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_relaxed_max(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_non_commutative_bin_op_vmaxpd(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_pmin(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Due to the way minpd works, pmin(a, b) = minpd(b, a).
        emit_simd_non_commutative_bin_op_vminpd(
            this,
            dst,
            rhs,
            lhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_pmax(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Due to the way maxpd works, pmax(a, b) = maxpd(b, a).
        emit_simd_non_commutative_bin_op_vmaxpd(
            this,
            dst,
            rhs,
            lhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_convert_low_i32x4_s(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::cvtdq2pd(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_f64x2_convert_low_i32x4_u(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler::f64x2_convert_low_i32x4_u(
            this as *mut SharedMacroAssembler,
            dst.fp(),
            src.fp(),
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_promote_low_f32x4(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::cvtps2pd::<XMMRegister>(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_sconvert_f32x4(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler::i32x4_s_convert_f32x4(
            this as *mut SharedMacroAssembler,
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_uconvert_f32x4(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler::i32x4_trunc_f32x4_u(
            this as *mut SharedMacroAssembler,
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG2,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_sconvert_i32x4(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::cvtdq2ps(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_f32x4_uconvert_i32x4(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::pxor(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG); // Zeros.
        SharedMacroAssemblerBase::pblendw::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            src.fp(),
            0x55,
        ); // Get lo 16 bits.
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpsubd(this as *mut Assembler, dst.fp(), src.fp(), SCRATCH_DOUBLE_REG); // Get hi 16 bits.
        } else {
            if dst.fp().base.ne(src.fp().base) {
                Assembler::movaps(this as *mut Assembler, dst.fp(), src.fp());
            }
            Assembler::psubd(this as *mut Assembler, dst.fp(), SCRATCH_DOUBLE_REG);
        }
        SharedMacroAssemblerBase::cvtdq2ps(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG,
        ); // Convert lo exactly.
        SharedMacroAssemblerBase::psrld(this as *mut SharedMacroAssemblerBase, dst.fp(), 1); // Divide by 2 to get in unsigned range.
        SharedMacroAssemblerBase::cvtdq2ps(this as *mut SharedMacroAssemblerBase, dst.fp(), dst.fp()); // Convert hi, exactly.
        SharedMacroAssemblerBase::addps(this as *mut SharedMacroAssemblerBase, dst.fp(), dst.fp()); // Double hi, exactly.
        SharedMacroAssemblerBase::addps(this as *mut SharedMacroAssemblerBase, dst.fp(), SCRATCH_DOUBLE_REG); // Add hi and lo, may round.
    }

    #[inline]
    pub unsafe fn emit_f32x4_demote_f64x2_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::cvtpd2ps(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i8x16_sconvert_i16x8(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_non_commutative_bin_op_vpacksswb(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_uconvert_i16x8(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_non_commutative_bin_op_vpackuswb(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_sconvert_i32x4(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_non_commutative_bin_op_vpackssdw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_uconvert_i32x4(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_non_commutative_bin_op_vpackusdw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_v(CpuFeature::SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_sconvert_i8x16_low(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::pmovsxbw::<XMMRegister>(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i16x8_sconvert_i8x16_high(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::i16x8_s_convert_i8x16_high(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i16x8_uconvert_i8x16_low(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::pmovzxbw::<XMMRegister>(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i16x8_uconvert_i8x16_high(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::i16x8_u_convert_i8x16_high(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_sconvert_i16x8_low(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::pmovsxwd::<XMMRegister>(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_sconvert_i16x8_high(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::i32x4_s_convert_i16x8_high(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_uconvert_i16x8_low(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::pmovzxwd::<XMMRegister>(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_uconvert_i16x8_high(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::i32x4_u_convert_i16x8_high(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_trunc_sat_f64x2_s_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler::i32x4_trunc_sat_f64x2_s_zero(
            this as *mut SharedMacroAssembler,
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_trunc_sat_f64x2_u_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler::i32x4_trunc_sat_f64x2_u_zero(
            this as *mut SharedMacroAssembler,
            dst.fp(),
            src.fp(),
            SCRATCH_DOUBLE_REG,
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn emit_s128_and_not(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        emit_simd_non_commutative_bin_op_vandnps(
            this,
            dst,
            rhs,
            lhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_rounding_average_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_commutative_bin_op_vpavgb(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_rounding_average_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        emit_simd_commutative_bin_op_vpavgw(
            this,
            dst,
            lhs,
            rhs,
            optional::<CpuFeature>::from_nullopt_t_cpu_feature(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::pabsb(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i16x8_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::pabsw(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::pabsd(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i64x2_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        MacroAssembler::i64x2_abs(this as *mut MacroAssembler, dst.fp(), src.fp(), SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn emit_i8x16_extract_lane_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        SharedMacroAssemblerBase::pextrb::<Register>(
            this as *mut SharedMacroAssemblerBase,
            dst.gp(),
            lhs.fp(),
            imm_lane_idx,
        );
        Assembler::movsxbl(this as *mut Assembler, dst.gp(), dst.gp());
    }

    #[inline]
    pub unsafe fn emit_i8x16_extract_lane_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        SharedMacroAssemblerBase::pextrb::<Register>(
            this as *mut SharedMacroAssemblerBase,
            dst.gp(),
            lhs.fp(),
            imm_lane_idx,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extract_lane_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        SharedMacroAssemblerBase::pextrw::<Register>(
            this as *mut SharedMacroAssemblerBase,
            dst.gp(),
            lhs.fp(),
            imm_lane_idx,
        );
        Assembler::movsxwl(this as *mut Assembler, dst.gp(), dst.gp());
    }

    #[inline]
    pub unsafe fn emit_i16x8_extract_lane_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        SharedMacroAssemblerBase::pextrw::<Register>(
            this as *mut SharedMacroAssemblerBase,
            dst.gp(),
            lhs.fp(),
            imm_lane_idx,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_extract_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        SharedMacroAssembler::pextrd(this as *mut SharedMacroAssembler, dst.gp(), lhs.fp(), imm_lane_idx);
    }

    #[inline]
    pub unsafe fn emit_i64x2_extract_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        MacroAssembler::pextrq(this as *mut MacroAssembler, dst.gp(), lhs.fp(), imm_lane_idx as i8);
    }

    #[inline]
    pub unsafe fn emit_f32x4_extract_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        SharedMacroAssemblerBase::f32x4_extract_lane(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            imm_lane_idx,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_extract_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        SharedMacroAssemblerBase::f64x2_extract_lane(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            imm_lane_idx,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_replace_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpinsrb(this as *mut Assembler, dst.fp(), src1.fp(), src2.gp(), imm_lane_idx);
        } else {
            if dst.fp().base.ne(src1.fp().base) {
                Assembler::movaps(this as *mut Assembler, dst.fp(), src1.fp());
            }
            Assembler::pinsrb(this as *mut Assembler, dst.fp(), src2.gp(), imm_lane_idx);
        }
    }

    #[inline]
    pub unsafe fn emit_i16x8_replace_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpinsrw(this as *mut Assembler, dst.fp(), src1.fp(), src2.gp(), imm_lane_idx);
        } else {
            if dst.fp().base.ne(src1.fp().base) {
                Assembler::movaps(this as *mut Assembler, dst.fp(), src1.fp());
            }
            Assembler::pinsrw(this as *mut Assembler, dst.fp(), src2.gp(), imm_lane_idx);
        }
    }

    #[inline]
    pub unsafe fn emit_i32x4_replace_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpinsrd(this as *mut Assembler, dst.fp(), src1.fp(), src2.gp(), imm_lane_idx);
        } else {
            if dst.fp().base.ne(src1.fp().base) {
                Assembler::movaps(this as *mut Assembler, dst.fp(), src1.fp());
            }
            Assembler::pinsrd(this as *mut Assembler, dst.fp(), src2.gp(), imm_lane_idx);
        }
    }

    #[inline]
    pub unsafe fn emit_i64x2_replace_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vpinsrq(this as *mut Assembler, dst.fp(), src1.fp(), src2.gp(), imm_lane_idx);
        } else {
            if dst.fp().base.ne(src1.fp().base) {
                Assembler::movaps(this as *mut Assembler, dst.fp(), src1.fp());
            }
            Assembler::pinsrq(this as *mut Assembler, dst.fp(), src2.gp(), imm_lane_idx);
        }
    }

    #[inline]
    pub unsafe fn emit_f32x4_replace_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Assembler::vinsertps(this as *mut Assembler, dst.fp(), src1.fp(), src2.fp(), (imm_lane_idx << 4) & 0x30);
        } else {
            if dst.fp().base.ne(src1.fp().base) {
                Assembler::movaps(this as *mut Assembler, dst.fp(), src1.fp());
            }
            Assembler::insertps(this as *mut Assembler, dst.fp(), src2.fp(), (imm_lane_idx << 4) & 0x30);
        }
    }

    #[inline]
    pub unsafe fn emit_f64x2_replace_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        SharedMacroAssemblerBase::f64x2_replace_lane(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            imm_lane_idx,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_qfma(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::f32x4_qfma(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            src3.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_qfms(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::f32x4_qfms(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            src3.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_qfma(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::f64x2_qfma(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            src3.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_qfms(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::f64x2_qfms(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            src3.fp(),
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn emit_f16x8_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        MacroAssembler::f16x8_splat(this as *mut MacroAssembler, dst.fp(), src.fp());
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_extract_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        SharedMacroAssemblerBase::pextrw::<Register>(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_REGISTER,
            lhs.fp(),
            imm_lane_idx,
        );
        Assembler::vmovd(this as *mut Assembler, dst.fp(), SCRATCH_REGISTER);
        Assembler::vcvtph2ps(this as *mut Assembler, dst.fp(), dst.fp());
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_replace_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        imm_lane_idx: u8,
    ) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        Assembler::vcvtps2ph_xmm_register(this as *mut Assembler, SCRATCH_DOUBLE_REG, src2.fp(), 0);
        Assembler::vmovd_register(this as *mut Assembler, SCRATCH_REGISTER, SCRATCH_DOUBLE_REG);
        Assembler::vpinsrw(this as *mut Assembler, dst.fp(), src1.fp(), SCRATCH_REGISTER, imm_lane_idx);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        SharedMacroAssembler::absph(this as *mut SharedMacroAssembler, dst.fp(), src.fp(), SCRATCH_REGISTER);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        SharedMacroAssembler::negph(this as *mut SharedMacroAssembler, dst.fp(), src.fp(), SCRATCH_REGISTER);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_sqrt(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if use_avx10_1() {
            Assembler::vsqrtph(this as *mut Assembler, dst.fp(), src.fp());
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, ydst, src.fp());
        Assembler::vsqrtps_ymm_register(this as *mut Assembler, ydst, ydst);
        Assembler::vcvtps2ph(this as *mut Assembler, dst.fp(), ydst, 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_ceil(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if use_avx10_1() {
            Assembler::vrndscaleph(this as *mut Assembler, dst.fp(), src.fp(), RoundingMode::RoundUp);
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, ydst, src.fp());
        Assembler::vroundps_ymm_register(this as *mut Assembler, ydst, ydst, RoundingMode::RoundUp);
        Assembler::vcvtps2ph(this as *mut Assembler, dst.fp(), ydst, 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_floor(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if use_avx10_1() {
            Assembler::vrndscaleph(this as *mut Assembler, dst.fp(), src.fp(), RoundingMode::RoundDown);
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, ydst, src.fp());
        Assembler::vroundps_ymm_register(this as *mut Assembler, ydst, ydst, RoundingMode::RoundDown);
        Assembler::vcvtps2ph(this as *mut Assembler, dst.fp(), ydst, 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_trunc(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if use_avx10_1() {
            Assembler::vrndscaleph(this as *mut Assembler, dst.fp(), src.fp(), RoundingMode::RoundToZero);
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, ydst, src.fp());
        Assembler::vroundps_ymm_register(this as *mut Assembler, ydst, ydst, RoundingMode::RoundToZero);
        Assembler::vcvtps2ph(this as *mut Assembler, dst.fp(), ydst, 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_nearest_int(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if use_avx10_1() {
            Assembler::vrndscaleph(this as *mut Assembler, dst.fp(), src.fp(), RoundingMode::RoundToNearest);
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        Assembler::vcvtph2ps_ymm_register(this as *mut Assembler, ydst, src.fp());
        Assembler::vroundps_ymm_register(this as *mut Assembler, ydst, ydst, RoundingMode::RoundToNearest);
        Assembler::vcvtps2ph(this as *mut Assembler, dst.fp(), ydst, 0);
        true
    }
}

pub unsafe fn f16x8_cmp_op_via_f32_vcmpeqps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) {
        return false;
    }
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, SCRATCH_SIMD256_REG, rhs.fp());
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, ydst, lhs.fp());
    Assembler::vcmpeqps_ymm_register(assm as *mut Assembler, ydst, ydst, SCRATCH_SIMD256_REG);
    Assembler::vextractf128(assm as *mut Assembler, SCRATCH_DOUBLE_REG, ydst, 1);
    Assembler::vpackssdw(assm as *mut Assembler, dst.fp(), dst.fp(), SCRATCH_DOUBLE_REG);
    true
}

pub unsafe fn f16x8_cmp_op_via_f32_vcmpleps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) {
        return false;
    }
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, SCRATCH_SIMD256_REG, rhs.fp());
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, ydst, lhs.fp());
    Assembler::vcmpleps_ymm_register(assm as *mut Assembler, ydst, ydst, SCRATCH_SIMD256_REG);
    Assembler::vextractf128(assm as *mut Assembler, SCRATCH_DOUBLE_REG, ydst, 1);
    Assembler::vpackssdw(assm as *mut Assembler, dst.fp(), dst.fp(), SCRATCH_DOUBLE_REG);
    true
}

pub unsafe fn f16x8_cmp_op_via_f32_vcmpltps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) {
        return false;
    }
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, SCRATCH_SIMD256_REG, rhs.fp());
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, ydst, lhs.fp());
    Assembler::vcmpltps_ymm_register(assm as *mut Assembler, ydst, ydst, SCRATCH_SIMD256_REG);
    Assembler::vextractf128(assm as *mut Assembler, SCRATCH_DOUBLE_REG, ydst, 1);
    Assembler::vpackssdw(assm as *mut Assembler, dst.fp(), dst.fp(), SCRATCH_DOUBLE_REG);
    true
}

pub unsafe fn f16x8_cmp_op_via_f32_vcmpneqps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) {
        return false;
    }
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, SCRATCH_SIMD256_REG, rhs.fp());
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, ydst, lhs.fp());
    Assembler::vcmpneqps_ymm_register(assm as *mut Assembler, ydst, ydst, SCRATCH_SIMD256_REG);
    Assembler::vextractf128(assm as *mut Assembler, SCRATCH_DOUBLE_REG, ydst, 1);
    Assembler::vpackssdw(assm as *mut Assembler, dst.fp(), dst.fp(), SCRATCH_DOUBLE_REG);
    true
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_eq(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        f16x8_cmp_op_via_f32_vcmpeqps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_ne(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        f16x8_cmp_op_via_f32_vcmpneqps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_lt(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        f16x8_cmp_op_via_f32_vcmpltps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_le(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        f16x8_cmp_op_via_f32_vcmpleps(this, dst, lhs, rhs)
    }
}

pub unsafe fn f16x8_bin_op_via_f32_vaddps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
        return false;
    }
    let tmp = LiftoffAssembler::get_unused_register_reg_class(
        assm,
        RES_RC,
        LiftoffRegList::with_regs_2::<LiftoffRegister>(dst, lhs, rhs),
    );
    let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, ytmp, lhs.fp());
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, SCRATCH_SIMD256_REG, rhs.fp());
    Assembler::vaddps_ymm_register(assm as *mut Assembler, ydst, ytmp, SCRATCH_SIMD256_REG);
    Assembler::vcvtps2ph(assm as *mut Assembler, dst.fp(), ydst, 0);
    true
}

pub unsafe fn f16x8_bin_op_via_f32_vdivps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
        return false;
    }
    let tmp = LiftoffAssembler::get_unused_register_reg_class(
        assm,
        RES_RC,
        LiftoffRegList::with_regs_2::<LiftoffRegister>(dst, lhs, rhs),
    );
    let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, ytmp, lhs.fp());
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, SCRATCH_SIMD256_REG, rhs.fp());
    Assembler::vdivps_ymm_register(assm as *mut Assembler, ydst, ytmp, SCRATCH_SIMD256_REG);
    Assembler::vcvtps2ph(assm as *mut Assembler, dst.fp(), ydst, 0);
    true
}

pub unsafe fn f16x8_bin_op_via_f32_vmaxps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
        return false;
    }
    let tmp = LiftoffAssembler::get_unused_register_reg_class(
        assm,
        RES_RC,
        LiftoffRegList::with_regs_2::<LiftoffRegister>(dst, lhs, rhs),
    );
    let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, ytmp, lhs.fp());
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, SCRATCH_SIMD256_REG, rhs.fp());
    Assembler::vmaxps_ymm_register(assm as *mut Assembler, ydst, ytmp, SCRATCH_SIMD256_REG);
    Assembler::vcvtps2ph(assm as *mut Assembler, dst.fp(), ydst, 0);
    true
}

pub unsafe fn f16x8_bin_op_via_f32_vminps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
        return false;
    }
    let tmp = LiftoffAssembler::get_unused_register_reg_class(
        assm,
        RES_RC,
        LiftoffRegList::with_regs_2::<LiftoffRegister>(dst, lhs, rhs),
    );
    let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, ytmp, lhs.fp());
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, SCRATCH_SIMD256_REG, rhs.fp());
    Assembler::vminps_ymm_register(assm as *mut Assembler, ydst, ytmp, SCRATCH_SIMD256_REG);
    Assembler::vcvtps2ph(assm as *mut Assembler, dst.fp(), ydst, 0);
    true
}

pub unsafe fn f16x8_bin_op_via_f32_vmulps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
        return false;
    }
    let tmp = LiftoffAssembler::get_unused_register_reg_class(
        assm,
        RES_RC,
        LiftoffRegList::with_regs_2::<LiftoffRegister>(dst, lhs, rhs),
    );
    let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, ytmp, lhs.fp());
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, SCRATCH_SIMD256_REG, rhs.fp());
    Assembler::vmulps_ymm_register(assm as *mut Assembler, ydst, ytmp, SCRATCH_SIMD256_REG);
    Assembler::vcvtps2ph(assm as *mut Assembler, dst.fp(), ydst, 0);
    true
}

pub unsafe fn f16x8_bin_op_via_f32_vsubps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
        return false;
    }
    let tmp = LiftoffAssembler::get_unused_register_reg_class(
        assm,
        RES_RC,
        LiftoffRegList::with_regs_2::<LiftoffRegister>(dst, lhs, rhs),
    );
    let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, ytmp, lhs.fp());
    Assembler::vcvtph2ps_ymm_register(assm as *mut Assembler, SCRATCH_SIMD256_REG, rhs.fp());
    Assembler::vsubps_ymm_register(assm as *mut Assembler, ydst, ytmp, SCRATCH_SIMD256_REG);
    Assembler::vcvtps2ph(assm as *mut Assembler, dst.fp(), ydst, 0);
    true
}

pub const RES_RC: RegClass = RegClass::FpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_add(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if use_avx10_1() {
            Assembler::vaddph(this as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
            return true;
        }
        f16x8_bin_op_via_f32_vaddps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_sub(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if use_avx10_1() {
            Assembler::vsubph(this as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
            return true;
        }
        f16x8_bin_op_via_f32_vsubps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_mul(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if use_avx10_1() {
            Assembler::vmulph(this as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
            return true;
        }
        f16x8_bin_op_via_f32_vmulps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_div(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if use_avx10_1() {
            Assembler::vdivph(this as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
            return true;
        }
        f16x8_bin_op_via_f32_vdivps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_min(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if !use_avx10_1() && !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        let tmp = Self::get_unused_register_reg_class(
            this,
            EMIT_F16X8_MIN_RES_RC,
            LiftoffRegList::with_regs_2::<LiftoffRegister>(dst, lhs, rhs),
        );
        let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        MacroAssembler::f16x8_min(this as *mut MacroAssembler, ydst, lhs.fp(), rhs.fp(), SCRATCH_SIMD256_REG, ytmp);
        true
    }
}

pub const EMIT_F16X8_MIN_RES_RC: RegClass = RegClass::FpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_max(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if !use_avx10_1() && !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        let tmp = Self::get_unused_register_reg_class(
            this,
            EMIT_F16X8_MAX_RES_RC,
            LiftoffRegList::with_regs_2::<LiftoffRegister>(dst, lhs, rhs),
        );
        let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        MacroAssembler::f16x8_max(this as *mut MacroAssembler, ydst, lhs.fp(), rhs.fp(), SCRATCH_SIMD256_REG, ytmp);
        true
    }
}

pub const EMIT_F16X8_MAX_RES_RC: RegClass = RegClass::FpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_pmin(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if use_avx10_1() {
            Assembler::vminph(this as *mut Assembler, dst.fp(), rhs.fp(), lhs.fp());
            return true;
        }
        // Due to the way minps works, pmin(a, b) = minps(b, a).
        f16x8_bin_op_via_f32_vminps(this, dst, rhs, lhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_pmax(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if use_avx10_1() {
            Assembler::vmaxph(this as *mut Assembler, dst.fp(), rhs.fp(), lhs.fp());
            return true;
        }
        // Due to the way maxps works, pmax(a, b) = maxps(b, a).
        f16x8_bin_op_via_f32_vmaxps(this, dst, rhs, lhs)
    }

    #[inline]
    pub unsafe fn emit_i16x8_sconvert_f16x8(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        MacroAssembler::i16x8_s_convert_f16x8(
            this as *mut MacroAssembler,
            ydst,
            src.fp(),
            SCRATCH_SIMD256_REG,
            SCRATCH_REGISTER,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_i16x8_uconvert_f16x8(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        MacroAssembler::i16x8_trunc_f16x8_u(this as *mut MacroAssembler, ydst, src.fp(), SCRATCH_SIMD256_REG);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_sconvert_i16x8(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        MacroAssembler::f16x8_s_convert_i16x8(this as *mut MacroAssembler, dst.fp(), src.fp(), SCRATCH_SIMD256_REG);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_uconvert_i16x8(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        MacroAssembler::f16x8_u_convert_i16x8(this as *mut MacroAssembler, dst.fp(), src.fp(), SCRATCH_SIMD256_REG);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_demote_f32x4_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        Assembler::vcvtps2ph_xmm_register(this as *mut Assembler, dst.fp(), src.fp(), 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_demote_f64x2_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return false;
        }
        let tmp = Self::get_unused_register_reg_class(this, RegClass::GpReg, LiftoffRegList::new());
        let ftmp = Self::get_unused_register_reg_class(
            this,
            RegClass::FpReg,
            LiftoffRegList::with_regs_3::<LiftoffRegister>(dst, src),
        );
        let ftmp2 = Self::get_unused_register_reg_class(
            this,
            RegClass::FpReg,
            LiftoffRegList::with_regs_2::<LiftoffRegister>(dst, src, ftmp),
        );
        SharedMacroAssemblerBase::f64x2_extract_lane(this as *mut SharedMacroAssemblerBase, ftmp.fp(), src.fp(), 1);
        MacroAssembler::cvtpd2ph(this as *mut MacroAssembler, ftmp2.fp(), ftmp.fp(), tmp.gp());
        // Cvtpd2ph requires dst and src to not overlap.
        if dst.eq(src) {
            Self::move_xmm_register(this, ftmp.fp(), src.fp(), ValueKind::F64);
            MacroAssembler::cvtpd2ph(this as *mut MacroAssembler, dst.fp(), ftmp.fp(), tmp.gp());
        } else {
            MacroAssembler::cvtpd2ph(this as *mut MacroAssembler, dst.fp(), src.fp(), tmp.gp());
        }
        Assembler::vmovd_register(this as *mut Assembler, tmp.gp(), ftmp2.fp());
        Assembler::vpinsrw(this as *mut Assembler, dst.fp(), dst.fp(), tmp.gp(), 1);
        // Set ftmp to 0.
        Assembler::pxor(this as *mut Assembler, ftmp.fp(), ftmp.fp());
        // Reset all unaffected lanes.
        SharedMacroAssemblerBase::f64x2_replace_lane(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            dst.fp(),
            ftmp.fp(),
            1,
        );
        Assembler::vinsertps(this as *mut Assembler, dst.fp(), dst.fp(), ftmp.fp(), (1 << 4) & 0x30);
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_promote_low_f16x8(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        Assembler::vcvtph2ps(this as *mut Assembler, dst.fp(), src.fp());
        true
    }
}

pub unsafe fn f16x8_fma_native_vfmadd213ph(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    src1: LiftoffRegister,
    src2: LiftoffRegister,
    src3: LiftoffRegister,
) {
    if dst.eq(src1) {
        Assembler::vfmadd213ph(assm as *mut Assembler, dst.fp(), src2.fp(), src3.fp());
    } else if dst.eq(src2) {
        Assembler::vfmadd213ph(assm as *mut Assembler, dst.fp(), src1.fp(), src3.fp());
    } else {
        let result: XMMRegister = if dst.eq(src3) { SCRATCH_DOUBLE_REG } else { dst.fp() };
        SharedMacroAssemblerBase::movdqa(assm as *mut SharedMacroAssemblerBase, result, src1.fp());
        Assembler::vfmadd213ph(assm as *mut Assembler, result, src2.fp(), src3.fp());
        if result.base.ne(dst.fp().base) {
            SharedMacroAssemblerBase::movdqa(assm as *mut SharedMacroAssemblerBase, dst.fp(), result);
        }
    }
}

pub unsafe fn f16x8_fma_native_vfnmadd213ph(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    src1: LiftoffRegister,
    src2: LiftoffRegister,
    src3: LiftoffRegister,
) {
    if dst.eq(src1) {
        Assembler::vfnmadd213ph(assm as *mut Assembler, dst.fp(), src2.fp(), src3.fp());
    } else if dst.eq(src2) {
        Assembler::vfnmadd213ph(assm as *mut Assembler, dst.fp(), src1.fp(), src3.fp());
    } else {
        let result: XMMRegister = if dst.eq(src3) { SCRATCH_DOUBLE_REG } else { dst.fp() };
        SharedMacroAssemblerBase::movdqa(assm as *mut SharedMacroAssemblerBase, result, src1.fp());
        Assembler::vfnmadd213ph(assm as *mut Assembler, result, src2.fp(), src3.fp());
        if result.base.ne(dst.fp().base) {
            SharedMacroAssemblerBase::movdqa(assm as *mut SharedMacroAssemblerBase, dst.fp(), result);
        }
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_qfma(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) -> bool {
        if use_avx10_1() {
            f16x8_fma_native_vfmadd213ph(this, dst, src1, src2, src3);
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        let tmp = YMMRegister::from_code(SCRATCH_DOUBLE_REG.base.code() as i32);
        let tmp2 = YMMRegister::from_code(SCRATCH_DOUBLE_REG2.base.code() as i32);
        MacroAssembler::f16x8_qfma(this as *mut MacroAssembler, ydst, src1.fp(), src2.fp(), src3.fp(), tmp, tmp2);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_qfms(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
        src3: LiftoffRegister,
    ) -> bool {
        if use_avx10_1() {
            f16x8_fma_native_vfnmadd213ph(this, dst, src1, src2, src3);
            return true;
        }
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        let tmp = YMMRegister::from_code(SCRATCH_DOUBLE_REG.base.code() as i32);
        let tmp2 = YMMRegister::from_code(SCRATCH_DOUBLE_REG2.base.code() as i32);
        MacroAssembler::f16x8_qfms(this as *mut MacroAssembler, ydst, src1.fp(), src2.fp(), src3.fp(), tmp, tmp2);
        true
    }

    #[inline]
    pub unsafe fn supports_f16_mem_access(this: *mut Self) -> bool { CpuFeatures::is_supported(CpuFeature::F16C) }

    #[inline]
    pub unsafe fn set_trap_on_oob_mem64(this: *mut Self, index: Register, max_index: usize, trap_label: *mut Label) {
        if is_uint31(max_index) {
            Assembler::cmpq::<Register, Immediate>(this as *mut Assembler, index, Immediate::new(max_index as i32));
        } else {
            Assembler::movq::<Register, Immediate64>(
                this as *mut Assembler,
                SCRATCH_REGISTER,
                Immediate64::new(max_index as isize),
            );
            Assembler::cmpq::<Register, Register>(this as *mut Assembler, index, SCRATCH_REGISTER);
        }
        Assembler::j(this as *mut Assembler, Condition::above_equal, trap_label, LabelDistance::Far);
    }

    /// Increment a code coverage counter. Counters are per-NativeModule, not
    /// per-Isolate, and this operation is not atomic, therefore it is possible to
    /// have races.
    #[inline]
    pub unsafe fn emit_inc_i32_at(this: *mut Self, address: usize) {
        let counter_addr = SCRATCH_REGISTER;
        Assembler::movq::<Register, Immediate64>(
            this as *mut Assembler,
            counter_addr,
            Immediate64::new(address as isize),
        );
        Assembler::incl::<Operand>(this as *mut Assembler, {
            rt::local!(v = Operand::construct(counter_addr, 0));
            *v
        });
    }

    #[inline]
    pub unsafe fn stack_check(this: *mut Self, ool_code: *mut Label) {
        Assembler::cmpq::<Register, Operand>(
            this as *mut Assembler,
            RSP,
            MacroAssembler::stack_limit_as_operand(this as *mut MacroAssembler, StackLimitKind::InterruptStackLimit),
        );
        Assembler::j(this as *mut Assembler, Condition::below_equal, ool_code, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn push_registers(this: *mut Self, regs: LiftoffRegList) {
        let mut gp_regs = regs.bitand(GP_CACHE_REG_LIST);
        while !gp_regs.is_empty() {
            let reg = gp_regs.get_first_reg_set();
            Assembler::pushq(this as *mut Assembler, reg.gp());
            LiftoffRegList::clear(&raw mut gp_regs, reg);
        }
        let mut fp_regs = regs.bitand(FP_CACHE_REG_LIST);
        let num_fp_regs = fp_regs.get_num_regs_set();
        if num_fp_regs != 0 {
            MacroAssembler::allocate_stack_space_i32(
                this as *mut MacroAssembler,
                (num_fp_regs as i32).wrapping_mul(SIMD128_SIZE),
            );
            let mut offset: u32 = 0;
            while !fp_regs.is_empty() {
                let reg = fp_regs.get_first_reg_set();
                SharedMacroAssemblerBase::movdqu::<Operand, XMMRegister>(
                    this as *mut SharedMacroAssemblerBase,
                    {
                        rt::local!(v = Operand::construct(RSP, offset as i32));
                        *v
                    },
                    reg.fp(),
                );
                LiftoffRegList::clear(&raw mut fp_regs, reg);
                offset = offset.wrapping_add(SIMD128_SIZE as u32);
            }
        }
    }

    #[inline]
    pub unsafe fn pop_registers(this: *mut Self, regs: LiftoffRegList) {
        let mut fp_regs = regs.bitand(FP_CACHE_REG_LIST);
        let mut fp_offset: u32 = 0;
        while !fp_regs.is_empty() {
            let reg = fp_regs.get_first_reg_set();
            SharedMacroAssemblerBase::movdqu::<XMMRegister, Operand>(
                this as *mut SharedMacroAssemblerBase,
                reg.fp(),
                {
                    rt::local!(v = Operand::construct(RSP, fp_offset as i32));
                    *v
                },
            );
            LiftoffRegList::clear(&raw mut fp_regs, reg);
            fp_offset = fp_offset.wrapping_add(SIMD128_SIZE as u32);
        }
        if fp_offset != 0 {
            Assembler::addq::<Register, Immediate>(this as *mut Assembler, RSP, Immediate::new(fp_offset as i32));
        }
        let mut gp_regs = regs.bitand(GP_CACHE_REG_LIST);
        let pad_gp = false;
        while !gp_regs.is_empty() {
            let reg = gp_regs.get_last_reg_set();
            Assembler::popq(this as *mut Assembler, reg.gp());
            LiftoffRegList::clear(&raw mut gp_regs, reg);
        }
        if pad_gp {
            Assembler::addq::<Register, Immediate>(this as *mut Assembler, RSP, Immediate::new(SYSTEM_POINTER_SIZE));
        }
    }

    #[inline]
    pub unsafe fn record_spills_in_safepoint(
        this: *mut Self,
        safepoint: *mut SafepointTableBuilderSafepoint,
        all_spills: LiftoffRegList,
        ref_spills: LiftoffRegList,
        mut spill_offset: i32,
    ) {
        let fp_spills = all_spills.bitand(FP_CACHE_REG_LIST);
        let mut spill_space_size = (fp_spills.get_num_regs_set() as i32).wrapping_mul(SIMD128_SIZE);
        let mut gp_spills = all_spills.bitand(GP_CACHE_REG_LIST);
        while !gp_spills.is_empty() {
            let reg = gp_spills.get_first_reg_set();
            if ref_spills.has(reg) {
                SafepointTableBuilderSafepoint::define_tagged_stack_slot(safepoint, spill_offset);
            }
            LiftoffRegList::clear(&raw mut gp_spills, reg);
            spill_offset = spill_offset.wrapping_add(1);
            spill_space_size = spill_space_size.wrapping_add(SYSTEM_POINTER_SIZE);
        }
        // Record the number of additional spill slots.
        Self::record_ool_spill_space_size(this, spill_space_size);
    }

    #[inline]
    pub unsafe fn drop_stack_slots_and_ret(this: *mut Self, mut num_stack_slots: u32) {
        // Like arm64's DropSlots, also drop the caller's padding slot (if any).
        num_stack_slots = add_argument_padding_slots(num_stack_slots as i32) as u32;
        Assembler::ret(this as *mut Assembler, (num_stack_slots as i32).wrapping_mul(SYSTEM_POINTER_SIZE));
    }

    /// Execute a C call. Arguments are pushed to the stack and a pointer to this
    /// region is passed to the C function. If {out_argument_kind != kVoid},
    /// this is the return value of the C function, stored in {rets[0]}. Further
    /// outputs (specified in {sig->returns()}) are read from the buffer and stored
    /// in the remaining {rets} registers.
    #[inline]
    pub unsafe fn call_c_with_stack_buffer(
        this: *mut Self,
        args: initializer_list<LiftoffVarState>,
        rets: *const LiftoffRegister,
        return_kind: ValueKind,
        out_argument_kind: ValueKind,
        stack_bytes: i32,
        ext_ref: ExternalReference,
    ) {
        MacroAssembler::allocate_stack_space_i32(this as *mut MacroAssembler, stack_bytes);
        let mut arg_offset: i32 = 0;
        for arg in rt::each(args.begin(), args.end()) {
            rt::local!(dst = Operand::construct(RSP, arg_offset));
            store_to_memory(this, *dst, *arg);
            arg_offset = arg_offset.wrapping_add(value_kind_size((*arg).kind()));
        }
        // Pass a pointer to the buffer with the arguments to the C function.
        Assembler::movq::<Register, Register>(this as *mut Assembler, (*C_ARG_REGS.p())[0], RSP);
        let num_c_call_args: i32 = 1;
        // Now call the C function.
        MacroAssembler::prepare_call_c_function(this as *mut MacroAssembler, num_c_call_args);
        MacroAssembler::call_c_function(
            this as *mut MacroAssembler,
            ext_ref,
            num_c_call_args,
            SetIsolateDataSlots::Yes,
            std::ptr::null_mut::<Label>(),
        );
        // Move return value to the right register.
        let mut next_result_reg = rets;
        if !matches!(return_kind, ValueKind::Void) {
            let return_reg = RAX;
            if return_reg.base.ne((*next_result_reg).gp().base) {
                Self::move_liftoff_register(this, *next_result_reg, LiftoffRegister::new(return_reg), return_kind);
            }
            next_result_reg = next_result_reg.add(1);
        }
        // Load potential output value from the buffer on the stack.
        if !matches!(out_argument_kind, ValueKind::Void) {
            load_from_stack(
                this,
                *next_result_reg,
                {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                },
                out_argument_kind,
            );
        }
        Assembler::addq::<Register, Immediate>(this as *mut Assembler, RSP, Immediate::new(stack_bytes));
    }

    /// Execute a C call with arguments passed according to the C calling
    /// conventions.
    #[inline]
    pub unsafe fn call_c(this: *mut Self, args: initializer_list<LiftoffVarState>, ext_ref: ExternalReference) {
        // First, prepare the stack for the C call.
        let num_args = args.size() as i32;
        MacroAssembler::prepare_call_c_function(this as *mut MacroAssembler, num_args);
        // Then execute the parallel register move and also move values to parameter
        // stack slots.
        let mut reg_args: i32 = 0;
        let mut stack_args: i32 = 0;
        rt::object!(parallel_move = ParallelMove::construct(this));
        for arg in rt::each(args.begin(), args.end()) {
            if reg_args < rt::len(C_ARG_REGS.p()) as i32 {
                ParallelMove::load_into_register(
                    parallel_move,
                    LiftoffRegister::new(*(C_ARG_REGS.p() as *const Register).offset(reg_args as isize)),
                    *arg,
                );
                reg_args += 1;
            } else {
                rt::local!(dst = Operand::construct(RSP, stack_args.wrapping_mul(SYSTEM_POINTER_SIZE)));
                store_to_memory(this, *dst, *arg);
                stack_args = stack_args.wrapping_add(1);
            }
        }
        ParallelMove::execute(parallel_move);
        // Now call the C function.
        MacroAssembler::call_c_function(
            this as *mut MacroAssembler,
            ext_ref,
            num_args,
            SetIsolateDataSlots::Yes,
            std::ptr::null_mut::<Label>(),
        );
    }

    #[inline]
    pub unsafe fn call_native_wasm_code(this: *mut Self, addr: usize) {
        Assembler::near_call(this as *mut Assembler, addr as isize, RelocInfoMode::WASM_CALL);
    }

    #[inline]
    pub unsafe fn tail_call_native_wasm_code(this: *mut Self, addr: usize) {
        Assembler::near_jmp(this as *mut Assembler, addr as isize, RelocInfoMode::WASM_CALL);
    }

    #[inline]
    pub unsafe fn call_indirect(this: *mut Self, call_descriptor: *mut CallDescriptor, target: Register) {
        MacroAssembler::call_wasm_code_pointer(
            this as *mut MacroAssembler,
            target,
            CallDescriptor::signature_hash(call_descriptor),
            CallJumpMode::Call,
        );
    }

    #[inline]
    pub unsafe fn tail_call_indirect(this: *mut Self, call_descriptor: *mut CallDescriptor, target: Register) {
        MacroAssembler::call_wasm_code_pointer(
            this as *mut MacroAssembler,
            target,
            CallDescriptor::signature_hash(call_descriptor),
            CallJumpMode::TailCall,
        );
    }

    #[inline]
    pub unsafe fn call_builtin(this: *mut Self, builtin: Builtin) {
        if builtin != builtin::WasmLiftoffFrameSetup {
            // {kWasmLiftoffFrameSetup} is called at function entry before {rbp} is
            // pushed, while {rsp} still points to the caller's return address
            // ({rsp % 16 == 8}).
        }
        // A direct call to a builtin. Just encode the builtin index. This will be
        // patched at relocation.
        Assembler::near_call(this as *mut Assembler, builtin as isize, RelocInfoMode::WASM_STUB_CALL);
    }

    /// Reserve space in the current frame, store address to space in {addr}.
    #[inline]
    pub unsafe fn allocate_stack_slot(this: *mut Self, addr: Register, size: u32) {
        MacroAssembler::allocate_stack_space_i32(this as *mut MacroAssembler, size as i32);
        Assembler::movq::<Register, Register>(this as *mut Assembler, addr, RSP);
    }

    #[inline]
    pub unsafe fn deallocate_stack_slot(this: *mut Self, size: u32) {
        Assembler::addq::<Register, Immediate>(this as *mut Assembler, RSP, Immediate::new(size as i32));
    }

    /// Instrumentation for shadow-stack-compatible OSR on x64.
    #[inline]
    pub unsafe fn maybe_osr(this: *mut Self) {
        Assembler::cmpq::<Operand, Immediate>(this as *mut Assembler, *OSR_TARGET_SLOT.p(), Immediate::new(0));
        Assembler::j_usize(
            this as *mut Assembler,
            Condition::not_equal,
            builtin::WasmOnStackReplace as usize,
            RelocInfoMode::WASM_STUB_CALL,
        );
    }

    #[inline]
    pub unsafe fn assert_osr_empty(this: *mut Self) {
        if FlagValues::DEBUG_CODE.to_bool() {
            Assembler::cmpq::<Operand, Immediate>(this as *mut Assembler, *OSR_TARGET_SLOT.p(), Immediate::new(0));
            MacroAssembler::check(this as *mut MacroAssembler, Condition::equal, AbortReason::OSREmptyCheckFailed);
        }
    }
}

impl LiftoffStackSlots {
    #[inline]
    pub unsafe fn construct_i32(this: *mut Self, param_slots: i32) {
        Self::sort_in_push_order(this);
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
        for slot in rt::each(
            <SmallVector<LiftoffStackSlotsSlot, 8>>::begin(&raw mut (*this).slots),
            <SmallVector<LiftoffStackSlotsSlot, 8>>::end(&raw mut (*this).slots),
        ) {
            let stack_slot = (*slot).dst_slot;
            let stack_decrement = last_stack_slot.wrapping_sub(stack_slot).wrapping_mul(SYSTEM_POINTER_SIZE);
            last_stack_slot = stack_slot;
            let src = &raw const (*slot).src;
            match (*src).loc() {
                LiftoffVarStateLocation::Stack => {
                    if matches!((*src).kind(), ValueKind::I32) {
                        MacroAssembler::allocate_stack_space_i32(
                            (*this).asm as *mut MacroAssembler,
                            stack_decrement.wrapping_sub(SYSTEM_POINTER_SIZE),
                        );
                        // Load i32 values to a register first to ensure they are zero
                        // extended.
                        Assembler::movl::<Register, Operand>(
                            (*this).asm as *mut Assembler,
                            SCRATCH_REGISTER,
                            get_stack_slot((*slot).src_offset as i32),
                        );
                        Assembler::pushq((*this).asm as *mut Assembler, SCRATCH_REGISTER);
                    } else if matches!((*src).kind(), ValueKind::S128) {
                        MacroAssembler::allocate_stack_space_i32(
                            (*this).asm as *mut MacroAssembler,
                            stack_decrement.wrapping_sub(SIMD128_SIZE),
                        );
                        // Since offsets are subtracted from sp, we need a smaller offset to
                        // push the top of a s128 value.
                        Assembler::pushq_operand(
                            (*this).asm as *mut Assembler,
                            get_stack_slot((*slot).src_offset.wrapping_sub(8) as i32),
                        );
                        Assembler::pushq_operand(
                            (*this).asm as *mut Assembler,
                            get_stack_slot((*slot).src_offset as i32),
                        );
                    } else {
                        MacroAssembler::allocate_stack_space_i32(
                            (*this).asm as *mut MacroAssembler,
                            stack_decrement.wrapping_sub(SYSTEM_POINTER_SIZE),
                        );
                        // For all other types, just push the whole (8-byte) stack slot.
                        // This is also ok for f32 values (even though we copy 4 uninitialized
                        // bytes), because f32 and f64 values are clearly distinguished in
                        // Turbofan, so the uninitialized bytes are never accessed.
                        Assembler::pushq_operand(
                            (*this).asm as *mut Assembler,
                            get_stack_slot((*slot).src_offset as i32),
                        );
                    }
                }
                LiftoffVarStateLocation::Register => {
                    let pushed: i32 =
                        if matches!((*src).kind(), ValueKind::S128) { SIMD128_SIZE } else { SYSTEM_POINTER_SIZE };
                    push((*this).asm, (*src).reg(), (*src).kind(), stack_decrement.wrapping_sub(pushed));
                }
                LiftoffVarStateLocation::IntConst => {
                    MacroAssembler::allocate_stack_space_i32(
                        (*this).asm as *mut MacroAssembler,
                        stack_decrement.wrapping_sub(SYSTEM_POINTER_SIZE),
                    );
                    Assembler::pushq_immediate((*this).asm as *mut Assembler, Immediate::new((*src).i32_const()));
                }
            }
        }
    }
}
