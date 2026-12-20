// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/x64/liftoff-assembler-x64-inl.h

use crate::builtin_definitions::builtin;
use crate::copies::src::base::overflowing_math::NegateWithWraparound_i32;
use crate::include::v8_internal::{KB, TagRange, kSmiTagMask};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_CpuFeatureScope_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::{__Cr_source_location___impl_value_21e07, source_location};
use crate::lib::string_view::basic_string_view;
use crate::lib::variant::{get_d1e7, get_if_i32_i32_pair_Register_ValueKind, variant_i32_pair_Register_ValueKind};
use crate::src::base::bits::IsPowerOfTwo_i32;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::macros::make_uint64;
use crate::src::base::small_vector::SmallVector_Slot_8;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::{
    AssemblerBase, AssemblerOptions, CpuFeatureScope, ExternalAssemblerBuffer, builtin_call_jump_mode,
};
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::cpu_features::{
    AVX, AVX2, AVX_VNNI, AVX_VNNI_INT8, CpuFeatures, F16C, POPCNT, SSE4_1, SSE4_2, SSSE3,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::WasmHandleStackOverflowDescriptor;
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::macro_assembler::set_isolate_data_slots;
use crate::src::codegen::register::AddArgumentPaddingSlots;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::codegen::safepoint_table::{SafepointTableBuilder, SafepointTableBuilder_Safepoint};
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    SharedMacroAssemblerBase, SharedMacroAssembler_MacroAssembler,
};
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, Immediate, Immediate64, Operand, Operand_MemoryOperand, ScaleFactor, UseApxCmovcc,
    UseApxSetzucc, UseAvx10_1, above, above_equal, below, below_equal, equal, kRoundDown, kRoundToNearest,
    kRoundToZero, kRoundUp, negative, not_equal, not_zero, parity_even, parity_odd, times_1, times_4, zero,
};
use crate::src::codegen::x64::macro_assembler_x64::{FieldMemOperand, MacroAssembler, stack_limit_kind};
use crate::src::codegen::x64::register_x64::{
    Register, XMMRegister, YMMRegister, kCArgRegs, kPtrComprCageBaseRegister, kScratchDoubleReg, kScratchRegister,
    kScratchSimd256Reg, no_reg, r11, rax, rbp, rcx, rdi, rdx, rsp, xmm14,
};
use crate::src::common::globals::{
    call_jump_mode, kInt32Size, kSimd128Size, kSystemPointerSize, save_fp_regs_mode, stub_call_mode,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::backend::simd_shuffle::SimdShuffle;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kFullWriteBarrier, kNoWriteBarrier};
use crate::src::copies::base::bits::WhichPowerOfTwo_i32;
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::smi::Smi;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::utils::{is_int32, is_uint31_usize, is_uint32_isize};
use crate::src::wasm::baseline::liftoff_assembler::{
    FreezeCacheState, LiftoffAssembler, LiftoffAssembler_CacheState, LiftoffAssembler_Endianness,
    LiftoffAssembler_SmiCheckMode, LiftoffStackSlots,
};
use crate::src::wasm::baseline::liftoff_assembler_defs::kLiftoffFrameSetupFunctionReg;
use crate::src::wasm::baseline::liftoff_bailout_reasons::kMissingCPUFeature;
use crate::src::wasm::baseline::liftoff_register::{
    LiftoffRegList, LiftoffRegister, RegClass, RegPairHalf, kFpCacheRegList, kFpReg, kGpCacheRegList, kGpReg,
};
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::baseline::parallel_move::ParallelMove;
use crate::src::wasm::function_body_decoder::{LoadTransformationKind, load_transformation_kind};
use crate::src::wasm::value_type::{
    LoadType, StoreType, ValueKind, is_reference, kF32, kF64, kI16, kI32, kI64, kRef, kRefNull, kS128, kVoid,
    value_kind_full_size, value_kind_size,
};
use crate::src::wasm::wasm_constants::kOSRTargetOffset;
use crate::src::wasm::wasm_linkage::{kFpParamRegisters, kGpParamRegisters};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, kExprF32ConvertF64, kExprF32ReinterpretI32, kExprF32SConvertI32, kExprF32SConvertI64,
    kExprF32UConvertI32, kExprF32UConvertI64, kExprF64ConvertF32, kExprF64ReinterpretI64, kExprF64SConvertI32,
    kExprF64SConvertI64, kExprF64UConvertI32, kExprF64UConvertI64, kExprI32ConvertI64, kExprI32ReinterpretF32,
    kExprI32SConvertF32, kExprI32SConvertF64, kExprI32SConvertSatF32, kExprI32SConvertSatF64, kExprI32UConvertF32,
    kExprI32UConvertF64, kExprI32UConvertSatF32, kExprI32UConvertSatF64, kExprI64ReinterpretF64, kExprI64SConvertF32,
    kExprI64SConvertF64, kExprI64SConvertI32, kExprI64SConvertSatF32, kExprI64SConvertSatF64, kExprI64UConvertF32,
    kExprI64UConvertF64, kExprI64UConvertI32, kExprI64UConvertSatF32, kExprI64UConvertSatF64,
};
use crate::src::wasm::wasm_value::WasmValue;

pub const kScratchRegister2: Register = r11;

pub const kScratchDoubleReg2: XMMRegister = xmm14;

#[inline]
pub unsafe fn GetStackSlot(offset: i32) -> Operand {
    rt::local!(v_1, Operand);
    Operand::ctor_Register_i32(v_1, rbp, offset.wrapping_neg());
    *v_1
}

pub static kInstanceDataOperand: rt::Const<Operand> = rt::Const::new(Operand {
    memory_: Operand_MemoryOperand { is_label_operand: false, rex: 0, buf: [69, 240, 0, 0, 0, 0], len: 2 },
});

pub static kOSRTargetSlot: rt::Const<Operand> = rt::Const::new(Operand {
    memory_: Operand_MemoryOperand { is_label_operand: false, rex: 0, buf: [69, 224, 0, 0, 0, 0], len: 2 },
});

/// Note: The returned Operand might contain {kScratchRegister2}; make sure not
/// to clobber that until after the last use of the Operand.
#[inline]
pub unsafe fn GetMemOp(
    assm: *mut LiftoffAssembler,
    addr: Register,
    offset_reg: Register,
    offset_imm: usize,
    scale_factor: ScaleFactor,
) -> Operand {
    if is_uint31_usize(offset_imm) {
        let offset_imm32 = offset_imm as i32;
        return if offset_reg.base.op_eq(no_reg.base) {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, addr, offset_imm32);
            *v_1
        } else {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_2, addr, offset_reg, scale_factor, offset_imm32);
            *v_2
        };
    }
    // Offset immediate does not fit in 31 bits.
    let scratch = kScratchRegister2;
    MacroAssembler::Move_Register_isize(assm as *mut MacroAssembler, scratch, offset_imm as isize);
    if offset_reg.base.op_ne(no_reg.base) {
        Assembler::addq_Register_Register(assm as *mut Assembler, scratch, offset_reg);
    }
    {
        rt::local!(v_3, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(v_3, addr, scratch, scale_factor, 0);
        *v_3
    }
}

#[inline]
pub unsafe fn LoadFromStack(assm: *mut LiftoffAssembler, dst: LiftoffRegister, src: Operand, kind: ValueKind) {
    match kind {
        kI16 => {
            Assembler::movw_Register(assm as *mut Assembler, dst.gp(), src);
        }
        kI32 => {
            Assembler::movl_Register_Operand(assm as *mut Assembler, dst.gp(), src);
        }
        kI64 | kRefNull | kRef => {
            // Stack slots are uncompressed even when heap pointers are compressed.
            Assembler::movq_Register_Operand(assm as *mut Assembler, dst.gp(), src);
        }
        kF32 => {
            SharedMacroAssemblerBase::Movss_XMMRegister_Operand(assm as *mut SharedMacroAssemblerBase, dst.fp(), src);
        }
        kF64 => {
            SharedMacroAssemblerBase::Movsd_XMMRegister_Operand(assm as *mut SharedMacroAssemblerBase, dst.fp(), src);
        }
        kS128 => {
            SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(assm as *mut SharedMacroAssemblerBase, dst.fp(), src);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

#[inline]
pub unsafe fn StoreToMemory_LiftoffRegister(
    assm: *mut LiftoffAssembler,
    dst: Operand,
    src: LiftoffRegister,
    kind: ValueKind,
) {
    match kind {
        kI16 => {
            Assembler::movw(assm as *mut Assembler, dst, src.gp());
        }
        kI32 => {
            Assembler::movl_Operand_Register(assm as *mut Assembler, dst, src.gp());
        }
        kI64 | kRefNull | kRef => {
            // Stack slots are uncompressed even when heap pointers are compressed.
            Assembler::movq_Operand_Register(assm as *mut Assembler, dst, src.gp());
        }
        kF32 => {
            SharedMacroAssemblerBase::Movss_Operand_XMMRegister(assm as *mut SharedMacroAssemblerBase, dst, src.fp());
        }
        kF64 => {
            SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(assm as *mut SharedMacroAssemblerBase, dst, src.fp());
        }
        kS128 => {
            SharedMacroAssemblerBase::Movdqu_Operand_XMMRegister(assm as *mut SharedMacroAssemblerBase, dst, src.fp());
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

#[inline]
pub unsafe fn StoreToMemory(assm: *mut LiftoffAssembler, dst: Operand, src: LiftoffVarState) {
    if src.is_reg() {
        StoreToMemory_LiftoffRegister(assm, dst, src.reg(), src.kind());
    } else if src.is_const() {
        if src.kind() == kI32 || src.kind() == kF32 {
            Assembler::movl_Operand_Immediate(assm as *mut Assembler, dst, Immediate::new(src.i32_const()));
        } else {
            MacroAssembler::Move(assm as *mut MacroAssembler, dst, src.i32_const() as isize);
        }
    } else if value_kind_size(src.kind()) == 4 {
        Assembler::movl_Register_Operand(assm as *mut Assembler, kScratchRegister, GetStackSlot(src.offset()));
        Assembler::movl_Operand_Register(assm as *mut Assembler, dst, kScratchRegister);
    } else {
        Assembler::movq_Register_Operand(assm as *mut Assembler, kScratchRegister, GetStackSlot(src.offset()));
        Assembler::movq_Operand_Register(assm as *mut Assembler, dst, kScratchRegister);
    }
}

#[inline]
pub unsafe fn push(assm: *mut LiftoffAssembler, reg: LiftoffRegister, kind: ValueKind, padding: i32) {
    match kind {
        kI32 | kI64 | kRef | kRefNull => {
            MacroAssembler::AllocateStackSpace(assm as *mut MacroAssembler, padding);
            Assembler::pushq_Register(assm as *mut Assembler, reg.gp());
        }
        kF32 => {
            MacroAssembler::AllocateStackSpace(assm as *mut MacroAssembler, kSystemPointerSize.wrapping_add(padding));
            SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
                assm as *mut SharedMacroAssemblerBase,
                {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, rsp, 0);
                    *v_1
                },
                reg.fp(),
            );
        }
        kF64 => {
            MacroAssembler::AllocateStackSpace(assm as *mut MacroAssembler, kSystemPointerSize.wrapping_add(padding));
            SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
                assm as *mut SharedMacroAssemblerBase,
                {
                    rt::local!(v_2, Operand);
                    Operand::ctor_Register_i32(v_2, rsp, 0);
                    *v_2
                },
                reg.fp(),
            );
        }
        kS128 => {
            MacroAssembler::AllocateStackSpace(
                assm as *mut MacroAssembler,
                (kSystemPointerSize * 2).wrapping_add(padding),
            );
            SharedMacroAssemblerBase::Movdqu_Operand_XMMRegister(
                assm as *mut SharedMacroAssemblerBase,
                {
                    rt::local!(v_3, Operand);
                    Operand::ctor_Register_i32(v_3, rsp, 0);
                    *v_3
                },
                reg.fp(),
            );
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

/// 7 bytes for "subq rsp, <imm32>"
pub const kSubSpSize: i32 = 7;

impl LiftoffAssembler {
    //
    // Platform-specific part.        //
    //

    /// This function emits machine code to prepare the stack frame, before the
    /// size of the stack frame is known. It returns an offset in the machine code
    /// which can later be patched (via {PatchPrepareStackFrame)} when the size of
    /// the frame is known.
    #[inline]
    pub unsafe fn PrepareStackFrame(this: *mut Self) -> i32 {
        let offset = AssemblerBase::pc_offset(this as *const AssemblerBase);
        // Next we reserve the memory for the whole stack frame. We do not know yet
        // how big the stack frame will be so we just emit a placeholder instruction.
        // PatchPrepareStackFrame will patch this in order to increase the stack
        // appropriately.
        Assembler::sub_sp_32(this as *mut Assembler, 0);
        offset
    }

    #[inline]
    pub unsafe fn CallFrameSetupStub(this: *mut Self, declared_function_index: i32) {
        // The standard library used by gcc tryjobs does not consider `std::find` to be
        // `constexpr`, so wrap it in a `#ifdef __clang__` block.

        Self::LoadConstant(this, LiftoffRegister::new_Register(kLiftoffFrameSetupFunctionReg), {
            rt::local!(v_1, WasmValue);
            WasmValue::ctor_i32(v_1, declared_function_index);
            *v_1
        });
        Self::CallBuiltin(this, builtin::WasmLiftoffFrameSetup);
    }

    #[inline]
    pub unsafe fn PrepareTailCall(this: *mut Self, num_callee_stack_params: i32, stack_param_delta: i32) {
        // Push the return address and frame pointer to complete the stack frame.
        Assembler::pushq(this as *mut Assembler, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, 8);
            *v_1
        });
        Assembler::pushq(this as *mut Assembler, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, 0);
            *v_2
        });
        // Shift the whole frame upwards.
        let slot_count = num_callee_stack_params.wrapping_add(2);
        let mut i = slot_count.wrapping_sub(1);
        while i >= 0 {
            Assembler::movq_Register_Operand(this as *mut Assembler, kScratchRegister, {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, rsp, i.wrapping_mul(8));
                *v_3
            });
            Assembler::movq_Operand_Register(
                this as *mut Assembler,
                {
                    rt::local!(v_4, Operand);
                    Operand::ctor_Register_i32(v_4, rbp, i.wrapping_sub(stack_param_delta).wrapping_mul(8));
                    *v_4
                },
                kScratchRegister,
            );
            i = i.wrapping_sub(1);
        }
        // Set the new stack and frame pointer.
        Assembler::leaq_Register_Operand(this as *mut Assembler, rsp, {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_i32(v_5, rbp, stack_param_delta.wrapping_neg().wrapping_mul(8));
            *v_5
        });
        Assembler::popq_Register(this as *mut Assembler, rbp);
    }

    #[inline]
    pub unsafe fn AlignFrameSize(this: *mut Self) {
        let alignment = kSystemPointerSize;
        (*this).max_used_spill_offset_ = RoundUp_i32((*this).max_used_spill_offset_, alignment as isize);
    }

    #[inline]
    pub unsafe fn PatchPrepareStackFrame(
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
        let mut frame_size = Self::GetTotalFrameSize(this).wrapping_sub(2 * kSystemPointerSize);
        if feedback_vector_slot {
            // WasmLiftoffFrameSetup also pushes the feedback vector, and (with 16-byte
            // alignment) a zero into the OSR target slot so that sp stays aligned.
            const { assert!(kOSRTargetOffset == 4 * kSystemPointerSize) };
            frame_size = frame_size.wrapping_sub(kSystemPointerSize);
        }
        // We can't run out of space when patching, just pass anything big enough to
        // not cause the assembler to try to grow the buffer.
        let kAvailableSpace: i32 = 64;
        rt::local!(patching_assembler, Assembler);
        Assembler::ctor(
            patching_assembler,
            &AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::code_comments.to_bool(),
                is_wasm: false,
            },
            ExternalAssemblerBuffer(
                (*this).base.base.buffer_start_.offset(offset as isize) as *mut rt::c_void,
                kAvailableSpace,
            ),
        );
        let _patching_assembler = rt::guard(patching_assembler);
        let max_stack_space =
            frame_size.wrapping_add((*this).max_pushed_argument_slots_.wrapping_mul(kSystemPointerSize));
        // The threshold here must match the DCHECK in {Isolate::StackOverflow}:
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
        // when {PatchPrepareStackFrame} is called. The function prologue then jumps
        // to the current {pc_offset()} to execute the OOL code for allocating the
        // large frame.

        // Emit the unconditional branch in the function prologue (from {offset} to
        // {pc_offset()}).
        Assembler::jmp_rel(
            patching_assembler,
            AssemblerBase::pc_offset(this as *const AssemblerBase).wrapping_sub(offset),
        );
        Assembler::Nop(
            patching_assembler,
            kSubSpSize.wrapping_sub(AssemblerBase::pc_offset(patching_assembler as *const AssemblerBase)),
        );
        // If the frame is bigger than the stack, we throw the stack overflow
        // exception unconditionally. Thereby we can avoid the integer overflow
        // check in the condition code.
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"OOL: stack check for large frame".as_ptr(),
                __size_: 32,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_21e07.p() }),
        );
        let mut continuation = Label::new();
        if max_stack_space < (*v8_flags.p()).stack_size.to_i32().wrapping_mul(1024) {
            Assembler::movq_Register_Operand(
                this as *mut Assembler,
                kScratchRegister,
                MacroAssembler::StackLimitAsOperand(this as *mut MacroAssembler, stack_limit_kind::kRealStackLimit),
            );
            Assembler::addq_Register_Immediate(
                this as *mut Assembler,
                kScratchRegister,
                Immediate::new(max_stack_space),
            );
            Assembler::cmpq_Register_Register(this as *mut Assembler, rsp, kScratchRegister);
            Assembler::j_Label_ptr(this as *mut Assembler, above_equal, &raw mut continuation, Label::kNear);
        }
        if (*v8_flags.p()).wasm_growable_stacks.to_bool() {
            let mut regs_to_save = LiftoffRegList::new();
            LiftoffRegList::set(&raw mut regs_to_save, WasmHandleStackOverflowDescriptor::GapRegister());
            LiftoffRegList::set(&raw mut regs_to_save, WasmHandleStackOverflowDescriptor::FrameBaseRegister());
            LiftoffRegList::set(&raw mut regs_to_save, WasmHandleStackOverflowDescriptor::ParameterSlotsSizeRegister());
            for reg in rt::values_in(kGpParamRegisters.p()) {
                LiftoffRegList::set(&raw mut regs_to_save, reg);
            }
            for reg in rt::values_in(kFpParamRegisters.p()) {
                LiftoffRegList::set_XMMRegister(&raw mut regs_to_save, reg);
            }
            Self::PushRegisters(this, regs_to_save);
            Assembler::movq_Register_Immediate(
                this as *mut Assembler,
                WasmHandleStackOverflowDescriptor::GapRegister(),
                Immediate::new(max_stack_space),
            );
            Assembler::movq_Register_Register(
                this as *mut Assembler,
                WasmHandleStackOverflowDescriptor::FrameBaseRegister(),
                rbp,
            );
            Assembler::addq_Register_Immediate(
                this as *mut Assembler,
                WasmHandleStackOverflowDescriptor::FrameBaseRegister(),
                Immediate::new(
                    (stack_param_slots as i32)
                        .wrapping_add(stack_return_slots as i32)
                        .wrapping_mul(kSystemPointerSize)
                        .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp),
                ),
            );
            Assembler::movq_Register_Immediate(
                this as *mut Assembler,
                WasmHandleStackOverflowDescriptor::ParameterSlotsSizeRegister(),
                Immediate::new((stack_param_slots as i32).wrapping_mul(kSystemPointerSize)),
            );
            Self::CallBuiltin(this, builtin::WasmHandleStackOverflow);
            {
                rt::temp!(t_1, SafepointTableBuilder_Safepoint);
                SafepointTableBuilder::DefineSafepoint(t_1.p(), safepoint_table_builder, this as *mut Assembler, 0);
                t_1.live();
            }
            Self::PopRegisters(this, regs_to_save);
        } else {
            Assembler::near_call(
                this as *mut Assembler,
                builtin::WasmStackOverflow as isize,
                RelocInfo::WASM_STUB_CALL,
            );
            // The call will not return; just define an empty safepoint.
            {
                rt::temp!(t_2, SafepointTableBuilder_Safepoint);
                SafepointTableBuilder::DefineSafepoint(t_2.p(), safepoint_table_builder, this as *mut Assembler, 0);
                t_2.live();
            }
        }
        Assembler::bind(this as *mut Assembler, &raw mut continuation);
        // Now allocate the stack space. Note that this might do more than just
        // decrementing the SP; consult {MacroAssembler::AllocateStackSpace}.
        MacroAssembler::AllocateStackSpace(this as *mut MacroAssembler, frame_size);
        // Jump back to the start of the function, from {pc_offset()} to
        // right after the reserved space for the {__ sub(sp, sp, framesize)} (which
        // is a branch now).
        let func_start_offset = offset.wrapping_add(kSubSpSize);
        Assembler::jmp_rel(
            this as *mut Assembler,
            func_start_offset.wrapping_sub(AssemblerBase::pc_offset(this as *const AssemblerBase)),
        );
    }

    #[inline]
    pub unsafe fn StaticStackFrameSize() -> i32 { kOSRTargetOffset }

    #[inline]
    pub unsafe fn SlotSizeForType(kind: ValueKind) -> i32 { value_kind_full_size(kind) }

    #[inline]
    pub unsafe fn NeedsAlignment(kind: ValueKind) -> bool { is_reference(kind) }

    #[inline]
    pub unsafe fn CheckTierUp(
        this: *mut Self,
        declared_func_index: i32,
        budget_used: i32,
        ool_label: *mut Label,
        frozen: FreezeCacheState,
    ) {
        let mut instance_data = (*this).cache_state_.cached_instance_data;
        if instance_data.base.op_eq(no_reg.base) {
            instance_data = kScratchRegister;
            Self::LoadInstanceDataFromFrame(this, instance_data);
        }
        let budget_array = kScratchRegister; // Overwriting {instance_data}.
        Assembler::movq_Register_Operand(
            this as *mut Assembler,
            budget_array,
            FieldMemOperand(instance_data, WasmTrustedInstanceData::kTieringBudgetArrayOffset as i32),
        );
        let offset = kInt32Size.wrapping_mul(declared_func_index);
        Assembler::subl_Operand_Immediate(
            this as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, budget_array, offset);
                *v_1
            },
            Immediate::new(budget_used),
        );
        Assembler::j_Label_ptr(this as *mut Assembler, negative, ool_label, Label::kFar);
    }

    #[inline]
    pub unsafe fn LoadConstant(this: *mut Self, reg: LiftoffRegister, value: WasmValue) {
        match WasmValue::type_(&raw const value).base.kind() {
            kI32 => {
                if WasmValue::to_i32(&raw const value) == 0 {
                    Assembler::xorl_Register_Register(this as *mut Assembler, reg.gp(), reg.gp());
                } else {
                    Assembler::movl_Register_Immediate(
                        this as *mut Assembler,
                        reg.gp(),
                        Immediate::new(WasmValue::to_i32(&raw const value)),
                    );
                }
            }
            kI64 => {
                MacroAssembler::Move_Register_isize(
                    this as *mut MacroAssembler,
                    reg.gp(),
                    WasmValue::to_i64(&raw const value),
                );
            }
            kF32 => {
                MacroAssembler::Move_XMMRegister_u32(
                    this as *mut MacroAssembler,
                    reg.fp(),
                    WasmValue::to_f32_boxed(&raw const value).get_bits(),
                );
            }
            kF64 => {
                MacroAssembler::Move_XMMRegister_usize(
                    this as *mut MacroAssembler,
                    reg.fp(),
                    WasmValue::to_f64_boxed(&raw const value).get_bits(),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn PrepareDebugTrap(this: *mut Self, message: MessageTemplate) {
        MacroAssembler::Push_Tagged_Smi(this as *mut MacroAssembler, Smi::FromInt(message));
    }

    #[inline]
    pub unsafe fn LoadInstanceDataFromFrame(this: *mut Self, dst: Register) {
        Assembler::movq_Register_Operand(this as *mut Assembler, dst, *kInstanceDataOperand.p());
    }

    #[inline]
    pub unsafe fn LoadTrustedPointer(
        this: *mut Self,
        dst: Register,
        src_addr: Register,
        offset: i32,
        tag: TrustedPointerTag,
    ) {
        MacroAssembler::LoadTrustedPointerField(
            this as *mut MacroAssembler,
            dst,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, src_addr, offset);
                *v_1
            },
            TagRange::new(tag),
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn LoadFromInstance(this: *mut Self, dst: Register, instance: Register, offset: i32, size: i32) {
        let src = FieldMemOperand(instance, offset);
        match size {
            1 => {
                Assembler::movzxbl_Register_Operand(this as *mut Assembler, dst, src);
            }
            4 => {
                Assembler::movl_Register_Operand(this as *mut Assembler, dst, src);
            }
            8 => {
                Assembler::movq_Register_Operand(this as *mut Assembler, dst, src);
            }
            _ => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
        }
    }

    #[inline]
    pub unsafe fn LoadTaggedPointerFromInstance(this: *mut Self, dst: Register, instance: Register, offset: i32) {
        MacroAssembler::LoadTaggedField(this as *mut MacroAssembler, dst, FieldMemOperand(instance, offset));
    }

    #[inline]
    pub unsafe fn ResetOSRTarget(this: *mut Self) {
        Assembler::movq_Operand_Immediate(this as *mut Assembler, *kOSRTargetSlot.p(), Immediate::new(0));
    }

    #[inline]
    pub unsafe fn LoadTaggedPointer(
        this: *mut Self,
        dst: Register,
        src_addr: Register,
        offset_reg: Register,
        offset_imm: i32,
        trapping_load_pc: *mut u32,
        needs_shift: bool,
    ) {
        offset_reg.base.op_ne(no_reg.base);
        let scale_factor: ScaleFactor = if !needs_shift { times_1 } else { times_4 };
        let src_op = GetMemOp(this, src_addr, offset_reg, offset_imm as u32 as usize, scale_factor);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        MacroAssembler::LoadTaggedField(this as *mut MacroAssembler, dst, src_op);
    }

    #[inline]
    pub unsafe fn AtomicLoadTaggedPointer(
        this: *mut Self,
        dst: Register,
        src_addr: Register,
        offset_reg: Register,
        offset_imm: i32,
        memory_order: AtomicMemoryOrder,
        trapping_load_pc: *mut u32,
        needs_shift: bool,
    ) {
        Self::LoadTaggedPointer(this, dst, src_addr, offset_reg, offset_imm, trapping_load_pc, needs_shift);
    }

    #[inline]
    pub unsafe fn LoadProtectedPointer(this: *mut Self, dst: Register, src_addr: Register, field_offset: i32) {
        MacroAssembler::LoadProtectedPointerField(
            this as *mut MacroAssembler,
            dst,
            FieldMemOperand(src_addr, field_offset),
        );
    }

    #[inline]
    pub unsafe fn LoadFullPointer(this: *mut Self, dst: Register, src_addr: Register, offset_imm: i32) {
        let src_op = GetMemOp(this, src_addr, no_reg, offset_imm as u32 as usize, times_1);
        Assembler::movq_Register_Operand(this as *mut Assembler, dst, src_op);
    }

    #[inline]
    pub unsafe fn EmitWriteBarrier(
        this: *mut Self,
        target_object: Register,
        store_location: Operand,
        stored_value: Register,
        pinned: LiftoffRegList,
    ) {
        // None of the code below uses the {kScratchRegister} (in particular the
        // {CallRecordWriteStubSaveRegisters} just emits a near call). Hence we can
        // use it as scratch register here.
        let mut exit = Label::new();
        let distance = Label::kNear;
        MacroAssembler::CheckPageFlag(
            this as *mut MacroAssembler,
            target_object,
            kScratchRegister,
            MemoryChunk::kPointersFromHereAreInterestingMask.to_usize() as i32,
            zero,
            &raw mut exit,
            distance,
        );
        MacroAssembler::JumpIfSmi(this as *mut MacroAssembler, stored_value, &raw mut exit, distance);
        MacroAssembler::CheckPageFlag(
            this as *mut MacroAssembler,
            stored_value,
            kScratchRegister,
            MemoryChunk::kPointersToHereAreInterestingMask.to_usize() as i32,
            zero,
            &raw mut exit,
            distance,
        );
        Assembler::leaq_Register_Operand(this as *mut Assembler, kScratchRegister, store_location);
        MacroAssembler::CallRecordWriteStubSaveRegisters(
            this as *mut MacroAssembler,
            target_object,
            kScratchRegister,
            save_fp_regs_mode::kSave,
            stub_call_mode::kCallWasmRuntimeStub,
        );
        Assembler::bind(this as *mut Assembler, &raw mut exit);
    }

    #[inline]
    pub unsafe fn StoreTaggedPointer(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: i32,
        src: Register,
        pinned: LiftoffRegList,
        trapping_store_pc: *mut u32,
        write_barrier: WriteBarrierKind,
    ) {
        let dst_op = GetMemOp(this, dst_addr, offset_reg, offset_imm as u32 as usize, times_1);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        MacroAssembler::StoreTaggedField(this as *mut MacroAssembler, dst_op, src);
        if FlagValues::disable_write_barriers.to_bool() {
            return;
        }
        if write_barrier == kNoWriteBarrier {
            if FlagValues::verify_write_barriers.to_bool() {
                MacroAssembler::CallVerifySkippedWriteBarrierStubSaveRegisters(
                    this as *mut MacroAssembler,
                    dst_addr,
                    src,
                    save_fp_regs_mode::kSave,
                );
            }
            return;
        }
        Self::EmitWriteBarrier(this, dst_addr, dst_op, src, pinned);
    }

    #[inline]
    pub unsafe fn AtomicStoreTaggedPointer(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: i32,
        src: Register,
        pinned: LiftoffRegList,
        memory_order: AtomicMemoryOrder,
        trapping_store_pc: *mut u32,
    ) {
        if memory_order != atomic_memory_order::kSeqCst {
            Self::StoreTaggedPointer(
                this,
                dst_addr,
                offset_reg,
                offset_imm,
                src,
                pinned,
                trapping_store_pc,
                kFullWriteBarrier,
            );
            return;
        }
        let dst_op = GetMemOp(this, dst_addr, offset_reg, offset_imm as u32 as usize, times_1);
        Assembler::movq_Register_Register(this as *mut Assembler, kScratchRegister, src);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        Assembler::xchgl_Register_Operand(this as *mut Assembler, kScratchRegister, dst_op);
        if FlagValues::disable_write_barriers.to_bool() {
            return;
        }
        Self::EmitWriteBarrier(this, dst_addr, dst_op, src, pinned);
    }

    #[inline]
    pub unsafe fn AtomicLoad(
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
        p10: LiftoffAssembler_Endianness,
    ) {
        // x64 loads are suitable for both acquire and seqcst loads.
        Self::Load(this, dst, src_addr, offset_reg, offset_imm, type_, trapping_load_pc, true, i64_offset, false);
    }

    #[inline]
    pub unsafe fn Load(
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
        if offset_reg.base.op_ne(no_reg.base) && !i64_offset {}
        const { assert!(times_4 as i32 == 2) };
        let scale_factor: ScaleFactor = if needs_shift { type_.size_log_2() as ScaleFactor } else { times_1 };
        let src_op = GetMemOp(this, src_addr, offset_reg, offset_imm, scale_factor);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        match type_.value() {
            LoadType::kI32Load8U | LoadType::kI64Load8U => {
                Assembler::movzxbl_Register_Operand(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadType::kI32Load8S => {
                Assembler::movsxbl(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadType::kI64Load8S => {
                Assembler::movsxbq(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadType::kI32Load16U | LoadType::kI64Load16U => {
                Assembler::movzxwl_Register_Operand(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadType::kI32Load16S => {
                Assembler::movsxwl(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadType::kI64Load16S => {
                Assembler::movsxwq(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadType::kI32Load | LoadType::kI64Load32U => {
                Assembler::movl_Register_Operand(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadType::kI64Load32S => {
                Assembler::movsxlq(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadType::kI64Load => {
                Assembler::movq_Register_Operand(this as *mut Assembler, dst.gp(), src_op);
            }
            LoadType::kF32Load => {
                SharedMacroAssemblerBase::Movss_XMMRegister_Operand(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            }
            LoadType::kF32LoadF16 => {
                if CpuFeatures::IsSupported(AVX2) {
                    Assembler::vpbroadcastw_XMMRegister_Operand(this as *mut Assembler, dst.fp(), src_op);
                } else {
                    Assembler::vxorps_XMMRegister(this as *mut Assembler, dst.fp(), dst.fp(), dst.fp());
                    if !trapping_load_pc.is_null() {
                        *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
                    }
                    Assembler::vpinsrw(this as *mut Assembler, dst.fp(), dst.fp(), src_op, 0);
                }
                Assembler::vcvtph2ps(this as *mut Assembler, dst.fp(), dst.fp());
            }
            LoadType::kF64Load => {
                SharedMacroAssemblerBase::Movsd_XMMRegister_Operand(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            }
            LoadType::kS128Load => {
                SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn Store(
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
        if offset_reg.base.op_ne(no_reg.base) && !i64_offset {}
        let dst_op = GetMemOp(this, dst_addr, offset_reg, offset_imm, times_1);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        match type_.value() {
            StoreType::kI32Store8 | StoreType::kI64Store8 => {
                Assembler::movb(this as *mut Assembler, dst_op, src.gp());
            }
            StoreType::kI32Store16 | StoreType::kI64Store16 => {
                Assembler::movw(this as *mut Assembler, dst_op, src.gp());
            }
            StoreType::kI32Store | StoreType::kI64Store32 => {
                Assembler::movl_Operand_Register(this as *mut Assembler, dst_op, src.gp());
            }
            StoreType::kI64Store => {
                Assembler::movq_Operand_Register(this as *mut Assembler, dst_op, src.gp());
            }
            StoreType::kF32Store => {
                SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    dst_op,
                    src.fp(),
                );
            }
            StoreType::kF32StoreF16 => {
                Assembler::vcvtps2ph(this as *mut Assembler, kScratchDoubleReg, src.fp(), 0);
                if !trapping_store_pc.is_null() {
                    *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
                }
                SharedMacroAssemblerBase::Pextrw_Operand_XMMRegister_u8(
                    this as *mut SharedMacroAssemblerBase,
                    dst_op,
                    kScratchDoubleReg,
                    0,
                );
            }
            StoreType::kF64Store => {
                SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    dst_op,
                    src.fp(),
                );
            }
            StoreType::kS128Store => {
                SharedMacroAssemblerBase::Movdqu_Operand_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    dst_op,
                    src.fp(),
                );
            }
            _ => {}
        }
    }

    // Store the integer or float constant {value} (sign-extended for 64-bit
    // stores) as an immediate. Only implemented on architectures where
    // {CanStoreConst} can return true.

    #[inline]
    pub unsafe fn StoreConst(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: i32,
        type_: StoreType,
        trapping_store_pc: *mut u32,
        i64_offset: bool,
    ) {
        if offset_reg.base.op_ne(no_reg.base) && !i64_offset {}
        let dst_op = GetMemOp(this, dst_addr, offset_reg, offset_imm, times_1);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        match type_.value() {
            StoreType::kI32Store8 | StoreType::kI64Store8 => {
                Assembler::movb_Immediate(this as *mut Assembler, dst_op, Immediate::new(value));
            }
            StoreType::kI32Store16 | StoreType::kI64Store16 => {
                Assembler::movw_Immediate(this as *mut Assembler, dst_op, Immediate::new(value));
            }
            StoreType::kI32Store | StoreType::kI64Store32 | StoreType::kF32Store => {
                Assembler::movl_Operand_Immediate(this as *mut Assembler, dst_op, Immediate::new(value));
            }
            StoreType::kI64Store | StoreType::kF64Store => {
                // The 32-bit immediate is sign-extended, matching how Liftoff keeps
                // 64-bit constants.
                Assembler::movq_Operand_Immediate(this as *mut Assembler, dst_op, Immediate::new(value));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn AtomicStore(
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
        p10: LiftoffAssembler_Endianness,
    ) {
        if memory_order == atomic_memory_order::kAcqRel {
            // x64 stores have release semantics.
            Self::Store(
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
        if offset_reg.base.op_ne(no_reg.base) && !i64_offset {}
        let dst_op = GetMemOp(this, dst_addr, offset_reg, offset_imm, times_1);
        let mut src_reg = src.gp();
        if LiftoffAssembler_CacheState::is_used(Self::cache_state(this), src) {
            Assembler::movq_Register_Register(this as *mut Assembler, kScratchRegister, src_reg);
            src_reg = kScratchRegister;
        }
        if !trapping_store_pc.is_null() {
            *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        match type_.value() {
            StoreType::kI32Store8 | StoreType::kI64Store8 => {
                Assembler::xchgb(this as *mut Assembler, src_reg, dst_op);
            }
            StoreType::kI32Store16 | StoreType::kI64Store16 => {
                Assembler::xchgw(this as *mut Assembler, src_reg, dst_op);
            }
            StoreType::kI32Store | StoreType::kI64Store32 => {
                Assembler::xchgl_Register_Operand(this as *mut Assembler, src_reg, dst_op);
            }
            StoreType::kI64Store => {
                Assembler::xchgq_Register_Operand(this as *mut Assembler, src_reg, dst_op);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn AtomicAdd(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        mut value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
        p9: LiftoffAssembler_Endianness,
    ) {
        if offset_reg.base.op_ne(no_reg.base) && !i64_offset {}
        if LiftoffAssembler_CacheState::is_used(Self::cache_state(this), value) {
            // We cannot overwrite {value}, but the {value} register is changed in the
            // code we generate. Therefore we copy {value} to {result} and use the
            // {result} register in the code below.
            Assembler::movq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
            value = result;
        }
        let dst_op = GetMemOp(this, dst_addr, offset_reg, offset_imm, times_1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        Assembler::lock(this as *mut Assembler);
        match type_.value() {
            StoreType::kI32Store8 | StoreType::kI64Store8 => {
                Assembler::xaddb(this as *mut Assembler, dst_op, value.gp());
                Assembler::movzxbq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
            }
            StoreType::kI32Store16 | StoreType::kI64Store16 => {
                Assembler::xaddw(this as *mut Assembler, dst_op, value.gp());
                Assembler::movzxwq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
            }
            StoreType::kI32Store | StoreType::kI64Store32 => {
                Assembler::xaddl(this as *mut Assembler, dst_op, value.gp());
                if !value.op_eq(result) {
                    Assembler::movq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
                }
            }
            StoreType::kI64Store => {
                Assembler::xaddq(this as *mut Assembler, dst_op, value.gp());
                if !value.op_eq(result) {
                    Assembler::movq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn AtomicSub(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        mut value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
        p9: LiftoffAssembler_Endianness,
    ) {
        if offset_reg.base.op_ne(no_reg.base) && !i64_offset {}
        let mut dont_overwrite =
            (*Self::cache_state(this)).used_registers.op_or(LiftoffRegList::new_Register(dst_addr));
        if offset_reg.base.op_ne(no_reg.base) {
            LiftoffRegList::set(&raw mut dont_overwrite, offset_reg);
        }
        if dont_overwrite.has_LiftoffRegister(value) {
            // We cannot overwrite {value}, but the {value} register is changed in the
            // code we generate. Therefore we copy {value} to {result} and use the
            // {result} register in the code below.
            Assembler::movq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
            value = result;
        }
        let dst_op = GetMemOp(this, dst_addr, offset_reg, offset_imm, times_1);
        match type_.value() {
            StoreType::kI32Store8 | StoreType::kI64Store8 => {
                Assembler::negb_Register(this as *mut Assembler, value.gp());
                Assembler::lock(this as *mut Assembler);
                Assembler::xaddb(this as *mut Assembler, dst_op, value.gp());
                Assembler::movzxbq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
            }
            StoreType::kI32Store16 | StoreType::kI64Store16 => {
                Assembler::negw_Register(this as *mut Assembler, value.gp());
                Assembler::lock(this as *mut Assembler);
                Assembler::xaddw(this as *mut Assembler, dst_op, value.gp());
                Assembler::movzxwq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
            }
            StoreType::kI32Store | StoreType::kI64Store32 => {
                Assembler::negl_Register(this as *mut Assembler, value.gp());
                if !trapping_load_pc.is_null() {
                    *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
                }
                Assembler::lock(this as *mut Assembler);
                Assembler::xaddl(this as *mut Assembler, dst_op, value.gp());
                if !value.op_eq(result) {
                    Assembler::movq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
                }
            }
            StoreType::kI64Store => {
                Assembler::negq_Register(this as *mut Assembler, value.gp());
                if !trapping_load_pc.is_null() {
                    *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
                }
                Assembler::lock(this as *mut Assembler);
                Assembler::xaddq(this as *mut Assembler, dst_op, value.gp());
                if !value.op_eq(result) {
                    Assembler::movq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

#[inline]
pub unsafe fn AtomicBinop(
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
    if offset_reg.base.op_ne(no_reg.base) && !i64_offset {}
    let mut value_reg = value.gp();
    // The cmpxchg instruction uses rax to store the old value of the
    // compare-exchange primitive. Therefore we have to spill the register and
    // move any use to another register.
    let mut pinned = LiftoffRegList::new_Register_Register(dst_addr, value_reg);
    if offset_reg.base.op_ne(no_reg.base) {
        LiftoffRegList::set(&raw mut pinned, offset_reg);
    }
    LiftoffAssembler::ClearRegister(
        lasm,
        rax,
        initializer_list::<*mut Register> {
            __begin_: &[&raw mut dst_addr, &raw mut offset_reg, &raw mut value_reg] as *const [*mut Register; 3]
                as *const *mut Register,
            __size_: 3,
        },
        &raw mut pinned,
    );
    let dst_op = GetMemOp(lasm, dst_addr, offset_reg, offset_imm, times_1);
    match type_.value() {
        StoreType::kI32Store8 | StoreType::kI64Store8 => {
            let mut binop = Label::new();
            Assembler::xorq_Register_Register(lasm as *mut Assembler, rax, rax);
            Assembler::movb_Register_Operand(lasm as *mut Assembler, rax, dst_op);
            Assembler::bind(lasm as *mut Assembler, &raw mut binop);
            Assembler::movl_Register_Register(lasm as *mut Assembler, kScratchRegister, rax);
            opl.get::<unsafe fn(*mut Assembler, u8, u8), _>(lasm as *mut Assembler)(
                opl.adjust(lasm as *mut Assembler),
                rt::same_bytes(kScratchRegister),
                rt::same_bytes(value_reg),
            );
            Assembler::lock(lasm as *mut Assembler);
            Assembler::cmpxchgb(lasm as *mut Assembler, dst_op, kScratchRegister);
            Assembler::j_Label_ptr(lasm as *mut Assembler, not_equal, &raw mut binop, Label::kFar);
        }
        StoreType::kI32Store16 | StoreType::kI64Store16 => {
            let mut binop = Label::new();
            Assembler::xorq_Register_Register(lasm as *mut Assembler, rax, rax);
            Assembler::movw_Register(lasm as *mut Assembler, rax, dst_op);
            Assembler::bind(lasm as *mut Assembler, &raw mut binop);
            Assembler::movl_Register_Register(lasm as *mut Assembler, kScratchRegister, rax);
            opl.get::<unsafe fn(*mut Assembler, u8, u8), _>(lasm as *mut Assembler)(
                opl.adjust(lasm as *mut Assembler),
                rt::same_bytes(kScratchRegister),
                rt::same_bytes(value_reg),
            );
            Assembler::lock(lasm as *mut Assembler);
            Assembler::cmpxchgw(lasm as *mut Assembler, dst_op, kScratchRegister);
            Assembler::j_Label_ptr(lasm as *mut Assembler, not_equal, &raw mut binop, Label::kFar);
        }
        StoreType::kI32Store | StoreType::kI64Store32 => {
            let mut binop = Label::new();
            if !trapping_load_pc.is_null() {
                *trapping_load_pc = AssemblerBase::pc_offset(lasm as *const AssemblerBase) as u32;
            }
            Assembler::movl_Register_Operand(lasm as *mut Assembler, rax, dst_op);
            Assembler::bind(lasm as *mut Assembler, &raw mut binop);
            Assembler::movl_Register_Register(lasm as *mut Assembler, kScratchRegister, rax);
            opl.get::<unsafe fn(*mut Assembler, u8, u8), _>(lasm as *mut Assembler)(
                opl.adjust(lasm as *mut Assembler),
                rt::same_bytes(kScratchRegister),
                rt::same_bytes(value_reg),
            );
            Assembler::lock(lasm as *mut Assembler);
            Assembler::cmpxchgl_Operand_Register(lasm as *mut Assembler, dst_op, kScratchRegister);
            Assembler::j_Label_ptr(lasm as *mut Assembler, not_equal, &raw mut binop, Label::kFar);
        }
        StoreType::kI64Store => {
            let mut binop = Label::new();
            if !trapping_load_pc.is_null() {
                *trapping_load_pc = AssemblerBase::pc_offset(lasm as *const AssemblerBase) as u32;
            }
            Assembler::movq_Register_Operand(lasm as *mut Assembler, rax, dst_op);
            Assembler::bind(lasm as *mut Assembler, &raw mut binop);
            Assembler::movq_Register_Register(lasm as *mut Assembler, kScratchRegister, rax);
            opq.get::<unsafe fn(*mut Assembler, u8, u8), _>(lasm as *mut Assembler)(
                opq.adjust(lasm as *mut Assembler),
                rt::same_bytes(kScratchRegister),
                rt::same_bytes(value_reg),
            );
            Assembler::lock(lasm as *mut Assembler);
            Assembler::cmpxchgq_Operand_Register(lasm as *mut Assembler, dst_op, kScratchRegister);
            Assembler::j_Label_ptr(lasm as *mut Assembler, not_equal, &raw mut binop, Label::kFar);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    if result.gp().base.op_ne(rax.base) {
        Assembler::movq_Register_Register(lasm as *mut Assembler, result.gp(), rax);
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn AtomicAnd(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
        p9: LiftoffAssembler_Endianness,
    ) {
        AtomicBinop(
            this,
            rt::MemberFn::new(Assembler::andl_Register_Register_plain as unsafe fn(*mut Assembler, u8, u8)),
            rt::MemberFn::new(Assembler::andq_Register_Register_plain as unsafe fn(*mut Assembler, u8, u8)),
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
    pub unsafe fn AtomicOr(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
        p9: LiftoffAssembler_Endianness,
    ) {
        AtomicBinop(
            this,
            rt::MemberFn::new(Assembler::orl_Register_Register_plain as unsafe fn(*mut Assembler, u8, u8)),
            rt::MemberFn::new(Assembler::orq_Register_Register_plain as unsafe fn(*mut Assembler, u8, u8)),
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
    pub unsafe fn AtomicXor(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
        p9: LiftoffAssembler_Endianness,
    ) {
        AtomicBinop(
            this,
            rt::MemberFn::new(Assembler::xorl_Register_Register_plain as unsafe fn(*mut Assembler, u8, u8)),
            rt::MemberFn::new(Assembler::xorq_Register_Register_plain as unsafe fn(*mut Assembler, u8, u8)),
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
    pub unsafe fn AtomicExchange(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        mut value: LiftoffRegister,
        result: LiftoffRegister,
        type_: StoreType,
        trapping_load_pc: *mut u32,
        i64_offset: bool,
        p9: LiftoffAssembler_Endianness,
    ) {
        if offset_reg.base.op_ne(no_reg.base) && !i64_offset {}
        if LiftoffAssembler_CacheState::is_used(Self::cache_state(this), value) {
            // We cannot overwrite {value}, but the {value} register is changed in the
            // code we generate. Therefore we copy {value} to {result} and use the
            // {result} register in the code below.
            Assembler::movq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
            value = result;
        }
        let dst_op = GetMemOp(this, dst_addr, offset_reg, offset_imm, times_1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        match type_.value() {
            StoreType::kI32Store8 | StoreType::kI64Store8 => {
                Assembler::xchgb(this as *mut Assembler, value.gp(), dst_op);
                Assembler::movzxbq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
            }
            StoreType::kI32Store16 | StoreType::kI64Store16 => {
                Assembler::xchgw(this as *mut Assembler, value.gp(), dst_op);
                Assembler::movzxwq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
            }
            StoreType::kI32Store | StoreType::kI64Store32 => {
                Assembler::xchgl_Register_Operand(this as *mut Assembler, value.gp(), dst_op);
                if !value.op_eq(result) {
                    Assembler::movq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
                }
            }
            StoreType::kI64Store => {
                Assembler::xchgq_Register_Operand(this as *mut Assembler, value.gp(), dst_op);
                if !value.op_eq(result) {
                    Assembler::movq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn AtomicExchangeTaggedPointer(
        this: *mut Self,
        dst_addr: Register,
        offset_reg: Register,
        offset_imm: usize,
        value: LiftoffRegister,
        result: LiftoffRegister,
        trapping_load_pc: *mut u32,
        pinned: LiftoffRegList,
    ) {
        offset_reg.base.op_ne(no_reg.base);
        Assembler::movq_Register_Register(this as *mut Assembler, result.gp(), value.gp());
        let dst_op = GetMemOp(this, dst_addr, offset_reg, offset_imm, times_1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        Assembler::xchgl_Register_Operand(this as *mut Assembler, result.gp(), dst_op);
        Assembler::orq_Register_Register(this as *mut Assembler, result.gp(), kPtrComprCageBaseRegister);
        if FlagValues::disable_write_barriers.to_bool() {
            return;
        }
        Self::EmitWriteBarrier(this, dst_addr, dst_op, value.gp(), pinned);
    }

    #[inline]
    pub unsafe fn AtomicCompareExchange(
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
        p10: LiftoffAssembler_Endianness,
    ) {
        if offset_reg.base.op_ne(no_reg.base) && !i64_offset {}
        let mut value_reg = new_value.gp();
        // The cmpxchg instruction uses rax to store the old value of the
        // compare-exchange primitive. Therefore we have to spill the register and
        // move any use to another register.
        let mut pinned = LiftoffRegList::new_Register_6dea(dst_addr, expected, value_reg);
        if offset_reg.base.op_ne(no_reg.base) {
            LiftoffRegList::set(&raw mut pinned, offset_reg);
        }
        Self::ClearRegister(
            this,
            rax,
            initializer_list::<*mut Register> {
                __begin_: &[&raw mut dst_addr, &raw mut offset_reg, &raw mut value_reg] as *const [*mut Register; 3]
                    as *const *mut Register,
                __size_: 3,
            },
            &raw mut pinned,
        );
        if expected.gp().base.op_ne(rax.base) {
            Assembler::movq_Register_Register(this as *mut Assembler, rax, expected.gp());
        }
        let dst_op = GetMemOp(this, dst_addr, offset_reg, offset_imm, times_1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        Assembler::lock(this as *mut Assembler);
        match type_.value() {
            StoreType::kI32Store8 | StoreType::kI64Store8 => {
                Assembler::cmpxchgb(this as *mut Assembler, dst_op, value_reg);
                Assembler::movzxbq_Register_Register(this as *mut Assembler, result.gp(), rax);
            }
            StoreType::kI32Store16 | StoreType::kI64Store16 => {
                Assembler::cmpxchgw(this as *mut Assembler, dst_op, value_reg);
                Assembler::movzxwq_Register_Register(this as *mut Assembler, result.gp(), rax);
            }
            StoreType::kI32Store => {
                Assembler::cmpxchgl_Operand_Register(this as *mut Assembler, dst_op, value_reg);
                if result.gp().base.op_ne(rax.base) {
                    Assembler::movl_Register_Register(this as *mut Assembler, result.gp(), rax);
                }
            }
            StoreType::kI64Store32 => {
                Assembler::cmpxchgl_Operand_Register(this as *mut Assembler, dst_op, value_reg);
                // Zero extension.
                Assembler::movl_Register_Register(this as *mut Assembler, result.gp(), rax);
            }
            StoreType::kI64Store => {
                Assembler::cmpxchgq_Operand_Register(this as *mut Assembler, dst_op, value_reg);
                if result.gp().base.op_ne(rax.base) {
                    Assembler::movq_Register_Register(this as *mut Assembler, result.gp(), rax);
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn AtomicCompareExchangeTaggedPointer(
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
        offset_reg.base.op_ne(no_reg.base);
        // "Save" the value to be stored as it is needed for the write barrier.
        let mut new_value_for_write_barrier = LiftoffRegList::set_LiftoffRegister(
            &raw mut pinned,
            Self::GetUnusedRegister_RegClass_LiftoffRegList(this, kGpReg, pinned),
        )
        .gp();
        Assembler::movq_Register_Register(this as *mut Assembler, new_value_for_write_barrier, new_value.gp());
        let mut value_reg = new_value.gp();
        // The cmpxchg instruction uses rax to store the old value of the
        // compare-exchange primitive. Therefore we have to spill the register and
        // move any use to another register.
        Self::ClearRegister(
            this,
            rax,
            initializer_list::<*mut Register> {
                __begin_: &[
                    &raw mut dst_addr,
                    &raw mut offset_reg,
                    &raw mut value_reg,
                    &raw mut new_value_for_write_barrier,
                ] as *const [*mut Register; 4] as *const *mut Register,
                __size_: 4,
            },
            &raw mut pinned,
        );
        if expected.gp().base.op_ne(rax.base) {
            Assembler::movq_Register_Register(this as *mut Assembler, rax, expected.gp());
        }
        let dst_op = GetMemOp(this, dst_addr, offset_reg, offset_imm, times_1);
        if !trapping_load_pc.is_null() {
            *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        Assembler::lock(this as *mut Assembler);
        Assembler::cmpxchgl_Operand_Register(this as *mut Assembler, dst_op, value_reg);
        if result.gp().base.op_ne(rax.base) {
            Assembler::movl_Register_Register(this as *mut Assembler, result.gp(), rax);
        }
        if !FlagValues::disable_write_barriers.to_bool() {
            let mut done = Label::new();
            let distance = Label::kNear;
            Assembler::j_Label_ptr(this as *mut Assembler, not_equal, &raw mut done, distance);
            Self::EmitWriteBarrier(this, dst_addr, dst_op, new_value_for_write_barrier, pinned);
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
        Assembler::orq_Register_Register(this as *mut Assembler, result.gp(), kPtrComprCageBaseRegister);
    }

    #[inline]
    pub unsafe fn AtomicFence(this: *mut Self, order: AtomicMemoryOrder) {
        if order == atomic_memory_order::kSeqCst {
            Assembler::mfence(this as *mut Assembler);
        }
    }

    #[inline]
    pub unsafe fn Pause(this: *mut Self) { Assembler::pause(this as *mut Assembler); }

    #[inline]
    pub unsafe fn LoadCallerFrameSlot(this: *mut Self, dst: LiftoffRegister, caller_slot_idx: u32, kind: ValueKind) {
        rt::local!(src, Operand);
        Operand::ctor_Register_i32(src, rbp, kSystemPointerSize.wrapping_mul((caller_slot_idx as i32).wrapping_add(1)));
        LoadFromStack(this, dst, *src, kind);
    }

    #[inline]
    pub unsafe fn StoreCallerFrameSlot(this: *mut Self, src: LiftoffRegister, caller_slot_idx: u32, kind: ValueKind) {
        rt::local!(dst, Operand);
        Operand::ctor_Register_i32(dst, rbp, kSystemPointerSize.wrapping_mul((caller_slot_idx as i32).wrapping_add(1)));
        StoreToMemory_LiftoffRegister(this, *dst, src, kind);
    }

    #[inline]
    pub unsafe fn LoadReturnStackSlot(this: *mut Self, reg: LiftoffRegister, offset: i32, kind: ValueKind) {
        rt::local!(src, Operand);
        Operand::ctor_Register_i32(src, rsp, offset);
        LoadFromStack(this, reg, *src, kind);
    }

    #[inline]
    pub unsafe fn MoveStackValue(this: *mut Self, dst_offset: u32, src_offset: u32, kind: ValueKind) {
        let dst = GetStackSlot(dst_offset as i32);
        let src = GetStackSlot(src_offset as i32);
        match Self::SlotSizeForType(kind) {
            4 => {
                Assembler::movl_Register_Operand(this as *mut Assembler, kScratchRegister, src);
                Assembler::movl_Operand_Register(this as *mut Assembler, dst, kScratchRegister);
            }
            8 => {
                Assembler::movq_Register_Operand(this as *mut Assembler, kScratchRegister, src);
                Assembler::movq_Operand_Register(this as *mut Assembler, dst, kScratchRegister);
            }
            16 => {
                SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(
                    this as *mut SharedMacroAssemblerBase,
                    kScratchDoubleReg,
                    src,
                );
                SharedMacroAssemblerBase::Movdqu_Operand_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    dst,
                    kScratchDoubleReg,
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn Move_Register(this: *mut Self, dst: Register, src: Register, kind: ValueKind) {
        if kind == kI32 {
            Assembler::movl_Register_Register(this as *mut Assembler, dst, src);
        } else {
            Assembler::movq_Register_Register(this as *mut Assembler, dst, src);
        }
    }

    #[inline]
    pub unsafe fn Move_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister, kind: ValueKind) {
        if kind == kF32 {
            SharedMacroAssemblerBase::Movss_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
        } else if kind == kF64 {
            SharedMacroAssemblerBase::Movsd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
        } else {
            SharedMacroAssemblerBase::Movapd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
        }
    }

    #[inline]
    pub unsafe fn Spill_i32_LiftoffRegister_ValueKind(
        this: *mut Self,
        offset: i32,
        reg: LiftoffRegister,
        kind: ValueKind,
    ) {
        Self::RecordUsedSpillOffset(this, offset);
        let dst = GetStackSlot(offset);
        match kind {
            kI32 => {
                Assembler::movl_Operand_Register(this as *mut Assembler, dst, reg.gp());
            }
            kI64 | kRefNull | kRef => {
                Assembler::movq_Operand_Register(this as *mut Assembler, dst, reg.gp());
            }
            kF32 => {
                SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    dst,
                    reg.fp(),
                );
            }
            kF64 => {
                SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    dst,
                    reg.fp(),
                );
            }
            kS128 => {
                SharedMacroAssemblerBase::Movdqu_Operand_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    dst,
                    reg.fp(),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn Spill_i32_WasmValue(this: *mut Self, offset: i32, value: WasmValue) {
        Self::RecordUsedSpillOffset(this, offset);
        let dst = GetStackSlot(offset);
        match WasmValue::type_(&raw const value).base.kind() {
            kI32 => {
                Assembler::movl_Operand_Immediate(
                    this as *mut Assembler,
                    dst,
                    Immediate::new(WasmValue::to_i32(&raw const value)),
                );
            }
            kF32 => {
                Assembler::movl_Operand_Immediate(
                    this as *mut Assembler,
                    dst,
                    Immediate::new(WasmValue::to_f32_boxed(&raw const value).get_bits() as i32),
                );
            }
            kI64 | kF64 => {
                let val64 = if WasmValue::type_(&raw const value).base.kind() == kI64 {
                    WasmValue::to_i64(&raw const value) as usize
                } else {
                    WasmValue::to_f64_boxed(&raw const value).get_bits()
                } as isize;
                if is_int32(val64) {
                    // Sign extend low word.
                    Assembler::movq_Operand_Immediate(this as *mut Assembler, dst, Immediate::new(val64 as i32));
                } else if is_uint32_isize(val64) {
                    // Zero extend low word.
                    Assembler::movl_Register_Immediate(
                        this as *mut Assembler,
                        kScratchRegister,
                        Immediate::new(val64 as i32),
                    );
                    Assembler::movq_Operand_Register(this as *mut Assembler, dst, kScratchRegister);
                } else {
                    Assembler::movq(this as *mut Assembler, kScratchRegister, val64);
                    Assembler::movq_Operand_Register(this as *mut Assembler, dst, kScratchRegister);
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn Fill(this: *mut Self, reg: LiftoffRegister, offset: i32, kind: ValueKind) {
        LoadFromStack(this, reg, GetStackSlot(offset), kind);
    }

    /// Only used on 32-bit systems: Fill a register from a "half stack slot", i.e.
    /// 4 bytes on the stack holding half of a 64-bit value.
    #[inline]
    pub unsafe fn FillI64Half(this: *mut Self, p1: Register, offset: i32, p3: RegPairHalf) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn FillStackSlotsWithZero(this: *mut Self, start: i32, size: i32) {
        Self::RecordUsedSpillOffset(this, start.wrapping_add(size));
        if size <= 3 * Self::kStackSlotSize {
            // Special straight-line code for up to three slots
            // (7-10 bytes per slot: REX C7 <1-4 bytes op> <4 bytes imm>),
            // And a movd (6-9 byte) when size % 8 != 0;
            let mut remainder = size as u32;
            while remainder >= Self::kStackSlotSize as u32 {
                Assembler::movq_Operand_Immediate(
                    this as *mut Assembler,
                    GetStackSlot(start.wrapping_add(remainder as i32)),
                    Immediate::new(0),
                );
                remainder = remainder.wrapping_sub(Self::kStackSlotSize as u32);
            }
            if remainder != 0 {
                Assembler::movl_Operand_Immediate(
                    this as *mut Assembler,
                    GetStackSlot(start.wrapping_add(remainder as i32)),
                    Immediate::new(0),
                );
            }
        } else {
            // General case for bigger counts.
            // This sequence takes 19-22 bytes (3 for pushes, 4-7 for lea, 2 for xor, 5
            // for mov, 2 for repstosl, 3 for pops).
            Assembler::pushq_Register(this as *mut Assembler, rax);
            Assembler::pushq_Register(this as *mut Assembler, rcx);
            Assembler::pushq_Register(this as *mut Assembler, rdi);
            Assembler::leaq_Register_Operand(this as *mut Assembler, rdi, GetStackSlot(start.wrapping_add(size)));
            Assembler::xorl_Register_Register(this as *mut Assembler, rax, rax);
            // Convert size (bytes) to doublewords (4-bytes).
            Assembler::movl_Register_Immediate(this as *mut Assembler, rcx, Immediate::new(size / 4));
            Assembler::repstosl(this as *mut Assembler);
            Assembler::popq_Register(this as *mut Assembler, rdi);
            Assembler::popq_Register(this as *mut Assembler, rcx);
            Assembler::popq_Register(this as *mut Assembler, rax);
        }
    }

    #[inline]
    pub unsafe fn LoadSpillAddress(this: *mut Self, dst: Register, offset: i32, p3: ValueKind) {
        Assembler::leaq_Register_Operand(this as *mut Assembler, dst, GetStackSlot(offset));
    }

    #[inline]
    pub unsafe fn emit_trace_instruction(this: *mut Self, markid: u32) {
        Assembler::emit_trace_instruction(this as *mut Assembler, Immediate::new(markid as i32));
    }

    /// i32 binops.
    #[inline]
    pub unsafe fn emit_i32_add(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        if lhs.base.op_ne(dst.base) {
            Assembler::leal_Register_Operand(this as *mut Assembler, dst, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_1, lhs, rhs, times_1, 0);
                *v_1
            });
        } else {
            Assembler::addl_Register_Register(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_i32_addi(this: *mut Self, dst: Register, lhs: Register, imm: i32) {
        if lhs.base.op_ne(dst.base) {
            Assembler::leal_Register_Operand(this as *mut Assembler, dst, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, lhs, imm);
                *v_1
            });
        } else {
            Assembler::addl_Register_Immediate(this as *mut Assembler, dst, Immediate::new(imm));
        }
    }

    #[inline]
    pub unsafe fn emit_i32_sub(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        if dst.base.op_ne(rhs.base) {
            // Default path.
            if dst.base.op_ne(lhs.base) {
                Assembler::movl_Register_Register(this as *mut Assembler, dst, lhs);
            }
            Assembler::subl_Register_Register(this as *mut Assembler, dst, rhs);
        } else if lhs.base.op_eq(rhs.base) {
            // Degenerate case.
            Assembler::xorl_Register_Register(this as *mut Assembler, dst, dst);
        } else {
            // Emit {dst = lhs + -rhs} if dst == rhs.
            Assembler::negl_Register(this as *mut Assembler, dst);
            Assembler::addl_Register_Register(this as *mut Assembler, dst, lhs);
        }
    }

    #[inline]
    pub unsafe fn emit_i32_subi(this: *mut Self, dst: Register, lhs: Register, imm: i32) {
        if dst.base.op_ne(lhs.base) {
            Assembler::leal_Register_Operand(this as *mut Assembler, dst, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, lhs, NegateWithWraparound_i32(imm));
                *v_1
            });
        } else {
            Assembler::subl_Register_Immediate(this as *mut Assembler, dst, Immediate::new(imm));
        }
    }
}

pub unsafe fn EmitCommutativeBinOp_666c(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.op_eq(rhs.base) {
        Assembler::andl_Register_Register(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.op_ne(lhs.base) {
            Assembler::movl_Register_Register(assm as *mut Assembler, dst, lhs);
        }
        Assembler::andl_Register_Register(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn EmitCommutativeBinOp_f5ea(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.op_eq(rhs.base) {
        Assembler::andq_Register_Register(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.op_ne(lhs.base) {
            Assembler::movq_Register_Register(assm as *mut Assembler, dst, lhs);
        }
        Assembler::andq_Register_Register(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn EmitCommutativeBinOp_fe3c(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.op_eq(rhs.base) {
        Assembler::imull_Register_Register(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.op_ne(lhs.base) {
            Assembler::movl_Register_Register(assm as *mut Assembler, dst, lhs);
        }
        Assembler::imull_Register_Register(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn EmitCommutativeBinOp_68d2(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.op_eq(rhs.base) {
        Assembler::imulq_Register_Register(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.op_ne(lhs.base) {
            Assembler::movq_Register_Register(assm as *mut Assembler, dst, lhs);
        }
        Assembler::imulq_Register_Register(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn EmitCommutativeBinOp_b599(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.op_eq(rhs.base) {
        Assembler::orl_Register_Register(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.op_ne(lhs.base) {
            Assembler::movl_Register_Register(assm as *mut Assembler, dst, lhs);
        }
        Assembler::orl_Register_Register(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn EmitCommutativeBinOp_ad66(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.op_eq(rhs.base) {
        Assembler::orq_Register_Register(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.op_ne(lhs.base) {
            Assembler::movq_Register_Register(assm as *mut Assembler, dst, lhs);
        }
        Assembler::orq_Register_Register(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn EmitCommutativeBinOp_0b17(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.op_eq(rhs.base) {
        Assembler::xorl_Register_Register(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.op_ne(lhs.base) {
            Assembler::movl_Register_Register(assm as *mut Assembler, dst, lhs);
        }
        Assembler::xorl_Register_Register(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn EmitCommutativeBinOp_9a4c(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, rhs: Register) {
    if dst.base.op_eq(rhs.base) {
        Assembler::xorq_Register_Register(assm as *mut Assembler, dst, lhs);
    } else {
        if dst.base.op_ne(lhs.base) {
            Assembler::movq_Register_Register(assm as *mut Assembler, dst, lhs);
        }
        Assembler::xorq_Register_Register(assm as *mut Assembler, dst, rhs);
    }
}

pub unsafe fn EmitCommutativeBinOpImm_7bf8(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, imm: i32) {
    if dst.base.op_ne(lhs.base) {
        Assembler::movl_Register_Register(assm as *mut Assembler, dst, lhs);
    }
    Assembler::andl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(imm));
}

pub unsafe fn EmitCommutativeBinOpImm_a889(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, imm: i32) {
    if dst.base.op_ne(lhs.base) {
        Assembler::movq_Register_Register(assm as *mut Assembler, dst, lhs);
    }
    Assembler::andq_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(imm));
}

pub unsafe fn EmitCommutativeBinOpImm_01fc(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, imm: i32) {
    if dst.base.op_ne(lhs.base) {
        Assembler::movl_Register_Register(assm as *mut Assembler, dst, lhs);
    }
    Assembler::orl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(imm));
}

pub unsafe fn EmitCommutativeBinOpImm_5ad2(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, imm: i32) {
    if dst.base.op_ne(lhs.base) {
        Assembler::movq_Register_Register(assm as *mut Assembler, dst, lhs);
    }
    Assembler::orq_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(imm));
}

pub unsafe fn EmitCommutativeBinOpImm_66e3(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, imm: i32) {
    if dst.base.op_ne(lhs.base) {
        Assembler::movl_Register_Register(assm as *mut Assembler, dst, lhs);
    }
    Assembler::xorl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(imm));
}

pub unsafe fn EmitCommutativeBinOpImm_996e(assm: *mut LiftoffAssembler, dst: Register, lhs: Register, imm: i32) {
    if dst.base.op_ne(lhs.base) {
        Assembler::movq_Register_Register(assm as *mut Assembler, dst, lhs);
    }
    Assembler::xorq_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(imm));
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i32_mul(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        EmitCommutativeBinOp_fe3c(this, dst, lhs, rhs);
    }

    // Some architectures need certain fixed registers to be available for
    // division instructions. We need the ability to spill them before freezing
    // the cache state.

    #[inline]
    pub unsafe fn SpillDivRegisters(this: *mut Self) { Self::SpillRegisters_Register_Register(this, rax, rdx); }
}

pub type DivOrRem = u8;
pub mod div_or_rem {
    pub const kDiv: u8 = 0;
    pub const kRem: u8 = 1;
}

pub unsafe fn liftoff_EmitIntDivOrRem_LiftoffAssembler_ptr_Register_Register_Register_dd9b7<
    const DIV_OR_REM: u8,
    const N: i8,
>(
    assm: *mut LiftoffAssembler,
    dst: Register,
    lhs: Register,
    mut rhs: Register,
    trap_div_by_zero: *mut Label,
    trap_div_unrepresentable: *mut Label,
) {
    let needs_unrepresentable_check = DIV_OR_REM == div_or_rem::kDiv;
    let special_case_minus_1 = DIV_OR_REM == div_or_rem::kRem;
    // For division, the lhs is always taken from {rdx:rax}. Callers need to
    // make sure these registers are unused. If {rhs} is stored in one of them,
    // move it to another temporary register.
    if rhs.base.op_eq(rax.base) || rhs.base.op_eq(rdx.base) {
        if size_of::<i32>() == 4 {
            Assembler::movl_Register_Register(assm as *mut Assembler, kScratchRegister, rhs);
        } else {
            Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, rhs);
        }
        rhs = kScratchRegister;
    }
    // Check for division by zero.
    if size_of::<i32>() == 4 {
        Assembler::testl_Register_Register(assm as *mut Assembler, rhs, rhs);
    } else {
        Assembler::testq_Register_Register(assm as *mut Assembler, rhs, rhs);
    }
    Assembler::j_Label_ptr(assm as *mut Assembler, zero, trap_div_by_zero, Label::kFar);
    let mut done = Label::new();
    if needs_unrepresentable_check {
        // Check for {kMinInt / -1}. This is unrepresentable.
        let mut do_div = Label::new();
        if size_of::<i32>() == 4 {
            Assembler::cmpl_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, &raw mut do_div, Label::kFar);
        // {lhs} is min int if {lhs - 1} overflows.
        if size_of::<i32>() == 4 {
            Assembler::cmpl_Register_Immediate(assm as *mut Assembler, lhs, Immediate::new(1));
        } else {
            Assembler::cmpq_Register_Immediate(assm as *mut Assembler, lhs, Immediate::new(1));
        }
        Assembler::j_Label_ptr(
            assm as *mut Assembler,
            crate::src::codegen::x64::assembler_x64::overflow,
            trap_div_unrepresentable,
            Label::kFar,
        );
        Assembler::bind(assm as *mut Assembler, &raw mut do_div);
    } else if special_case_minus_1 {
        // {lhs % -1} is always 0 (needs to be special cased because {kMinInt / -1}
        // cannot be computed).
        let mut do_rem = Label::new();
        if size_of::<i32>() == 4 {
            Assembler::cmpl_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, &raw mut do_rem, Label::kFar);
        // clang-format off
        // (conflicts with presubmit checks because it is confused about "xor")
        if size_of::<i32>() == 4 {
            Assembler::xorl_Register_Register(assm as *mut Assembler, dst, dst);
        } else {
            Assembler::xorq_Register_Register(assm as *mut Assembler, dst, dst);
        }
        // clang-format on
        Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
        Assembler::bind(assm as *mut Assembler, &raw mut do_rem);
    }
    // Now move {lhs} into {eax}, then zero-extend or sign-extend into {edx}, then
    // do the division.
    if lhs.base.op_ne(rax.base) {
        if size_of::<i32>() == 4 {
            Assembler::movl_Register_Register(assm as *mut Assembler, rax, lhs);
        } else {
            Assembler::movq_Register_Register(assm as *mut Assembler, rax, lhs);
        }
    }
    // i32
    Assembler::cdq(assm as *mut Assembler);
    Assembler::idivl_Register(assm as *mut Assembler, rhs);
    // Move back the result (in {eax} or {edx}) into the {dst} register.
    let kResultReg = Register { base: RegisterBase::<Register> { reg_code_: N, _of: std::marker::PhantomData } };
    if dst.base.op_ne(kResultReg.base) {
        if size_of::<i32>() == 4 {
            Assembler::movl_Register_Register(assm as *mut Assembler, dst, kResultReg);
        } else {
            Assembler::movq_Register_Register(assm as *mut Assembler, dst, kResultReg);
        }
    }
    if special_case_minus_1 {
        Assembler::bind(assm as *mut Assembler, &raw mut done);
    }
}

pub unsafe fn liftoff_EmitIntDivOrRem_LiftoffAssembler_ptr_Register_Register_Register_7c3e7<
    const DIV_OR_REM: u8,
    const N: i8,
>(
    assm: *mut LiftoffAssembler,
    dst: Register,
    lhs: Register,
    mut rhs: Register,
    trap_div_by_zero: *mut Label,
    trap_div_unrepresentable: *mut Label,
) {
    let needs_unrepresentable_check = DIV_OR_REM == div_or_rem::kDiv;
    let special_case_minus_1 = DIV_OR_REM == div_or_rem::kRem;
    // For division, the lhs is always taken from {rdx:rax}. Callers need to
    // make sure these registers are unused. If {rhs} is stored in one of them,
    // move it to another temporary register.
    if rhs.base.op_eq(rax.base) || rhs.base.op_eq(rdx.base) {
        if size_of::<isize>() == 4 {
            Assembler::movl_Register_Register(assm as *mut Assembler, kScratchRegister, rhs);
        } else {
            Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, rhs);
        }
        rhs = kScratchRegister;
    }
    // Check for division by zero.
    if size_of::<isize>() == 4 {
        Assembler::testl_Register_Register(assm as *mut Assembler, rhs, rhs);
    } else {
        Assembler::testq_Register_Register(assm as *mut Assembler, rhs, rhs);
    }
    Assembler::j_Label_ptr(assm as *mut Assembler, zero, trap_div_by_zero, Label::kFar);
    let mut done = Label::new();
    if needs_unrepresentable_check {
        // Check for {kMinInt / -1}. This is unrepresentable.
        let mut do_div = Label::new();
        if size_of::<isize>() == 4 {
            Assembler::cmpl_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, &raw mut do_div, Label::kFar);
        // {lhs} is min int if {lhs - 1} overflows.
        if size_of::<isize>() == 4 {
            Assembler::cmpl_Register_Immediate(assm as *mut Assembler, lhs, Immediate::new(1));
        } else {
            Assembler::cmpq_Register_Immediate(assm as *mut Assembler, lhs, Immediate::new(1));
        }
        Assembler::j_Label_ptr(
            assm as *mut Assembler,
            crate::src::codegen::x64::assembler_x64::overflow,
            trap_div_unrepresentable,
            Label::kFar,
        );
        Assembler::bind(assm as *mut Assembler, &raw mut do_div);
    } else if special_case_minus_1 {
        // {lhs % -1} is always 0 (needs to be special cased because {kMinInt / -1}
        // cannot be computed).
        let mut do_rem = Label::new();
        if size_of::<isize>() == 4 {
            Assembler::cmpl_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, &raw mut do_rem, Label::kFar);
        // clang-format off
        // (conflicts with presubmit checks because it is confused about "xor")
        if size_of::<isize>() == 4 {
            Assembler::xorl_Register_Register(assm as *mut Assembler, dst, dst);
        } else {
            Assembler::xorq_Register_Register(assm as *mut Assembler, dst, dst);
        }
        // clang-format on
        Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
        Assembler::bind(assm as *mut Assembler, &raw mut do_rem);
    }
    // Now move {lhs} into {eax}, then zero-extend or sign-extend into {edx}, then
    // do the division.
    if lhs.base.op_ne(rax.base) {
        if size_of::<isize>() == 4 {
            Assembler::movl_Register_Register(assm as *mut Assembler, rax, lhs);
        } else {
            Assembler::movq_Register_Register(assm as *mut Assembler, rax, lhs);
        }
    }
    // i64
    Assembler::cqo(assm as *mut Assembler);
    Assembler::idivq_Register(assm as *mut Assembler, rhs);
    // Move back the result (in {eax} or {edx}) into the {dst} register.
    let kResultReg = Register { base: RegisterBase::<Register> { reg_code_: N, _of: std::marker::PhantomData } };
    if dst.base.op_ne(kResultReg.base) {
        if size_of::<isize>() == 4 {
            Assembler::movl_Register_Register(assm as *mut Assembler, dst, kResultReg);
        } else {
            Assembler::movq_Register_Register(assm as *mut Assembler, dst, kResultReg);
        }
    }
    if special_case_minus_1 {
        Assembler::bind(assm as *mut Assembler, &raw mut done);
    }
}

pub unsafe fn liftoff_EmitIntDivOrRem_LiftoffAssembler_ptr_Register_Register_Register_d33ed<const N: i8>(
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
    if rhs.base.op_eq(rax.base) || rhs.base.op_eq(rdx.base) {
        if size_of::<u32>() == 4 {
            Assembler::movl_Register_Register(assm as *mut Assembler, kScratchRegister, rhs);
        } else {
            Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, rhs);
        }
        rhs = kScratchRegister;
    }
    // Check for division by zero.
    if size_of::<u32>() == 4 {
        Assembler::testl_Register_Register(assm as *mut Assembler, rhs, rhs);
    } else {
        Assembler::testq_Register_Register(assm as *mut Assembler, rhs, rhs);
    }
    Assembler::j_Label_ptr(assm as *mut Assembler, zero, trap_div_by_zero, Label::kFar);
    let mut done = Label::new();
    if needs_unrepresentable_check {
        // Check for {kMinInt / -1}. This is unrepresentable.
        let mut do_div = Label::new();
        if size_of::<u32>() == 4 {
            Assembler::cmpl_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, &raw mut do_div, Label::kFar);
        // {lhs} is min int if {lhs - 1} overflows.
        if size_of::<u32>() == 4 {
            Assembler::cmpl_Register_Immediate(assm as *mut Assembler, lhs, Immediate::new(1));
        } else {
            Assembler::cmpq_Register_Immediate(assm as *mut Assembler, lhs, Immediate::new(1));
        }
        Assembler::j_Label_ptr(
            assm as *mut Assembler,
            crate::src::codegen::x64::assembler_x64::overflow,
            trap_div_unrepresentable,
            Label::kFar,
        );
        Assembler::bind(assm as *mut Assembler, &raw mut do_div);
    } else if special_case_minus_1 {
        // {lhs % -1} is always 0 (needs to be special cased because {kMinInt / -1}
        // cannot be computed).
        let mut do_rem = Label::new();
        if size_of::<u32>() == 4 {
            Assembler::cmpl_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, &raw mut do_rem, Label::kFar);
        // clang-format off
        // (conflicts with presubmit checks because it is confused about "xor")
        if size_of::<u32>() == 4 {
            Assembler::xorl_Register_Register(assm as *mut Assembler, dst, dst);
        } else {
            Assembler::xorq_Register_Register(assm as *mut Assembler, dst, dst);
        }
        // clang-format on
        Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
        Assembler::bind(assm as *mut Assembler, &raw mut do_rem);
    }
    // Now move {lhs} into {eax}, then zero-extend or sign-extend into {edx}, then
    // do the division.
    if lhs.base.op_ne(rax.base) {
        if size_of::<u32>() == 4 {
            Assembler::movl_Register_Register(assm as *mut Assembler, rax, lhs);
        } else {
            Assembler::movq_Register_Register(assm as *mut Assembler, rax, lhs);
        }
    }
    // u32
    Assembler::xorl_Register_Register(assm as *mut Assembler, rdx, rdx);
    Assembler::divl_Register(assm as *mut Assembler, rhs);
    // Move back the result (in {eax} or {edx}) into the {dst} register.
    let kResultReg = Register { base: RegisterBase::<Register> { reg_code_: N, _of: std::marker::PhantomData } };
    if dst.base.op_ne(kResultReg.base) {
        if size_of::<u32>() == 4 {
            Assembler::movl_Register_Register(assm as *mut Assembler, dst, kResultReg);
        } else {
            Assembler::movq_Register_Register(assm as *mut Assembler, dst, kResultReg);
        }
    }
    if special_case_minus_1 {
        Assembler::bind(assm as *mut Assembler, &raw mut done);
    }
}

pub unsafe fn liftoff_EmitIntDivOrRem_LiftoffAssembler_ptr_Register_Register_Register_3d69d<const N: i8>(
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
    if rhs.base.op_eq(rax.base) || rhs.base.op_eq(rdx.base) {
        if size_of::<usize>() == 4 {
            Assembler::movl_Register_Register(assm as *mut Assembler, kScratchRegister, rhs);
        } else {
            Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, rhs);
        }
        rhs = kScratchRegister;
    }
    // Check for division by zero.
    if size_of::<usize>() == 4 {
        Assembler::testl_Register_Register(assm as *mut Assembler, rhs, rhs);
    } else {
        Assembler::testq_Register_Register(assm as *mut Assembler, rhs, rhs);
    }
    Assembler::j_Label_ptr(assm as *mut Assembler, zero, trap_div_by_zero, Label::kFar);
    let mut done = Label::new();
    if needs_unrepresentable_check {
        // Check for {kMinInt / -1}. This is unrepresentable.
        let mut do_div = Label::new();
        if size_of::<usize>() == 4 {
            Assembler::cmpl_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, &raw mut do_div, Label::kFar);
        // {lhs} is min int if {lhs - 1} overflows.
        if size_of::<usize>() == 4 {
            Assembler::cmpl_Register_Immediate(assm as *mut Assembler, lhs, Immediate::new(1));
        } else {
            Assembler::cmpq_Register_Immediate(assm as *mut Assembler, lhs, Immediate::new(1));
        }
        Assembler::j_Label_ptr(
            assm as *mut Assembler,
            crate::src::codegen::x64::assembler_x64::overflow,
            trap_div_unrepresentable,
            Label::kFar,
        );
        Assembler::bind(assm as *mut Assembler, &raw mut do_div);
    } else if special_case_minus_1 {
        // {lhs % -1} is always 0 (needs to be special cased because {kMinInt / -1}
        // cannot be computed).
        let mut do_rem = Label::new();
        if size_of::<usize>() == 4 {
            Assembler::cmpl_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        } else {
            Assembler::cmpq_Register_Immediate(assm as *mut Assembler, rhs, Immediate::new(-1));
        }
        Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, &raw mut do_rem, Label::kFar);
        // clang-format off
        // (conflicts with presubmit checks because it is confused about "xor")
        if size_of::<usize>() == 4 {
            Assembler::xorl_Register_Register(assm as *mut Assembler, dst, dst);
        } else {
            Assembler::xorq_Register_Register(assm as *mut Assembler, dst, dst);
        }
        // clang-format on
        Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
        Assembler::bind(assm as *mut Assembler, &raw mut do_rem);
    }
    // Now move {lhs} into {eax}, then zero-extend or sign-extend into {edx}, then
    // do the division.
    if lhs.base.op_ne(rax.base) {
        if size_of::<usize>() == 4 {
            Assembler::movl_Register_Register(assm as *mut Assembler, rax, lhs);
        } else {
            Assembler::movq_Register_Register(assm as *mut Assembler, rax, lhs);
        }
    }
    // u64
    Assembler::xorq_Register_Register(assm as *mut Assembler, rdx, rdx);
    Assembler::divq_Register(assm as *mut Assembler, rhs);
    // Move back the result (in {eax} or {edx}) into the {dst} register.
    let kResultReg = Register { base: RegisterBase::<Register> { reg_code_: N, _of: std::marker::PhantomData } };
    if dst.base.op_ne(kResultReg.base) {
        if size_of::<usize>() == 4 {
            Assembler::movl_Register_Register(assm as *mut Assembler, dst, kResultReg);
        } else {
            Assembler::movq_Register_Register(assm as *mut Assembler, dst, kResultReg);
        }
    }
    if special_case_minus_1 {
        Assembler::bind(assm as *mut Assembler, &raw mut done);
    }
}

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
        liftoff_EmitIntDivOrRem_LiftoffAssembler_ptr_Register_Register_Register_dd9b7::<0, 0>(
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
        liftoff_EmitIntDivOrRem_LiftoffAssembler_ptr_Register_Register_Register_d33ed::<0>(
            this,
            dst,
            lhs,
            rhs,
            trap_div_by_zero,
            std::ptr::null_mut::<Label>(),
        );
    }

    #[inline]
    pub unsafe fn emit_i32_rems(
        this: *mut Self,
        dst: Register,
        lhs: Register,
        rhs: Register,
        trap_div_by_zero: *mut Label,
    ) {
        liftoff_EmitIntDivOrRem_LiftoffAssembler_ptr_Register_Register_Register_dd9b7::<1, 2>(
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
        liftoff_EmitIntDivOrRem_LiftoffAssembler_ptr_Register_Register_Register_d33ed::<2>(
            this,
            dst,
            lhs,
            rhs,
            trap_div_by_zero,
            std::ptr::null_mut::<Label>(),
        );
    }

    #[inline]
    pub unsafe fn emit_i32_and(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        EmitCommutativeBinOp_666c(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32_andi(this: *mut Self, dst: Register, lhs: Register, imm: i32) {
        EmitCommutativeBinOpImm_7bf8(this, dst, lhs, imm);
    }

    #[inline]
    pub unsafe fn emit_i32_or(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        EmitCommutativeBinOp_b599(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32_ori(this: *mut Self, dst: Register, lhs: Register, imm: i32) {
        EmitCommutativeBinOpImm_01fc(this, dst, lhs, imm);
    }

    #[inline]
    pub unsafe fn emit_i32_xor(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        EmitCommutativeBinOp_0b17(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32_xori(this: *mut Self, dst: Register, lhs: Register, imm: i32) {
        EmitCommutativeBinOpImm_66e3(this, dst, lhs, imm);
    }
}

#[inline]
pub unsafe fn EmitShiftOperation<const KIND: u8>(
    assm: *mut LiftoffAssembler,
    dst: Register,
    mut src: Register,
    amount: Register,
    emit_shift: rt::MemberFn,
) {
    // If dst is rcx, compute into the scratch register first, then move to rcx.
    if dst.base.op_eq(rcx.base) {
        LiftoffAssembler::Move_Register(assm, kScratchRegister, src, KIND);
        if amount.base.op_ne(rcx.base) {
            LiftoffAssembler::Move_Register(assm, rcx, amount, KIND);
        }
        emit_shift.get::<unsafe fn(*mut Assembler, u8), _>(assm as *mut Assembler)(
            emit_shift.adjust(assm as *mut Assembler),
            rt::same_bytes(kScratchRegister),
        );
        LiftoffAssembler::Move_Register(assm, rcx, kScratchRegister, KIND);
        return;
    }
    // Move amount into rcx. If rcx is in use, move its content into the scratch
    // register. If src is rcx, src is now the scratch register.
    let mut use_scratch = false;
    if amount.base.op_ne(rcx.base) {
        use_scratch = src.base.op_eq(rcx.base)
            || LiftoffAssembler_CacheState::is_used(
                LiftoffAssembler::cache_state(assm),
                LiftoffRegister::new_Register(rcx),
            );
        if use_scratch {
            Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, rcx);
        }
        if src.base.op_eq(rcx.base) {
            src = kScratchRegister;
        }
        LiftoffAssembler::Move_Register(assm, rcx, amount, KIND);
    }
    // Do the actual shift.
    if dst.base.op_ne(src.base) {
        LiftoffAssembler::Move_Register(assm, dst, src, KIND);
    }
    emit_shift.get::<unsafe fn(*mut Assembler, u8), _>(assm as *mut Assembler)(
        emit_shift.adjust(assm as *mut Assembler),
        rt::same_bytes(dst),
    );
    // Restore rcx if needed.
    if use_scratch {
        Assembler::movq_Register_Register(assm as *mut Assembler, rcx, kScratchRegister);
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i32_shl(this: *mut Self, dst: Register, src: Register, amount: Register) {
        EmitShiftOperation::<1>(
            this,
            dst,
            src,
            amount,
            rt::MemberFn::new(Assembler::shll_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i32_shli(this: *mut Self, dst: Register, src: Register, amount: i32) {
        if dst.base.op_ne(src.base) {
            Assembler::movl_Register_Register(this as *mut Assembler, dst, src);
        }
        Assembler::shll_Register(this as *mut Assembler, dst, Immediate::new(amount & 31));
    }

    #[inline]
    pub unsafe fn emit_i32_sar(this: *mut Self, dst: Register, src: Register, amount: Register) {
        EmitShiftOperation::<1>(
            this,
            dst,
            src,
            amount,
            rt::MemberFn::new(Assembler::sarl_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i32_sari(this: *mut Self, dst: Register, src: Register, amount: i32) {
        if dst.base.op_ne(src.base) {
            Assembler::movl_Register_Register(this as *mut Assembler, dst, src);
        }
        Assembler::sarl_Register(this as *mut Assembler, dst, Immediate::new(amount & 31));
    }

    #[inline]
    pub unsafe fn emit_i32_shr(this: *mut Self, dst: Register, src: Register, amount: Register) {
        EmitShiftOperation::<1>(
            this,
            dst,
            src,
            amount,
            rt::MemberFn::new(Assembler::shrl_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i32_shri(this: *mut Self, dst: Register, src: Register, amount: i32) {
        if dst.base.op_ne(src.base) {
            Assembler::movl_Register_Register(this as *mut Assembler, dst, src);
        }
        Assembler::shrl_Register(this as *mut Assembler, dst, Immediate::new(amount & 31));
    }

    /// i32 unops.
    #[inline]
    pub unsafe fn emit_i32_clz(this: *mut Self, dst: Register, src: Register) {
        MacroAssembler::Lzcntl_Register(this as *mut MacroAssembler, dst, src);
    }

    #[inline]
    pub unsafe fn emit_i32_ctz(this: *mut Self, dst: Register, src: Register) {
        MacroAssembler::Tzcntl_Register(this as *mut MacroAssembler, dst, src);
    }

    #[inline]
    pub unsafe fn emit_i32_popcnt(this: *mut Self, dst: Register, src: Register) -> bool {
        if !CpuFeatures::IsSupported(POPCNT) {
            return false;
        }
        Assembler::popcntl_Register(this as *mut Assembler, dst, src);
        true
    }

    /// i64 binops.
    /// Most variants taking an immediate as second input only need to support
    /// 32-bit immediates, because that't the only type of constant we track.
    /// Some (like addition) are also called in other situation where we can have
    /// bigger immediates. In that case we type the immediate as int64_t.
    #[inline]
    pub unsafe fn emit_i64_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        if lhs.gp().base.op_ne(dst.gp().base) {
            Assembler::leaq_Register_Operand(this as *mut Assembler, dst.gp(), {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_2, lhs.gp(), rhs.gp(), times_1, 0);
                *v_2
            });
        } else {
            Assembler::addq_Register_Register(this as *mut Assembler, dst.gp(), rhs.gp());
        }
    }

    #[inline]
    pub unsafe fn emit_i64_addi(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: isize) {
        if !is_int32(imm) {
            MacroAssembler::Move_Register_isize(this as *mut MacroAssembler, kScratchRegister, imm);
            if lhs.gp().base.op_eq(dst.gp().base) {
                Assembler::addq_Register_Register(this as *mut Assembler, dst.gp(), kScratchRegister);
            } else {
                Assembler::leaq_Register_Operand(this as *mut Assembler, dst.gp(), {
                    rt::local!(v_2, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(v_2, lhs.gp(), kScratchRegister, times_1, 0);
                    *v_2
                });
            }
        } else if lhs.gp().base.op_eq(dst.gp().base) {
            Assembler::addq_Register_Immediate(this as *mut Assembler, dst.gp(), Immediate::new(imm as i32));
        } else {
            Assembler::leaq_Register_Operand(this as *mut Assembler, dst.gp(), {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, lhs.gp(), imm as i32);
                *v_4
            });
        }
    }
}

pub unsafe fn EmitI64MulWide_imulq_Register(assm: *mut LiftoffAssembler) {
    let lrax = LiftoffRegister::new_Register(rax);
    let lrdx = LiftoffRegister::new_Register(rdx);
    // For simplicity, force the input into rdx (the explicit input to the
    // multiply). We have to free up rdx anyway because the machine instruction
    // will overwrite it.
    LiftoffAssembler::PopToFixedRegister(assm, lrdx);
    LiftoffAssembler::PopToFixedRegister(assm, lrax);
    // PopToFixedRegister can return without spilling the register.
    LiftoffAssembler::SpillRegisters_Register_Register(assm, rax, rdx);
    // lhs = rax is implicit. Result is in [rdx:rax].
    Assembler::imulq_Register(assm as *mut Assembler, rdx);
    LiftoffAssembler::PushRegister(assm, kI64, lrax);
    LiftoffAssembler::PushRegister(assm, kI64, lrdx);
}

pub unsafe fn EmitI64MulWide_mulq(assm: *mut LiftoffAssembler) {
    let lrax = LiftoffRegister::new_Register(rax);
    let lrdx = LiftoffRegister::new_Register(rdx);
    // For simplicity, force the input into rdx (the explicit input to the
    // multiply). We have to free up rdx anyway because the machine instruction
    // will overwrite it.
    LiftoffAssembler::PopToFixedRegister(assm, lrdx);
    LiftoffAssembler::PopToFixedRegister(assm, lrax);
    // PopToFixedRegister can return without spilling the register.
    LiftoffAssembler::SpillRegisters_Register_Register(assm, rax, rdx);
    // lhs = rax is implicit. Result is in [rdx:rax].
    Assembler::mulq_Register(assm as *mut Assembler, rdx);
    LiftoffAssembler::PushRegister(assm, kI64, lrax);
    LiftoffAssembler::PushRegister(assm, kI64, lrdx);
}

impl LiftoffAssembler {
    /// i64 wide ops
    #[inline]
    pub unsafe fn emit_i64_mul_wide_s(this: *mut Self) { EmitI64MulWide_imulq_Register(this); }

    #[inline]
    pub unsafe fn emit_i64_mul_wide_u(this: *mut Self) { EmitI64MulWide_mulq(this); }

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
        if dst_low.base.op_eq(al.base) {
            Assembler::addq_Register_Register(this as *mut Assembler, dst_low, bl);
        } else {
            Assembler::movq_Register_Register(this as *mut Assembler, dst_low, al);
            Assembler::addq_Register_Register(this as *mut Assembler, dst_low, bl);
        }
        if dst_high.base.op_eq(ah.base) {
            Assembler::adcq_Register_Register(this as *mut Assembler, dst_high, bh);
        } else {
            Assembler::movq_Register_Register(this as *mut Assembler, dst_high, ah);
            Assembler::adcq_Register_Register(this as *mut Assembler, dst_high, bh);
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
        if dst_low.base.op_eq(al.base) {
            Assembler::subq_Register_Register(this as *mut Assembler, dst_low, bl);
        } else {
            Assembler::movq_Register_Register(this as *mut Assembler, dst_low, al);
            Assembler::subq_Register_Register(this as *mut Assembler, dst_low, bl);
        }
        if dst_high.base.op_eq(ah.base) {
            Assembler::sbbq_Register_Register(this as *mut Assembler, dst_high, bh);
        } else {
            Assembler::movq_Register_Register(this as *mut Assembler, dst_high, ah);
            Assembler::sbbq_Register_Register(this as *mut Assembler, dst_high, bh);
        }
    }

    #[inline]
    pub unsafe fn emit_i64_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        if lhs.gp().base.op_eq(rhs.gp().base) {
            Assembler::xorq_Register_Register(this as *mut Assembler, dst.gp(), dst.gp());
        } else if dst.gp().base.op_eq(rhs.gp().base) {
            Assembler::negq_Register(this as *mut Assembler, dst.gp());
            Assembler::addq_Register_Register(this as *mut Assembler, dst.gp(), lhs.gp());
        } else {
            if dst.gp().base.op_ne(lhs.gp().base) {
                Assembler::movq_Register_Register(this as *mut Assembler, dst.gp(), lhs.gp());
            }
            Assembler::subq_Register_Register(this as *mut Assembler, dst.gp(), rhs.gp());
        }
    }

    #[inline]
    pub unsafe fn emit_i64_mul(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitCommutativeBinOp_68d2(this, dst.gp(), lhs.gp(), rhs.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_muli(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: i32) {
        if IsPowerOfTwo_i32(imm) {
            Self::emit_i64_shli(this, dst, lhs, WhichPowerOfTwo_i32(imm));
        } else {
            Assembler::imulq_Register_Register_Immediate(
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
        liftoff_EmitIntDivOrRem_LiftoffAssembler_ptr_Register_Register_Register_7c3e7::<0, 0>(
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
        liftoff_EmitIntDivOrRem_LiftoffAssembler_ptr_Register_Register_Register_3d69d::<0>(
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
        liftoff_EmitIntDivOrRem_LiftoffAssembler_ptr_Register_Register_Register_7c3e7::<1, 2>(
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
        liftoff_EmitIntDivOrRem_LiftoffAssembler_ptr_Register_Register_Register_3d69d::<2>(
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
        EmitCommutativeBinOp_f5ea(this, dst.gp(), lhs.gp(), rhs.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_andi(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: i32) {
        EmitCommutativeBinOpImm_a889(this, dst.gp(), lhs.gp(), imm);
    }

    #[inline]
    pub unsafe fn emit_i64_or(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitCommutativeBinOp_ad66(this, dst.gp(), lhs.gp(), rhs.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_ori(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: i32) {
        EmitCommutativeBinOpImm_5ad2(this, dst.gp(), lhs.gp(), imm);
    }

    #[inline]
    pub unsafe fn emit_i64_xor(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitCommutativeBinOp_9a4c(this, dst.gp(), lhs.gp(), rhs.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_xori(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, imm: i32) {
        EmitCommutativeBinOpImm_996e(this, dst.gp(), lhs.gp(), imm);
    }

    #[inline]
    pub unsafe fn emit_i64_shl(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        EmitShiftOperation::<2>(
            this,
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::shlq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_shli(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if dst.gp().base.op_ne(src.gp().base) {
            Assembler::movq_Register_Register(this as *mut Assembler, dst.gp(), src.gp());
        }
        Assembler::shlq_Register(this as *mut Assembler, dst.gp(), Immediate::new(amount & 63));
    }

    #[inline]
    pub unsafe fn emit_i64_rol(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        EmitShiftOperation::<2>(
            this,
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::rolq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_roli(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if dst.gp().base.op_ne(src.gp().base) {
            Assembler::movq_Register_Register(this as *mut Assembler, dst.gp(), src.gp());
        }
        Assembler::rolq_Register(this as *mut Assembler, dst.gp(), Immediate::new(amount & 63));
    }

    #[inline]
    pub unsafe fn emit_i64_ror(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        EmitShiftOperation::<2>(
            this,
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::rorq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_rori(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if dst.gp().base.op_ne(src.gp().base) {
            Assembler::movq_Register_Register(this as *mut Assembler, dst.gp(), src.gp());
        }
        Assembler::rorq_Register(this as *mut Assembler, dst.gp(), Immediate::new(amount & 63));
    }

    #[inline]
    pub unsafe fn emit_i64_sar(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        EmitShiftOperation::<2>(
            this,
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::sarq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_sari(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if dst.gp().base.op_ne(src.gp().base) {
            Assembler::movq_Register_Register(this as *mut Assembler, dst.gp(), src.gp());
        }
        Assembler::sarq_Register(this as *mut Assembler, dst.gp(), Immediate::new(amount & 63));
    }

    #[inline]
    pub unsafe fn emit_i64_shr(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: Register) {
        EmitShiftOperation::<2>(
            this,
            dst.gp(),
            src.gp(),
            amount,
            rt::MemberFn::new(Assembler::shrq_cl_plain as unsafe fn(*mut Assembler, u8)),
        );
    }

    #[inline]
    pub unsafe fn emit_i64_shri(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, amount: i32) {
        if !dst.op_eq(src) {
            Assembler::movq_Register_Register(this as *mut Assembler, dst.gp(), src.gp());
        }
        Assembler::shrq_Register(this as *mut Assembler, dst.gp(), Immediate::new(amount & 63));
    }

    /// i64 unops.
    #[inline]
    pub unsafe fn emit_i64_clz(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        MacroAssembler::Lzcntq_Register(this as *mut MacroAssembler, dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_ctz(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        MacroAssembler::Tzcntq_Register(this as *mut MacroAssembler, dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_popcnt(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::IsSupported(POPCNT) {
            return false;
        }
        Assembler::popcntq_Register(this as *mut Assembler, dst.gp(), src.gp());
        true
    }

    /// Warning: may clobber {dst} on some architectures!
    #[inline]
    pub unsafe fn IncrementSmi(this: *mut Self, dst: LiftoffRegister, offset: i32) {
        MacroAssembler::SmiAddConstant(
            this as *mut MacroAssembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, dst.gp(), offset);
                *v_1
            },
            Smi::FromInt(1),
        );
    }

    #[inline]
    pub unsafe fn DecrementMaxSteps(
        this: *mut Self,
        max_steps_ptr: *mut i32,
        mut steps: variant_i32_pair_Register_ValueKind,
        trap_label: *mut Label,
        mut pinned: LiftoffRegList,
    ) {
        let addr = kScratchRegister;
        Assembler::movq_Register_Immediate64(
            this as *mut Assembler,
            addr,
            Immediate64::new(max_steps_ptr as usize as isize),
        );
        let steps_const = get_if_i32_i32_pair_Register_ValueKind(&raw mut steps);
        if !steps_const.is_null() {
            Assembler::subl_Operand_Immediate(
                this as *mut Assembler,
                {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, addr, 0);
                    *v_1
                },
                Immediate::new(*steps_const),
            );
            Assembler::j_Label_ptr(this as *mut Assembler, negative, trap_label, Label::kFar);
            return;
        }
        let mut parts = *get_d1e7(&raw mut steps);
        let reg = __Cr_get_T_610_8d36b::<Register, ValueKind>(&raw mut parts);
        let kind = __Cr_get_T_610_04e97::<Register, ValueKind>(&raw mut parts);
        let max_steps = kScratchRegister2;
        let scratch = LiftoffRegList::set_LiftoffRegister(
            &raw mut pinned,
            Self::GetUnusedRegister_RegClass_LiftoffRegList(this, kGpReg, pinned),
        )
        .gp();
        // Decrement the counter. If it underflows, clamp to -1 to prevent
        // wraparound into positive range. {sbbq} sets {scratch} to -1 if there was
        // a borrow (CF=1), and 0 otherwise. {orq}/{orl} then sets {max_steps} to -1
        // if there was a borrow.
        if *kind == kI64 {
            Assembler::movsxlq(this as *mut Assembler, max_steps, {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, addr, 0);
                *v_2
            });
            Assembler::subq_Register_Register(this as *mut Assembler, max_steps, *reg);
            Assembler::sbbq_Register_Register(this as *mut Assembler, scratch, scratch);
            Assembler::orq_Register_Register(this as *mut Assembler, max_steps, scratch);
        } else {
            Assembler::movl_Register_Operand(this as *mut Assembler, max_steps, {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, addr, 0);
                *v_3
            });
            Assembler::subl_Register_Register(this as *mut Assembler, max_steps, *reg);
            Assembler::sbbl_Register_Register(this as *mut Assembler, scratch, scratch);
            Assembler::orl_Register_Register(this as *mut Assembler, max_steps, scratch);
        }
        Assembler::movl_Operand_Register(
            this as *mut Assembler,
            {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, addr, 0);
                *v_4
            },
            max_steps,
        );
        // Now trap if the (possibly capped) result is negative.
        Assembler::j_Label_ptr(this as *mut Assembler, negative, trap_label, Label::kFar);
    }

    #[inline]
    pub unsafe fn emit_u32_to_uintptr(this: *mut Self, dst: Register, src: Register) {
        if dst.base.op_ne(src.base) {
            Assembler::movl_Register_Register(this as *mut Assembler, dst, src);
        }
    }

    /// For security hardening: unconditionally clear {dst}'s high word.
    #[inline]
    pub unsafe fn clear_i32_upper_half(this: *mut Self, dst: Register) {
        Assembler::movl_Register_Register(this as *mut Assembler, dst, dst);
    }

    /// f32 binops.
    #[inline]
    pub unsafe fn emit_f32_add(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vaddss_XMMRegister(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.op_eq(rhs.base) {
            Assembler::addss_XMMRegister(this as *mut Assembler, dst, lhs);
        } else {
            if dst.base.op_ne(lhs.base) {
                Assembler::movss_XMMRegister_XMMRegister(this as *mut Assembler, dst, lhs);
            }
            Assembler::addss_XMMRegister(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f32_sub(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vsubss_XMMRegister(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.op_eq(rhs.base) {
            Assembler::movss_XMMRegister_XMMRegister(this as *mut Assembler, kScratchDoubleReg, rhs);
            Assembler::movss_XMMRegister_XMMRegister(this as *mut Assembler, dst, lhs);
            Assembler::subss_XMMRegister(this as *mut Assembler, dst, kScratchDoubleReg);
        } else {
            if dst.base.op_ne(lhs.base) {
                Assembler::movss_XMMRegister_XMMRegister(this as *mut Assembler, dst, lhs);
            }
            Assembler::subss_XMMRegister(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f32_mul(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmulss_XMMRegister(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.op_eq(rhs.base) {
            Assembler::mulss_XMMRegister(this as *mut Assembler, dst, lhs);
        } else {
            if dst.base.op_ne(lhs.base) {
                Assembler::movss_XMMRegister_XMMRegister(this as *mut Assembler, dst, lhs);
            }
            Assembler::mulss_XMMRegister(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f32_div(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vdivss_XMMRegister(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.op_eq(rhs.base) {
            Assembler::movss_XMMRegister_XMMRegister(this as *mut Assembler, kScratchDoubleReg, rhs);
            Assembler::movss_XMMRegister_XMMRegister(this as *mut Assembler, dst, lhs);
            Assembler::divss_XMMRegister(this as *mut Assembler, dst, kScratchDoubleReg);
        } else {
            if dst.base.op_ne(lhs.base) {
                Assembler::movss_XMMRegister_XMMRegister(this as *mut Assembler, dst, lhs);
            }
            Assembler::divss_XMMRegister(this as *mut Assembler, dst, rhs);
        }
    }
}

pub type MinOrMax = u8;
pub mod min_or_max {
    pub const kMin: u8 = 0;
    pub const kMax: u8 = 1;
}

#[inline]
pub unsafe fn EmitFloatMinOrMax<type_: Copy>(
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
        SharedMacroAssemblerBase::Ucomiss_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, lhs, rhs);
    } else {
        SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, lhs, rhs);
    }
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_even, &raw mut is_nan, Label::kNear); // PF=1
    Assembler::j_Label_ptr(assm as *mut Assembler, below, &raw mut lhs_below_rhs, Label::kNear); // CF=1
    Assembler::j_Label_ptr(assm as *mut Assembler, above, &raw mut lhs_above_rhs, Label::kNear); // CF=0 && ZF=0
    // If we get here, then either
    // a) {lhs == rhs},
    // b) {lhs == -0.0} and {rhs == 0.0}, or
    // c) {lhs == 0.0} and {rhs == -0.0}.
    // For a), it does not matter whether we return {lhs} or {rhs}. Check the sign
    // bit of {rhs} to differentiate b) and c).
    if size_of::<type_>() == 4 {
        SharedMacroAssemblerBase::Movmskps_Register_XMMRegister(
            assm as *mut SharedMacroAssemblerBase,
            kScratchRegister,
            rhs,
        );
    } else {
        SharedMacroAssemblerBase::Movmskpd_Register_XMMRegister(
            assm as *mut SharedMacroAssemblerBase,
            kScratchRegister,
            rhs,
        );
    }
    Assembler::testl_Register_Immediate(assm as *mut Assembler, kScratchRegister, Immediate::new(1));
    Assembler::j_Label_ptr(assm as *mut Assembler, zero, &raw mut lhs_below_rhs, Label::kNear);
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut lhs_above_rhs, Label::kNear);
    Assembler::bind(assm as *mut Assembler, &raw mut is_nan);
    // Create a NaN output.
    if size_of::<type_>() == 4 {
        SharedMacroAssemblerBase::Xorps_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, dst, dst);
    } else {
        SharedMacroAssemblerBase::Xorpd_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, dst, dst);
    }
    if size_of::<type_>() == 4 {
        SharedMacroAssemblerBase::Divss_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, dst, dst);
    } else {
        SharedMacroAssemblerBase::Divsd_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, dst, dst);
    }
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kNear);
    Assembler::bind(assm as *mut Assembler, &raw mut lhs_below_rhs);
    let lhs_below_rhs_src = *if min_or_max == min_or_max::kMin { &raw mut lhs } else { &raw mut rhs };
    if dst.base.op_ne(lhs_below_rhs_src.base) {
        if size_of::<type_>() == 4 {
            SharedMacroAssemblerBase::Movss_XMMRegister_XMMRegister(
                assm as *mut SharedMacroAssemblerBase,
                dst,
                lhs_below_rhs_src,
            );
        } else {
            SharedMacroAssemblerBase::Movsd_XMMRegister_XMMRegister(
                assm as *mut SharedMacroAssemblerBase,
                dst,
                lhs_below_rhs_src,
            );
        }
    }
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kNear);
    Assembler::bind(assm as *mut Assembler, &raw mut lhs_above_rhs);
    let lhs_above_rhs_src = *if min_or_max == min_or_max::kMin { &raw mut rhs } else { &raw mut lhs };
    if dst.base.op_ne(lhs_above_rhs_src.base) {
        if size_of::<type_>() == 4 {
            SharedMacroAssemblerBase::Movss_XMMRegister_XMMRegister(
                assm as *mut SharedMacroAssemblerBase,
                dst,
                lhs_above_rhs_src,
            );
        } else {
            SharedMacroAssemblerBase::Movsd_XMMRegister_XMMRegister(
                assm as *mut SharedMacroAssemblerBase,
                dst,
                lhs_above_rhs_src,
            );
        }
    }
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f32_min(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        EmitFloatMinOrMax::<f32>(this, dst, lhs, rhs, min_or_max::kMin);
    }

    #[inline]
    pub unsafe fn emit_f32_max(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        EmitFloatMinOrMax::<f32>(this, dst, lhs, rhs, min_or_max::kMax);
    }

    #[inline]
    pub unsafe fn emit_f32_copysign(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        SharedMacroAssemblerBase::Movd_Register_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchRegister,
            lhs,
        );
        Assembler::andl_Register_Immediate(
            this as *mut Assembler,
            kScratchRegister,
            Immediate::new(!LiftoffAssembler_emit_f32_copysign_kF32SignBit),
        );
        SharedMacroAssemblerBase::Movd_Register_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchRegister2,
            rhs,
        );
        Assembler::andl_Register_Immediate(
            this as *mut Assembler,
            kScratchRegister2,
            Immediate::new(LiftoffAssembler_emit_f32_copysign_kF32SignBit),
        );
        Assembler::orl_Register_Register(this as *mut Assembler, kScratchRegister, kScratchRegister2);
        SharedMacroAssemblerBase::Movd_XMMRegister_Register(
            this as *mut SharedMacroAssemblerBase,
            dst,
            kScratchRegister,
        );
    }
}

pub const LiftoffAssembler_emit_f32_copysign_kF32SignBit: i32 = 1 << 31;

impl LiftoffAssembler {
    /// f32 unops.
    #[inline]
    pub unsafe fn emit_f32_abs(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if dst.base.op_eq(src.base) {
            MacroAssembler::Move_XMMRegister_u32(this as *mut MacroAssembler, kScratchDoubleReg, (1 << 31) - 1);
            SharedMacroAssemblerBase::Andps_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst,
                kScratchDoubleReg,
            );
        } else {
            MacroAssembler::Move_XMMRegister_u32(this as *mut MacroAssembler, dst, (1 << 31) - 1);
            SharedMacroAssemblerBase::Andps_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
        }
    }

    #[inline]
    pub unsafe fn emit_f32_neg(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if dst.base.op_eq(src.base) {
            MacroAssembler::Move_XMMRegister_u32(
                this as *mut MacroAssembler,
                kScratchDoubleReg,
                LiftoffAssembler_emit_f32_neg_kSignBit,
            );
            SharedMacroAssemblerBase::Xorps_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst,
                kScratchDoubleReg,
            );
        } else {
            MacroAssembler::Move_XMMRegister_u32(
                this as *mut MacroAssembler,
                dst,
                LiftoffAssembler_emit_f32_neg_kSignBit,
            );
            SharedMacroAssemblerBase::Xorps_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
        }
    }
}

pub const LiftoffAssembler_emit_f32_neg_kSignBit: u32 = 1 << 31;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f32_ceil(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::IsSupported(SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::Roundss_XMMRegister_24df(this as *mut SharedMacroAssemblerBase, dst, src, kRoundUp);
        true
    }

    #[inline]
    pub unsafe fn emit_f32_floor(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::IsSupported(SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::Roundss_XMMRegister_24df(this as *mut SharedMacroAssemblerBase, dst, src, kRoundDown);
        true
    }

    #[inline]
    pub unsafe fn emit_f32_trunc(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::IsSupported(SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::Roundss_XMMRegister_24df(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            kRoundToZero,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32_nearest_int(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::IsSupported(SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::Roundss_XMMRegister_24df(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            kRoundToNearest,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32_sqrt(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        SharedMacroAssemblerBase::Sqrtss_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
    }

    /// f64 binops.
    #[inline]
    pub unsafe fn emit_f64_add(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vaddsd_XMMRegister(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.op_eq(rhs.base) {
            Assembler::addsd_XMMRegister(this as *mut Assembler, dst, lhs);
        } else {
            if dst.base.op_ne(lhs.base) {
                Assembler::movsd_XMMRegister_XMMRegister(this as *mut Assembler, dst, lhs);
            }
            Assembler::addsd_XMMRegister(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_sub(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vsubsd_XMMRegister(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.op_eq(rhs.base) {
            Assembler::movsd_XMMRegister_XMMRegister(this as *mut Assembler, kScratchDoubleReg, rhs);
            Assembler::movsd_XMMRegister_XMMRegister(this as *mut Assembler, dst, lhs);
            Assembler::subsd_XMMRegister(this as *mut Assembler, dst, kScratchDoubleReg);
        } else {
            if dst.base.op_ne(lhs.base) {
                Assembler::movsd_XMMRegister_XMMRegister(this as *mut Assembler, dst, lhs);
            }
            Assembler::subsd_XMMRegister(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_mul(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vmulsd_XMMRegister(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.op_eq(rhs.base) {
            Assembler::mulsd_XMMRegister(this as *mut Assembler, dst, lhs);
        } else {
            if dst.base.op_ne(lhs.base) {
                Assembler::movsd_XMMRegister_XMMRegister(this as *mut Assembler, dst, lhs);
            }
            Assembler::mulsd_XMMRegister(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_div(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vdivsd_XMMRegister(this as *mut Assembler, dst, lhs, rhs);
        } else if dst.base.op_eq(rhs.base) {
            Assembler::movsd_XMMRegister_XMMRegister(this as *mut Assembler, kScratchDoubleReg, rhs);
            Assembler::movsd_XMMRegister_XMMRegister(this as *mut Assembler, dst, lhs);
            Assembler::divsd_XMMRegister(this as *mut Assembler, dst, kScratchDoubleReg);
        } else {
            if dst.base.op_ne(lhs.base) {
                Assembler::movsd_XMMRegister_XMMRegister(this as *mut Assembler, dst, lhs);
            }
            Assembler::divsd_XMMRegister(this as *mut Assembler, dst, rhs);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_min(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        EmitFloatMinOrMax::<f64>(this, dst, lhs, rhs, min_or_max::kMin);
    }

    #[inline]
    pub unsafe fn emit_f64_copysign(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        // Extract sign bit from {rhs} into {kScratchRegister2}.
        MacroAssembler::Movq(this as *mut MacroAssembler, kScratchRegister2, rhs);
        Assembler::shrq_Register(this as *mut Assembler, kScratchRegister2, Immediate::new(63));
        Assembler::shlq_Register(this as *mut Assembler, kScratchRegister2, Immediate::new(63));
        // Reset sign bit of {lhs} (in {kScratchRegister}).
        MacroAssembler::Movq(this as *mut MacroAssembler, kScratchRegister, lhs);
        Assembler::btrq(this as *mut Assembler, kScratchRegister, Immediate::new(63));
        // Combine both values into {kScratchRegister} and move into {dst}.
        Assembler::orq_Register_Register(this as *mut Assembler, kScratchRegister, kScratchRegister2);
        MacroAssembler::Movq_XMMRegister(this as *mut MacroAssembler, dst, kScratchRegister);
    }

    #[inline]
    pub unsafe fn emit_f64_max(this: *mut Self, dst: XMMRegister, lhs: XMMRegister, rhs: XMMRegister) {
        EmitFloatMinOrMax::<f64>(this, dst, lhs, rhs, min_or_max::kMax);
    }

    /// f64 unops.
    #[inline]
    pub unsafe fn emit_f64_abs(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if dst.base.op_eq(src.base) {
            MacroAssembler::Move_XMMRegister_usize(this as *mut MacroAssembler, kScratchDoubleReg, (1 << 63) - 1);
            SharedMacroAssemblerBase::Andpd_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst,
                kScratchDoubleReg,
            );
        } else {
            MacroAssembler::Move_XMMRegister_usize(this as *mut MacroAssembler, dst, (1 << 63) - 1);
            SharedMacroAssemblerBase::Andpd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
        }
    }

    #[inline]
    pub unsafe fn emit_f64_neg(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        if dst.base.op_eq(src.base) {
            MacroAssembler::Move_XMMRegister_usize(
                this as *mut MacroAssembler,
                kScratchDoubleReg,
                LiftoffAssembler_emit_f64_neg_kSignBit,
            );
            SharedMacroAssemblerBase::Xorpd_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst,
                kScratchDoubleReg,
            );
        } else {
            MacroAssembler::Move_XMMRegister_usize(
                this as *mut MacroAssembler,
                dst,
                LiftoffAssembler_emit_f64_neg_kSignBit,
            );
            SharedMacroAssemblerBase::Xorpd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
        }
    }
}

pub const LiftoffAssembler_emit_f64_neg_kSignBit: usize = 1 << 63;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f64_ceil(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::IsSupported(SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(this as *mut SharedMacroAssemblerBase, dst, src, kRoundUp);
        true
    }

    #[inline]
    pub unsafe fn emit_f64_floor(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::IsSupported(SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(this as *mut SharedMacroAssemblerBase, dst, src, kRoundDown);
        true
    }

    #[inline]
    pub unsafe fn emit_f64_trunc(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::IsSupported(SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            kRoundToZero,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64_nearest_int(this: *mut Self, dst: XMMRegister, src: XMMRegister) -> bool {
        if !CpuFeatures::IsSupported(SSE4_1) {
            return false;
        }
        SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
            this as *mut SharedMacroAssemblerBase,
            dst,
            src,
            kRoundToNearest,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64_sqrt(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        SharedMacroAssemblerBase::Sqrtsd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
    }
}

/// Used for float to int conversions. If the value in {converted_back} equals
/// {src} afterwards, the conversion succeeded.
#[inline]
pub unsafe fn ConvertFloatToIntAndBack_i32_f64(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f64
    // f64 -> i32
    MacroAssembler::Cvttsd2si_XMMRegister(assm as *mut MacroAssembler, dst, src);
    MacroAssembler::Cvtlsi2sd_Register(assm as *mut MacroAssembler, converted_back, dst);
}

#[inline]
pub unsafe fn ConvertFloatToIntAndBack_i32_f32(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f32
    // f32 -> i32
    MacroAssembler::Cvttss2si_XMMRegister(assm as *mut MacroAssembler, dst, src);
    MacroAssembler::Cvtlsi2ss_Register(assm as *mut MacroAssembler, converted_back, dst);
}

#[inline]
pub unsafe fn ConvertFloatToIntAndBack_isize_f64(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f64
    // f64 -> i64
    MacroAssembler::Cvttsd2siq_XMMRegister(assm as *mut MacroAssembler, dst, src);
    MacroAssembler::Cvtqsi2sd_Register(assm as *mut MacroAssembler, converted_back, dst);
}

#[inline]
pub unsafe fn ConvertFloatToIntAndBack_isize_f32(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f32
    // f32 -> i64
    MacroAssembler::Cvttss2siq_XMMRegister(assm as *mut MacroAssembler, dst, src);
    MacroAssembler::Cvtqsi2ss_Register(assm as *mut MacroAssembler, converted_back, dst);
}

#[inline]
pub unsafe fn ConvertFloatToIntAndBack_u32_f64(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f64
    // f64 -> u32
    MacroAssembler::Cvttsd2siq_XMMRegister(assm as *mut MacroAssembler, dst, src);
    Assembler::movl_Register_Register(assm as *mut Assembler, dst, dst);
    MacroAssembler::Cvtqsi2sd_Register(assm as *mut MacroAssembler, converted_back, dst);
}

#[inline]
pub unsafe fn ConvertFloatToIntAndBack_u32_f32(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    converted_back: XMMRegister,
) {
    // f32
    // f32 -> u32
    MacroAssembler::Cvttss2siq_XMMRegister(assm as *mut MacroAssembler, dst, src);
    Assembler::movl_Register_Register(assm as *mut Assembler, dst, dst);
    MacroAssembler::Cvtqsi2ss_Register(assm as *mut MacroAssembler, converted_back, dst);
}

#[inline]
pub unsafe fn EmitTruncateFloatToInt_i32_f64(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    trap: *mut Label,
) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let rounded = kScratchDoubleReg;
    let converted_back = kScratchDoubleReg2;
    // f64
    SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        kRoundToZero,
    );
    ConvertFloatToIntAndBack_i32_f64(assm, dst, rounded, converted_back);
    // f64
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
        assm as *mut SharedMacroAssemblerBase,
        converted_back,
        rounded,
    );
    // Jump to trap if PF is 0 (one of the operands was NaN) or they are not
    // equal.
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_even, trap, Label::kFar);
    Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, trap, Label::kFar);
}

#[inline]
pub unsafe fn EmitTruncateFloatToInt_i32_f32(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    trap: *mut Label,
) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let rounded = kScratchDoubleReg;
    let converted_back = kScratchDoubleReg2;
    // f32
    SharedMacroAssemblerBase::Roundss_XMMRegister_24df(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        kRoundToZero,
    );
    ConvertFloatToIntAndBack_i32_f32(assm, dst, rounded, converted_back);
    // f32
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_XMMRegister(
        assm as *mut SharedMacroAssemblerBase,
        converted_back,
        rounded,
    );
    // Jump to trap if PF is 0 (one of the operands was NaN) or they are not
    // equal.
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_even, trap, Label::kFar);
    Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, trap, Label::kFar);
}

#[inline]
pub unsafe fn EmitTruncateFloatToInt_isize_f64(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    trap: *mut Label,
) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let rounded = kScratchDoubleReg;
    let converted_back = kScratchDoubleReg2;
    // f64
    SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        kRoundToZero,
    );
    ConvertFloatToIntAndBack_isize_f64(assm, dst, rounded, converted_back);
    // f64
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
        assm as *mut SharedMacroAssemblerBase,
        converted_back,
        rounded,
    );
    // Jump to trap if PF is 0 (one of the operands was NaN) or they are not
    // equal.
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_even, trap, Label::kFar);
    Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, trap, Label::kFar);
}

#[inline]
pub unsafe fn EmitTruncateFloatToInt_isize_f32(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    trap: *mut Label,
) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let rounded = kScratchDoubleReg;
    let converted_back = kScratchDoubleReg2;
    // f32
    SharedMacroAssemblerBase::Roundss_XMMRegister_24df(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        kRoundToZero,
    );
    ConvertFloatToIntAndBack_isize_f32(assm, dst, rounded, converted_back);
    // f32
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_XMMRegister(
        assm as *mut SharedMacroAssemblerBase,
        converted_back,
        rounded,
    );
    // Jump to trap if PF is 0 (one of the operands was NaN) or they are not
    // equal.
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_even, trap, Label::kFar);
    Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, trap, Label::kFar);
}

#[inline]
pub unsafe fn EmitTruncateFloatToInt_u32_f64(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    trap: *mut Label,
) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let rounded = kScratchDoubleReg;
    let converted_back = kScratchDoubleReg2;
    // f64
    SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        kRoundToZero,
    );
    ConvertFloatToIntAndBack_u32_f64(assm, dst, rounded, converted_back);
    // f64
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
        assm as *mut SharedMacroAssemblerBase,
        converted_back,
        rounded,
    );
    // Jump to trap if PF is 0 (one of the operands was NaN) or they are not
    // equal.
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_even, trap, Label::kFar);
    Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, trap, Label::kFar);
}

#[inline]
pub unsafe fn EmitTruncateFloatToInt_u32_f32(
    assm: *mut LiftoffAssembler,
    dst: Register,
    src: XMMRegister,
    trap: *mut Label,
) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let rounded = kScratchDoubleReg;
    let converted_back = kScratchDoubleReg2;
    // f32
    SharedMacroAssemblerBase::Roundss_XMMRegister_24df(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        kRoundToZero,
    );
    ConvertFloatToIntAndBack_u32_f32(assm, dst, rounded, converted_back);
    // f32
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_XMMRegister(
        assm as *mut SharedMacroAssemblerBase,
        converted_back,
        rounded,
    );
    // Jump to trap if PF is 0 (one of the operands was NaN) or they are not
    // equal.
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_even, trap, Label::kFar);
    Assembler::j_Label_ptr(assm as *mut Assembler, not_equal, trap, Label::kFar);
}

#[inline]
pub unsafe fn EmitSatTruncateFloatToInt_i32_f64(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = kScratchDoubleReg;
    let converted_back = kScratchDoubleReg2;
    let zero_reg = kScratchDoubleReg;
    // f64
    SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        kRoundToZero,
    );
    ConvertFloatToIntAndBack_i32_f64(assm, dst, rounded, converted_back);
    // f64
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
        assm as *mut SharedMacroAssemblerBase,
        converted_back,
        rounded,
    );
    // Return 0 if PF is 0 (one of the operands was NaN)
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_odd, &raw mut not_nan, Label::kFar);
    Assembler::xorl_Register_Register(assm as *mut Assembler, dst, dst);
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    // If rounding is as expected, return result
    Assembler::j_Label_ptr(assm as *mut Assembler, equal, &raw mut done, Label::kFar);
    Assembler::xorpd_XMMRegister(assm as *mut Assembler, zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f64
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    Assembler::j_Label_ptr(assm as *mut Assembler, above, &raw mut src_positive, Label::kFar);
    // i32
    Assembler::movl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(i32::MIN));
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut src_positive);
    // i32
    Assembler::movl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(i32::MAX));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn EmitSatTruncateFloatToInt_i32_f32(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = kScratchDoubleReg;
    let converted_back = kScratchDoubleReg2;
    let zero_reg = kScratchDoubleReg;
    // f32
    SharedMacroAssemblerBase::Roundss_XMMRegister_24df(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        kRoundToZero,
    );
    ConvertFloatToIntAndBack_i32_f32(assm, dst, rounded, converted_back);
    // f32
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_XMMRegister(
        assm as *mut SharedMacroAssemblerBase,
        converted_back,
        rounded,
    );
    // Return 0 if PF is 0 (one of the operands was NaN)
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_odd, &raw mut not_nan, Label::kFar);
    Assembler::xorl_Register_Register(assm as *mut Assembler, dst, dst);
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    // If rounding is as expected, return result
    Assembler::j_Label_ptr(assm as *mut Assembler, equal, &raw mut done, Label::kFar);
    Assembler::xorpd_XMMRegister(assm as *mut Assembler, zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f32
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    Assembler::j_Label_ptr(assm as *mut Assembler, above, &raw mut src_positive, Label::kFar);
    // i32
    Assembler::movl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(i32::MIN));
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut src_positive);
    // i32
    Assembler::movl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(i32::MAX));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn EmitSatTruncateFloatToInt_isize_f64(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = kScratchDoubleReg;
    let converted_back = kScratchDoubleReg2;
    let zero_reg = kScratchDoubleReg;
    // f64
    SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        kRoundToZero,
    );
    ConvertFloatToIntAndBack_isize_f64(assm, dst, rounded, converted_back);
    // f64
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
        assm as *mut SharedMacroAssemblerBase,
        converted_back,
        rounded,
    );
    // Return 0 if PF is 0 (one of the operands was NaN)
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_odd, &raw mut not_nan, Label::kFar);
    Assembler::xorl_Register_Register(assm as *mut Assembler, dst, dst);
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    // If rounding is as expected, return result
    Assembler::j_Label_ptr(assm as *mut Assembler, equal, &raw mut done, Label::kFar);
    Assembler::xorpd_XMMRegister(assm as *mut Assembler, zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f64
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    Assembler::j_Label_ptr(assm as *mut Assembler, above, &raw mut src_positive, Label::kFar);
    // i64s
    Assembler::movq_Register_Immediate64(assm as *mut Assembler, dst, Immediate64::new(isize::MIN));
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut src_positive);
    // i64s
    Assembler::movq_Register_Immediate64(assm as *mut Assembler, dst, Immediate64::new(isize::MAX));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn EmitSatTruncateFloatToInt_isize_f32(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = kScratchDoubleReg;
    let converted_back = kScratchDoubleReg2;
    let zero_reg = kScratchDoubleReg;
    // f32
    SharedMacroAssemblerBase::Roundss_XMMRegister_24df(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        kRoundToZero,
    );
    ConvertFloatToIntAndBack_isize_f32(assm, dst, rounded, converted_back);
    // f32
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_XMMRegister(
        assm as *mut SharedMacroAssemblerBase,
        converted_back,
        rounded,
    );
    // Return 0 if PF is 0 (one of the operands was NaN)
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_odd, &raw mut not_nan, Label::kFar);
    Assembler::xorl_Register_Register(assm as *mut Assembler, dst, dst);
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    // If rounding is as expected, return result
    Assembler::j_Label_ptr(assm as *mut Assembler, equal, &raw mut done, Label::kFar);
    Assembler::xorpd_XMMRegister(assm as *mut Assembler, zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f32
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    Assembler::j_Label_ptr(assm as *mut Assembler, above, &raw mut src_positive, Label::kFar);
    // i64s
    Assembler::movq_Register_Immediate64(assm as *mut Assembler, dst, Immediate64::new(isize::MIN));
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut src_positive);
    // i64s
    Assembler::movq_Register_Immediate64(assm as *mut Assembler, dst, Immediate64::new(isize::MAX));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn EmitSatTruncateFloatToInt_u32_f64(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = kScratchDoubleReg;
    let converted_back = kScratchDoubleReg2;
    let zero_reg = kScratchDoubleReg;
    // f64
    SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        kRoundToZero,
    );
    ConvertFloatToIntAndBack_u32_f64(assm, dst, rounded, converted_back);
    // f64
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
        assm as *mut SharedMacroAssemblerBase,
        converted_back,
        rounded,
    );
    // Return 0 if PF is 0 (one of the operands was NaN)
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_odd, &raw mut not_nan, Label::kFar);
    Assembler::xorl_Register_Register(assm as *mut Assembler, dst, dst);
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    // If rounding is as expected, return result
    Assembler::j_Label_ptr(assm as *mut Assembler, equal, &raw mut done, Label::kFar);
    Assembler::xorpd_XMMRegister(assm as *mut Assembler, zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f64
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    Assembler::j_Label_ptr(assm as *mut Assembler, above, &raw mut src_positive, Label::kFar);
    // i32
    Assembler::movl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(u32::MIN as i32));
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut src_positive);
    // i32
    Assembler::movl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(u32::MAX as i32));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn EmitSatTruncateFloatToInt_u32_f32(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut not_nan = Label::new();
    let mut src_positive = Label::new();
    let rounded = kScratchDoubleReg;
    let converted_back = kScratchDoubleReg2;
    let zero_reg = kScratchDoubleReg;
    // f32
    SharedMacroAssemblerBase::Roundss_XMMRegister_24df(
        assm as *mut SharedMacroAssemblerBase,
        rounded,
        src,
        kRoundToZero,
    );
    ConvertFloatToIntAndBack_u32_f32(assm, dst, rounded, converted_back);
    // f32
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_XMMRegister(
        assm as *mut SharedMacroAssemblerBase,
        converted_back,
        rounded,
    );
    // Return 0 if PF is 0 (one of the operands was NaN)
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_odd, &raw mut not_nan, Label::kFar);
    Assembler::xorl_Register_Register(assm as *mut Assembler, dst, dst);
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    // If rounding is as expected, return result
    Assembler::j_Label_ptr(assm as *mut Assembler, equal, &raw mut done, Label::kFar);
    Assembler::xorpd_XMMRegister(assm as *mut Assembler, zero_reg, zero_reg);
    // if out-of-bounds, check if src is positive
    // f32
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    Assembler::j_Label_ptr(assm as *mut Assembler, above, &raw mut src_positive, Label::kFar);
    // i32
    Assembler::movl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(u32::MIN as i32));
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut src_positive);
    // i32
    Assembler::movl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(u32::MAX as i32));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn EmitSatTruncateFloatToUInt64_f64(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut neg_or_nan = Label::new();
    let mut overflow = Label::new();
    let zero_reg = kScratchDoubleReg;
    Assembler::xorpd_XMMRegister(assm as *mut Assembler, zero_reg, zero_reg);
    // f64
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    // Check if NaN
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_even, &raw mut neg_or_nan, Label::kFar);
    Assembler::j_Label_ptr(assm as *mut Assembler, below, &raw mut neg_or_nan, Label::kFar);
    // f64
    MacroAssembler::Cvttsd2uiq_XMMRegister(assm as *mut MacroAssembler, dst, src, &raw mut overflow);
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut neg_or_nan);
    Assembler::movq_Register_XMMRegister(assm as *mut Assembler, dst, zero_reg);
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut overflow);
    Assembler::movq_Register_Immediate64(assm as *mut Assembler, dst, Immediate64::new(usize::MAX as isize));
    Assembler::bind(assm as *mut Assembler, &raw mut done);
}

#[inline]
pub unsafe fn EmitSatTruncateFloatToUInt64_f32(assm: *mut LiftoffAssembler, dst: Register, src: XMMRegister) {
    if !CpuFeatures::IsSupported(SSE4_1) {
        LiftoffAssembler::bailout(assm, kMissingCPUFeature, c"no SSE4.1".as_ptr());
        return;
    }
    let mut done = Label::new();
    let mut neg_or_nan = Label::new();
    let mut overflow = Label::new();
    let zero_reg = kScratchDoubleReg;
    Assembler::xorpd_XMMRegister(assm as *mut Assembler, zero_reg, zero_reg);
    // f32
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, src, zero_reg);
    // Check if NaN
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_even, &raw mut neg_or_nan, Label::kFar);
    Assembler::j_Label_ptr(assm as *mut Assembler, below, &raw mut neg_or_nan, Label::kFar);
    // f32
    MacroAssembler::Cvttss2uiq_XMMRegister(assm as *mut MacroAssembler, dst, src, &raw mut overflow);
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut neg_or_nan);
    Assembler::movq_Register_XMMRegister(assm as *mut Assembler, dst, zero_reg);
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(assm as *mut Assembler, &raw mut overflow);
    Assembler::movq_Register_Immediate64(assm as *mut Assembler, dst, Immediate64::new(usize::MAX as isize));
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
            kExprI32ConvertI64 => {
                Assembler::movl_Register_Register(this as *mut Assembler, dst.gp(), src.gp());
            }
            kExprI32SConvertF32 => {
                EmitTruncateFloatToInt_i32_f32(this, dst.gp(), src.fp(), trap);
            }
            kExprI32UConvertF32 => {
                EmitTruncateFloatToInt_u32_f32(this, dst.gp(), src.fp(), trap);
            }
            kExprI32SConvertF64 => {
                EmitTruncateFloatToInt_i32_f64(this, dst.gp(), src.fp(), trap);
            }
            kExprI32UConvertF64 => {
                EmitTruncateFloatToInt_u32_f64(this, dst.gp(), src.fp(), trap);
            }
            kExprI32SConvertSatF32 => {
                EmitSatTruncateFloatToInt_i32_f32(this, dst.gp(), src.fp());
            }
            kExprI32UConvertSatF32 => {
                EmitSatTruncateFloatToInt_u32_f32(this, dst.gp(), src.fp());
            }
            kExprI32SConvertSatF64 => {
                EmitSatTruncateFloatToInt_i32_f64(this, dst.gp(), src.fp());
            }
            kExprI32UConvertSatF64 => {
                EmitSatTruncateFloatToInt_u32_f64(this, dst.gp(), src.fp());
            }
            kExprI32ReinterpretF32 => {
                SharedMacroAssemblerBase::Movd_Register_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    dst.gp(),
                    src.fp(),
                );
            }
            kExprI64SConvertI32 => {
                Assembler::movsxlq_Register(this as *mut Assembler, dst.gp(), src.gp());
            }
            kExprI64SConvertF32 => {
                EmitTruncateFloatToInt_isize_f32(this, dst.gp(), src.fp(), trap);
            }
            kExprI64UConvertF32 => {
                if !CpuFeatures::IsSupported(SSE4_1) {
                    return false;
                }
                MacroAssembler::Cvttss2uiq_XMMRegister(this as *mut MacroAssembler, dst.gp(), src.fp(), trap);
            }
            kExprI64SConvertF64 => {
                EmitTruncateFloatToInt_isize_f64(this, dst.gp(), src.fp(), trap);
            }
            kExprI64UConvertF64 => {
                if !CpuFeatures::IsSupported(SSE4_1) {
                    return false;
                }
                MacroAssembler::Cvttsd2uiq_XMMRegister(this as *mut MacroAssembler, dst.gp(), src.fp(), trap);
            }
            kExprI64SConvertSatF32 => {
                EmitSatTruncateFloatToInt_isize_f32(this, dst.gp(), src.fp());
            }
            kExprI64UConvertSatF32 => {
                EmitSatTruncateFloatToUInt64_f32(this, dst.gp(), src.fp());
            }
            kExprI64SConvertSatF64 => {
                EmitSatTruncateFloatToInt_isize_f64(this, dst.gp(), src.fp());
            }
            kExprI64UConvertSatF64 => {
                EmitSatTruncateFloatToUInt64_f64(this, dst.gp(), src.fp());
            }
            kExprI64UConvertI32 => {
                Self::emit_u32_to_uintptr(this, dst.gp(), src.gp());
            }
            kExprI64ReinterpretF64 => {
                MacroAssembler::Movq(this as *mut MacroAssembler, dst.gp(), src.fp());
            }
            kExprF32SConvertI32 => {
                MacroAssembler::Cvtlsi2ss_Register(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            kExprF32UConvertI32 => {
                Assembler::movl_Register_Register(this as *mut Assembler, kScratchRegister, src.gp());
                MacroAssembler::Cvtqsi2ss_Register(this as *mut MacroAssembler, dst.fp(), kScratchRegister);
            }
            kExprF32SConvertI64 => {
                MacroAssembler::Cvtqsi2ss_Register(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            kExprF32UConvertI64 => {
                MacroAssembler::Cvtqui2ss_Register(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            kExprF32ConvertF64 => {
                MacroAssembler::Cvtsd2ss_XMMRegister(this as *mut MacroAssembler, dst.fp(), src.fp());
            }
            kExprF32ReinterpretI32 => {
                SharedMacroAssemblerBase::Movd_XMMRegister_Register(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src.gp(),
                );
            }
            kExprF64SConvertI32 => {
                MacroAssembler::Cvtlsi2sd_Register(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            kExprF64UConvertI32 => {
                Assembler::movl_Register_Register(this as *mut Assembler, kScratchRegister, src.gp());
                MacroAssembler::Cvtqsi2sd_Register(this as *mut MacroAssembler, dst.fp(), kScratchRegister);
            }
            kExprF64SConvertI64 => {
                MacroAssembler::Cvtqsi2sd_Register(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            kExprF64UConvertI64 => {
                MacroAssembler::Cvtqui2sd_Register(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            kExprF64ConvertF32 => {
                MacroAssembler::Cvtss2sd_XMMRegister(this as *mut MacroAssembler, dst.fp(), src.fp());
            }
            kExprF64ReinterpretI64 => {
                MacroAssembler::Movq_XMMRegister(this as *mut MacroAssembler, dst.fp(), src.gp());
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        true
    }

    #[inline]
    pub unsafe fn emit_i32_signextend_i8(this: *mut Self, dst: Register, src: Register) {
        Assembler::movsxbl_Register(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn emit_i32_signextend_i16(this: *mut Self, dst: Register, src: Register) {
        Assembler::movsxwl_Register(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn emit_i64_signextend_i8(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        Assembler::movsxbq_Register(this as *mut Assembler, dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_signextend_i16(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        Assembler::movsxwq_Register(this as *mut Assembler, dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i64_signextend_i32(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        Assembler::movsxlq_Register(this as *mut Assembler, dst.gp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_jump(this: *mut Self, label: *mut Label) {
        Assembler::jmp_Label_ptr(this as *mut Assembler, label, Label::kFar);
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
        if rhs.base.op_ne(no_reg.base) {
            match kind {
                kI32 => {
                    Assembler::cmpl_Register_Register(this as *mut Assembler, lhs, rhs);
                }
                kRef | kRefNull => {
                    // It's enough to do a 32-bit comparison. This is also necessary for
                    // null checks which only compare against a 32 bit value, not a full
                    // pointer.
                    Assembler::cmpl_Register_Register(this as *mut Assembler, lhs, rhs);
                }
                kI64 => {
                    Assembler::cmpq_Register_Register(this as *mut Assembler, lhs, rhs);
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        } else {
            Assembler::testl_Register_Register(this as *mut Assembler, lhs, lhs);
        }
        Assembler::j_Label_ptr(this as *mut Assembler, cond, label, Label::kFar);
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
        MacroAssembler::Cmp(this as *mut MacroAssembler, lhs, imm);
        Assembler::j_Label_ptr(this as *mut Assembler, cond, label, Label::kFar);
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
        MacroAssembler::Cmpq(this as *mut MacroAssembler, lhs, imm);
        Assembler::j_Label_ptr(this as *mut Assembler, cond, label, Label::kFar);
    }

    /// Set {dst} to 1 if condition holds, 0 otherwise.
    #[inline]
    pub unsafe fn emit_i32_eqz(this: *mut Self, dst: Register, src: Register) {
        Assembler::testl_Register_Register(this as *mut Assembler, src, src);
        if UseApxSetzucc() {
            Assembler::setzucc(this as *mut Assembler, equal, dst);
        } else {
            Assembler::setcc(this as *mut Assembler, equal, dst);
            Assembler::movzxbl_Register_Register(this as *mut Assembler, dst, dst);
        }
    }

    #[inline]
    pub unsafe fn emit_i32_set_cond(this: *mut Self, cond: Condition, dst: Register, lhs: Register, rhs: Register) {
        Assembler::cmpl_Register_Register(this as *mut Assembler, lhs, rhs);
        if UseApxSetzucc() {
            Assembler::setzucc(this as *mut Assembler, cond, dst);
        } else {
            Assembler::setcc(this as *mut Assembler, cond, dst);
            Assembler::movzxbl_Register_Register(this as *mut Assembler, dst, dst);
        }
    }

    #[inline]
    pub unsafe fn emit_i64_eqz(this: *mut Self, dst: Register, src: LiftoffRegister) {
        Assembler::testq_Register_Register(this as *mut Assembler, src.gp(), src.gp());
        if UseApxSetzucc() {
            Assembler::setzucc(this as *mut Assembler, equal, dst);
        } else {
            Assembler::setcc(this as *mut Assembler, equal, dst);
            Assembler::movzxbl_Register_Register(this as *mut Assembler, dst, dst);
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
        Assembler::cmpq_Register_Register(this as *mut Assembler, lhs.gp(), rhs.gp());
        if UseApxSetzucc() {
            Assembler::setzucc(this as *mut Assembler, cond, dst);
        } else {
            Assembler::setcc(this as *mut Assembler, cond, dst);
            Assembler::movzxbl_Register_Register(this as *mut Assembler, dst, dst);
        }
    }
}

pub unsafe fn EmitFloatSetCond_Ucomisd_XMMRegister_XMMRegister(
    assm: *mut LiftoffAssembler,
    cond: Condition,
    dst: Register,
    lhs: XMMRegister,
    rhs: XMMRegister,
) {
    let mut cont = Label::new();
    let mut not_nan = Label::new();
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, lhs, rhs);
    // If PF is one, one of the operands was NaN. This needs special handling.
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_odd, &raw mut not_nan, Label::kNear);
    // Return 1 for f32.ne, 0 for all other cases.
    if cond == not_equal {
        Assembler::movl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(1));
    } else {
        Assembler::xorl_Register_Register(assm as *mut Assembler, dst, dst);
    }
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut cont, Label::kNear);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    if UseApxSetzucc() {
        Assembler::setzucc(assm as *mut Assembler, cond, dst);
    } else {
        Assembler::setcc(assm as *mut Assembler, cond, dst);
        Assembler::movzxbl_Register_Register(assm as *mut Assembler, dst, dst);
    }
    Assembler::bind(assm as *mut Assembler, &raw mut cont);
}

pub unsafe fn EmitFloatSetCond_Ucomiss_XMMRegister_XMMRegister(
    assm: *mut LiftoffAssembler,
    cond: Condition,
    dst: Register,
    lhs: XMMRegister,
    rhs: XMMRegister,
) {
    let mut cont = Label::new();
    let mut not_nan = Label::new();
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, lhs, rhs);
    // If PF is one, one of the operands was NaN. This needs special handling.
    Assembler::j_Label_ptr(assm as *mut Assembler, parity_odd, &raw mut not_nan, Label::kNear);
    // Return 1 for f32.ne, 0 for all other cases.
    if cond == not_equal {
        Assembler::movl_Register_Immediate(assm as *mut Assembler, dst, Immediate::new(1));
    } else {
        Assembler::xorl_Register_Register(assm as *mut Assembler, dst, dst);
    }
    Assembler::jmp_Label_ptr(assm as *mut Assembler, &raw mut cont, Label::kNear);
    Assembler::bind(assm as *mut Assembler, &raw mut not_nan);
    if UseApxSetzucc() {
        Assembler::setzucc(assm as *mut Assembler, cond, dst);
    } else {
        Assembler::setcc(assm as *mut Assembler, cond, dst);
        Assembler::movzxbl_Register_Register(assm as *mut Assembler, dst, dst);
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
        EmitFloatSetCond_Ucomiss_XMMRegister_XMMRegister(this, cond, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_f64_set_cond(
        this: *mut Self,
        cond: Condition,
        dst: Register,
        lhs: XMMRegister,
        rhs: XMMRegister,
    ) {
        EmitFloatSetCond_Ucomisd_XMMRegister_XMMRegister(this, cond, dst, lhs, rhs);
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
        if kind != kI32 && kind != kI64 {
            return false;
        }
        Assembler::testl_Register_Register(this as *mut Assembler, condition, condition);
        if UseApxCmovcc() {
            if kind == kI32 {
                Assembler::cfcmovl_Register_Register(
                    this as *mut Assembler,
                    not_zero,
                    dst.gp(),
                    false_value.gp(),
                    true_value.gp(),
                );
            } else {
                Assembler::cfcmovq_Register_Register(
                    this as *mut Assembler,
                    not_zero,
                    dst.gp(),
                    false_value.gp(),
                    true_value.gp(),
                );
            }
        } else if kind == kI32 {
            if dst.op_eq(false_value) {
                Assembler::cmovl_Register(this as *mut Assembler, not_zero, dst.gp(), true_value.gp());
            } else {
                if !dst.op_eq(true_value) {
                    Assembler::movl_Register_Register(this as *mut Assembler, dst.gp(), true_value.gp());
                }
                Assembler::cmovl_Register(this as *mut Assembler, zero, dst.gp(), false_value.gp());
            }
        } else if dst.op_eq(false_value) {
            Assembler::cmovq_Register(this as *mut Assembler, not_zero, dst.gp(), true_value.gp());
        } else {
            if !dst.op_eq(true_value) {
                Assembler::movq_Register_Register(this as *mut Assembler, dst.gp(), true_value.gp());
            }
            Assembler::cmovq_Register(this as *mut Assembler, zero, dst.gp(), false_value.gp());
        }
        true
    }

    #[inline]
    pub unsafe fn emit_smi_check(
        this: *mut Self,
        obj: Register,
        target: *mut Label,
        mode: LiftoffAssembler_SmiCheckMode,
        frozen: FreezeCacheState,
    ) {
        Assembler::testb_Register_Immediate(this as *mut Assembler, obj, Immediate::new(kSmiTagMask as i32));
        let condition: Condition = if mode == Self::kJumpOnSmi { zero } else { not_zero };
        Assembler::j_Label_ptr(this as *mut Assembler, condition, target, Label::kFar);
    }
}

// TODO(fanchenk): Distinguish mov* if data bypass delay matter.

pub unsafe fn EmitSimdCommutativeBinOp_vaddpd_addpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vaddpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::addpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::addpd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vcmpeqpd_cmpeqpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vcmpeqpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::cmpeqpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpeqpd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vcmpeqps_cmpeqps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vcmpeqps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::cmpeqps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpeqps_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vcmpneqpd_cmpneqpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vcmpneqpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::cmpneqpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpneqpd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vcmpneqps_cmpneqps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vcmpneqps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::cmpneqps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpneqps_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vmulpd_mulpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vmulpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::mulpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::mulpd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vmulps_mulps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vmulps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::mulps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::mulps_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpaddb_paddb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpaddb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::paddb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpaddd_paddd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpaddd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::paddd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpaddq_paddq(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpaddq_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::paddq_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddq_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpaddsb_paddsb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpaddsb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::paddsb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddsb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpaddsw_paddsw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpaddsw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::paddsw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddsw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpaddusb_paddusb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpaddusb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::paddusb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddusb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpaddusw_paddusw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpaddusw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::paddusw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddusw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpaddw_paddw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpaddw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::paddw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::paddw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpand_pand(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpand_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pand_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pand_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpavgb_pavgb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpavgb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pavgb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pavgb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpavgw_pavgw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpavgw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pavgw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pavgw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpcmpeqb_pcmpeqb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpcmpeqb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pcmpeqb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpeqb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpcmpeqd_pcmpeqd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpcmpeqd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pcmpeqd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpeqd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpcmpeqq_pcmpeqq(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpcmpeqq_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pcmpeqq_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpeqq_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpcmpeqw_pcmpeqw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpcmpeqw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pcmpeqw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpeqw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpmaddwd_pmaddwd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpmaddwd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pmaddwd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaddwd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpmaxsb_pmaxsb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpmaxsb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pmaxsb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaxsb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpmaxsd_pmaxsd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpmaxsd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pmaxsd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaxsd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpmaxsw_pmaxsw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpmaxsw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pmaxsw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaxsw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpmaxub_pmaxub(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpmaxub_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pmaxub_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaxub_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpmaxud_pmaxud(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpmaxud_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pmaxud_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaxud_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpmaxuw_pmaxuw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpmaxuw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pmaxuw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmaxuw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpminsb_pminsb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpminsb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pminsb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pminsb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpminsd_pminsd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpminsd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pminsd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pminsd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpminsw_pminsw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpminsw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pminsw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pminsw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpminub_pminub(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpminub_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pminub_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pminub_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpminud_pminud(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpminud_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pminud_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pminud_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpminuw_pminuw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpminuw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pminuw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pminuw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpmulhrsw_pmulhrsw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpmulhrsw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pmulhrsw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmulhrsw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpmulld_pmulld(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpmulld_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pmulld_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmulld_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpmullw_pmullw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpmullw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pmullw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pmullw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpor_por(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpor_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::por_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::por_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdCommutativeBinOp_vpxor_pxor(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpxor_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::pxor_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pxor_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vaddps_addps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vaddps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::addps_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::addps_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vandnps_andnps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vandnps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::andnps_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::andnps_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vcmplepd_cmplepd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vcmplepd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::cmplepd_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmplepd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vcmpleps_cmpleps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vcmpleps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::cmpleps_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpleps_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vcmpltpd_cmpltpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vcmpltpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::cmpltpd_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpltpd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vcmpltps_cmpltps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vcmpltps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::cmpltps_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::cmpltps_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vdivpd_divpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vdivpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::divpd_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::divpd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vdivps_divps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vdivps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::divps_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::divps_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vmaxpd_maxpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vmaxpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::maxpd_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::maxpd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vmaxps_maxps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vmaxps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::maxps_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::maxps_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vminpd_minpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vminpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::minpd_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::minpd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vminps_minps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vminps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::minps_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::minps_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpackssdw_packssdw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpackssdw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::packssdw_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::packssdw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpacksswb_packsswb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpacksswb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::packsswb_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::packsswb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpackusdw_packusdw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpackusdw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::packusdw_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::packusdw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpackuswb_packuswb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpackuswb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::packuswb_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::packuswb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpcmpgtb_pcmpgtb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpcmpgtb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::pcmpgtb_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpgtb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpcmpgtd_pcmpgtd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpcmpgtd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::pcmpgtd_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpgtd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpcmpgtw_pcmpgtw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpcmpgtw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::pcmpgtw_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::pcmpgtw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpsubb_psubb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsubb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubb_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpsubd_psubd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsubd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubd_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpsubq_psubq(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsubq_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubq_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubq_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpsubsb_psubsb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsubsb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubsb_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubsb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpsubsw_psubsw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsubsw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubsw_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubsw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpsubusb_psubusb(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsubusb_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubusb_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubusb_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpsubusw_psubusw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsubusw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubusw_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubusw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vpsubw_psubw(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsubw_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::psubw_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::psubw_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vsubpd_subpd(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vsubpd_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::subpd_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::subpd_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdNonCommutativeBinOp_vsubps_subps(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vsubps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
        return;
    }
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    if dst.fp().base.op_eq(rhs.fp().base) {
        Assembler::movaps_XMMRegister(assm as *mut Assembler, kScratchDoubleReg, rhs.fp());
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        Assembler::subps_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(lhs.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), lhs.fp());
        }
        Assembler::subps_XMMRegister(assm as *mut Assembler, dst.fp(), rhs.fp());
    }
}

pub unsafe fn EmitSimdShiftOp_vpslld_pslld_5(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 5) - 1;
    Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, count.gp());
    Assembler::andq_Register_Immediate(assm as *mut Assembler, kScratchRegister, Immediate::new(mask));
    MacroAssembler::Movq_XMMRegister(assm as *mut MacroAssembler, kScratchDoubleReg, kScratchRegister);
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpslld_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::pslld_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    }
}

pub unsafe fn EmitSimdShiftOp_vpsllq_psllq_6(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 6) - 1;
    Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, count.gp());
    Assembler::andq_Register_Immediate(assm as *mut Assembler, kScratchRegister, Immediate::new(mask));
    MacroAssembler::Movq_XMMRegister(assm as *mut MacroAssembler, kScratchDoubleReg, kScratchRegister);
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsllq_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psllq_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    }
}

pub unsafe fn EmitSimdShiftOp_vpsllw_psllw_4(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 4) - 1;
    Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, count.gp());
    Assembler::andq_Register_Immediate(assm as *mut Assembler, kScratchRegister, Immediate::new(mask));
    MacroAssembler::Movq_XMMRegister(assm as *mut MacroAssembler, kScratchDoubleReg, kScratchRegister);
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsllw_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psllw_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    }
}

pub unsafe fn EmitSimdShiftOp_vpsrad_psrad_5(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 5) - 1;
    Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, count.gp());
    Assembler::andq_Register_Immediate(assm as *mut Assembler, kScratchRegister, Immediate::new(mask));
    MacroAssembler::Movq_XMMRegister(assm as *mut MacroAssembler, kScratchDoubleReg, kScratchRegister);
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsrad_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrad_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    }
}

pub unsafe fn EmitSimdShiftOp_vpsraw_psraw_4(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 4) - 1;
    Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, count.gp());
    Assembler::andq_Register_Immediate(assm as *mut Assembler, kScratchRegister, Immediate::new(mask));
    MacroAssembler::Movq_XMMRegister(assm as *mut MacroAssembler, kScratchDoubleReg, kScratchRegister);
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsraw_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psraw_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    }
}

pub unsafe fn EmitSimdShiftOp_vpsrld_psrld_5(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 5) - 1;
    Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, count.gp());
    Assembler::andq_Register_Immediate(assm as *mut Assembler, kScratchRegister, Immediate::new(mask));
    MacroAssembler::Movq_XMMRegister(assm as *mut MacroAssembler, kScratchDoubleReg, kScratchRegister);
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsrld_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrld_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    }
}

pub unsafe fn EmitSimdShiftOp_vpsrlq_psrlq_6(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 6) - 1;
    Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, count.gp());
    Assembler::andq_Register_Immediate(assm as *mut Assembler, kScratchRegister, Immediate::new(mask));
    MacroAssembler::Movq_XMMRegister(assm as *mut MacroAssembler, kScratchDoubleReg, kScratchRegister);
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsrlq_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrlq_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    }
}

pub unsafe fn EmitSimdShiftOp_vpsrlw_psrlw_4(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: LiftoffRegister,
) {
    let mask: i32 = (1 << 4) - 1;
    Assembler::movq_Register_Register(assm as *mut Assembler, kScratchRegister, count.gp());
    Assembler::andq_Register_Immediate(assm as *mut Assembler, kScratchRegister, Immediate::new(mask));
    MacroAssembler::Movq_XMMRegister(assm as *mut MacroAssembler, kScratchDoubleReg, kScratchRegister);
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsrlw_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp(), kScratchDoubleReg);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrlw_XMMRegister(assm as *mut Assembler, dst.fp(), kScratchDoubleReg);
    }
}

pub unsafe fn EmitSimdShiftOpImm_vpslld_pslld_5(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 5) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpslld(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::pslld(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn EmitSimdShiftOpImm_vpsllq_psllq_6(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 6) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsllq(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psllq(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn EmitSimdShiftOpImm_vpsllw_psllw_4(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 4) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsllw(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psllw(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn EmitSimdShiftOpImm_vpsrad_psrad_5(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 5) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsrad(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrad(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn EmitSimdShiftOpImm_vpsraw_psraw_4(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 4) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsraw(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psraw(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn EmitSimdShiftOpImm_vpsrld_psrld_5(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 5) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsrld(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrld(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn EmitSimdShiftOpImm_vpsrlq_psrlq_6(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 6) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsrlq(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrlq(assm as *mut Assembler, dst.fp(), shift);
    }
}

pub unsafe fn EmitSimdShiftOpImm_vpsrlw_psrlw_4(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    operand: LiftoffRegister,
    count: i32,
) {
    let mask: i32 = (1 << 4) - 1;
    let shift = (count & mask) as u8;
    if CpuFeatures::IsSupported(AVX) {
        Assembler::vpsrlw(assm as *mut Assembler, dst.fp(), operand.fp(), shift);
    } else {
        if dst.fp().base.op_ne(operand.fp().base) {
            Assembler::movaps_XMMRegister(assm as *mut Assembler, dst.fp(), operand.fp());
        }
        Assembler::psrlw(assm as *mut Assembler, dst.fp(), shift);
    }
}

#[inline]
pub unsafe fn EmitAnyTrue(assm: *mut LiftoffAssembler, dst: LiftoffRegister, src: LiftoffRegister) {
    if UseApxSetzucc() {
        SharedMacroAssemblerBase::Ptest_XMMRegister_XMMRegister(
            assm as *mut SharedMacroAssemblerBase,
            src.fp(),
            src.fp(),
        );
        Assembler::setzucc(assm as *mut Assembler, not_equal, dst.gp());
    } else {
        Assembler::xorq_Register_Register(assm as *mut Assembler, dst.gp(), dst.gp());
        SharedMacroAssemblerBase::Ptest_XMMRegister_XMMRegister(
            assm as *mut SharedMacroAssemblerBase,
            src.fp(),
            src.fp(),
        );
        Assembler::setcc(assm as *mut Assembler, not_equal, dst.gp());
    }
}

#[inline]
pub unsafe fn EmitAllTrue_Pcmpeqb_XMMRegister_XMMRegister(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    src: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    let tmp = kScratchDoubleReg;
    if UseApxSetzucc() {
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::Pcmpeqb_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::Ptest_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setzucc(assm as *mut Assembler, equal, dst.gp());
    } else {
        Assembler::xorq_Register_Register(assm as *mut Assembler, dst.gp(), dst.gp());
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::Pcmpeqb_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::Ptest_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setcc(assm as *mut Assembler, equal, dst.gp());
    }
}

#[inline]
pub unsafe fn EmitAllTrue_Pcmpeqd_XMMRegister_XMMRegister(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    src: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    let tmp = kScratchDoubleReg;
    if UseApxSetzucc() {
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::Ptest_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setzucc(assm as *mut Assembler, equal, dst.gp());
    } else {
        Assembler::xorq_Register_Register(assm as *mut Assembler, dst.gp(), dst.gp());
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::Ptest_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setcc(assm as *mut Assembler, equal, dst.gp());
    }
}

#[inline]
pub unsafe fn EmitAllTrue_Pcmpeqq_XMMRegister_XMMRegister(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    src: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    let tmp = kScratchDoubleReg;
    if UseApxSetzucc() {
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::Pcmpeqq_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::Ptest_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setzucc(assm as *mut Assembler, equal, dst.gp());
    } else {
        Assembler::xorq_Register_Register(assm as *mut Assembler, dst.gp(), dst.gp());
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::Pcmpeqq_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::Ptest_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setcc(assm as *mut Assembler, equal, dst.gp());
    }
}

#[inline]
pub unsafe fn EmitAllTrue_Pcmpeqw_XMMRegister_XMMRegister(
    mut assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    src: LiftoffRegister,
    mut feature: __Cr_optional_15d95<u32>,
) {
    let mut sse_scope =
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::__Cr_new_5e35f();
    let _sse_scope = rt::guard(&raw mut sse_scope);
    if feature.base.base.base.base.base.__Cr_has_value_const_bef97() {
        __Cr_optional_695cf::<CpuFeatureScope, __optional_move_base_CpuFeatureScope_0>::emplace_b0c8(
            &raw mut sse_scope,
            &raw mut assm,
            __Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut feature),
        );
    }
    let tmp = kScratchDoubleReg;
    if UseApxSetzucc() {
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::Pcmpeqw_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::Ptest_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setzucc(assm as *mut Assembler, equal, dst.gp());
    } else {
        Assembler::xorq_Register_Register(assm as *mut Assembler, dst.gp(), dst.gp());
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        SharedMacroAssemblerBase::Pcmpeqw_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, src.fp());
        SharedMacroAssemblerBase::Ptest_XMMRegister_XMMRegister(assm as *mut SharedMacroAssemblerBase, tmp, tmp);
        Assembler::setcc(assm as *mut Assembler, equal, dst.gp());
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn LoadTransform(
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
        let src_op = GetMemOp(this, src_addr, offset_reg, offset_imm, times_1);
        *trapping_load_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        let memtype = type_.mem_type();
        if transform == load_transformation_kind::kExtend {
            if memtype.op_eq(MachineType::Int8()) {
                SharedMacroAssemblerBase::Pmovsxbw_XMMRegister_Operand(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            } else if memtype.op_eq(MachineType::Uint8()) {
                SharedMacroAssemblerBase::Pmovzxbw_XMMRegister_Operand(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            } else if memtype.op_eq(MachineType::Int16()) {
                SharedMacroAssemblerBase::Pmovsxwd_XMMRegister_Operand(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            } else if memtype.op_eq(MachineType::Uint16()) {
                SharedMacroAssemblerBase::Pmovzxwd_XMMRegister_Operand(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            } else if memtype.op_eq(MachineType::Int32()) {
                SharedMacroAssemblerBase::Pmovsxdq_XMMRegister_Operand(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            } else if memtype.op_eq(MachineType::Uint32()) {
                SharedMacroAssemblerBase::Pmovzxdq_XMMRegister_Operand(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            }
        } else if transform == load_transformation_kind::kZeroExtend {
            if memtype.op_eq(MachineType::Int32()) {
                SharedMacroAssemblerBase::Movss_XMMRegister_Operand(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            } else {
                SharedMacroAssemblerBase::Movsd_XMMRegister_Operand(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    src_op,
                );
            }
        } else if memtype.op_eq(MachineType::Int8()) {
            SharedMacroAssemblerBase::S128Load8Splat(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src_op,
                kScratchDoubleReg,
            );
        } else if memtype.op_eq(MachineType::Int16()) {
            SharedMacroAssemblerBase::S128Load16Splat(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src_op,
                kScratchDoubleReg,
            );
        } else if memtype.op_eq(MachineType::Int32()) {
            SharedMacroAssemblerBase::S128Load32Splat(this as *mut SharedMacroAssemblerBase, dst.fp(), src_op);
        } else if memtype.op_eq(MachineType::Int64()) {
            SharedMacroAssemblerBase::Movddup_XMMRegister_Operand(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src_op,
            );
        }
    }

    #[inline]
    pub unsafe fn LoadLane(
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
        if offset_reg.base.op_ne(no_reg.base) && !i64_offset {}
        let src_op = GetMemOp(this, addr, offset_reg, offset_imm, times_1);
        let mem_type = type_.mem_type();
        if mem_type.op_eq(MachineType::Int8()) {
            SharedMacroAssemblerBase::Pinsrb_Operand(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src.fp(),
                src_op,
                laneidx,
                trapping_load_pc,
            );
        } else if mem_type.op_eq(MachineType::Int16()) {
            SharedMacroAssemblerBase::Pinsrw_Operand(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src.fp(),
                src_op,
                laneidx,
                trapping_load_pc,
            );
        } else if mem_type.op_eq(MachineType::Int32()) {
            SharedMacroAssembler_MacroAssembler::Pinsrd_Operand_XMMRegister(
                this as *mut SharedMacroAssembler_MacroAssembler,
                dst.fp(),
                src.fp(),
                src_op,
                laneidx,
                trapping_load_pc,
            );
        } else {
            MacroAssembler::Pinsrq(this as *mut MacroAssembler, dst.fp(), src.fp(), src_op, laneidx, trapping_load_pc);
        }
    }

    #[inline]
    pub unsafe fn StoreLane(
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
        if offset.base.op_ne(no_reg.base) && !i64_offset {}
        let dst_op = GetMemOp(this, dst, offset, offset_imm, times_1);
        if !trapping_store_pc.is_null() {
            *trapping_store_pc = AssemblerBase::pc_offset(this as *const AssemblerBase) as u32;
        }
        let rep = type_.mem_rep();
        if rep == machine_representation::kWord8 {
            SharedMacroAssemblerBase::Pextrb_Operand_XMMRegister_u8(
                this as *mut SharedMacroAssemblerBase,
                dst_op,
                src.fp(),
                lane,
            );
        } else if rep == machine_representation::kWord16 {
            SharedMacroAssemblerBase::Pextrw_Operand_XMMRegister_u8(
                this as *mut SharedMacroAssemblerBase,
                dst_op,
                src.fp(),
                lane,
            );
        } else if rep == machine_representation::kWord32 {
            SharedMacroAssemblerBase::S128Store32Lane(this as *mut SharedMacroAssemblerBase, dst_op, src.fp(), lane);
        } else {
            SharedMacroAssemblerBase::S128Store64Lane(this as *mut SharedMacroAssemblerBase, dst_op, src.fp(), lane);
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
            SimdShuffle::Pack16Lanes(&raw mut imms as *mut u32, shuffle);
            MacroAssembler::Move_XMMRegister_usize_usize(
                this as *mut MacroAssembler,
                kScratchDoubleReg,
                make_uint64(imms[3], imms[2]),
                make_uint64(imms[1], imms[0]),
            );
            SharedMacroAssemblerBase::Pshufb_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                lhs.fp(),
                kScratchDoubleReg,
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
                if (lane as i32) < kSimd128Size { lane as i32 } else { 0x80i32 } as usize;
            i = i.wrapping_sub(1);
        }
        MacroAssembler::Move_XMMRegister_usize_usize(
            this as *mut MacroAssembler,
            kScratchDoubleReg2,
            mask1[1],
            mask1[0],
        );
        SharedMacroAssemblerBase::Pshufb_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            lhs.fp(),
            kScratchDoubleReg2,
        );
        let mut mask2: [usize; 2] = [0; 2];
        let mut i: i32 = 15;
        while i >= 0 {
            let lane = *shuffle.offset(i as isize);
            let j = i >> 3;
            *(&raw mut mask2 as *mut usize).offset(j as isize) <<= 8;
            *(&raw mut mask2 as *mut usize).offset(j as isize) |=
                if lane as i32 >= kSimd128Size { (lane & 0x0F) as i32 } else { 0x80i32 } as usize;
            i = i.wrapping_sub(1);
        }
        MacroAssembler::Move_XMMRegister_usize_usize(
            this as *mut MacroAssembler,
            kScratchDoubleReg2,
            mask2[1],
            mask2[0],
        );
        SharedMacroAssemblerBase::Pshufb_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            rhs.fp(),
            kScratchDoubleReg2,
        );
        SharedMacroAssemblerBase::Por_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_swizzle(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        SharedMacroAssembler_MacroAssembler::I8x16Swizzle(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            kScratchDoubleReg,
            kScratchRegister,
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
        SharedMacroAssembler_MacroAssembler::I8x16Swizzle(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            kScratchDoubleReg,
            kScratchRegister,
            true,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_relaxed_trunc_f32x4_s(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Cvttps2dq_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_relaxed_trunc_f32x4_u(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        Self::emit_i32x4_uconvert_f32x4(this, dst, src);
    }

    #[inline]
    pub unsafe fn emit_i32x4_relaxed_trunc_f64x2_s_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Cvttpd2dq_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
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
            SharedMacroAssemblerBase::Pblendvb(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src2.fp(),
                src1.fp(),
                mask.fp(),
            );
        } else if lane_width == 32 {
            SharedMacroAssemblerBase::Blendvps(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src2.fp(),
                src1.fp(),
                mask.fp(),
            );
        } else if lane_width == 64 {
            SharedMacroAssemblerBase::Blendvpd(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src2.fp(),
                src1.fp(),
                mask.fp(),
            );
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }

    #[inline]
    pub unsafe fn emit_i8x16_popcnt(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        MacroAssembler::I8x16Popcnt(
            this as *mut MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchRegister,
            kScratchDoubleReg,
            kScratchDoubleReg2,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::I8x16Splat_Register(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.gp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::I16x8Splat_Register(this as *mut SharedMacroAssemblerBase, dst.fp(), src.gp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Movd_XMMRegister_Register(this as *mut SharedMacroAssemblerBase, dst.fp(), src.gp());
        SharedMacroAssemblerBase::Pshufd_XMMRegister(this as *mut SharedMacroAssemblerBase, dst.fp(), dst.fp(), 0);
    }

    #[inline]
    pub unsafe fn emit_i64x2_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        MacroAssembler::Movq_XMMRegister(this as *mut MacroAssembler, dst.fp(), src.gp());
        SharedMacroAssemblerBase::Movddup_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            dst.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::F32x4Splat(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_f64x2_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Movddup_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_eq(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpcmpeqb_pcmpeqb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_ne(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpcmpeqb_pcmpeqb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
        SharedMacroAssemblerBase::Pcmpeqb_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        );
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_gt_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vpcmpgtb_pcmpgtb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_gt_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.op_eq(rhs) {
            SharedMacroAssemblerBase::Movaps_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                kScratchDoubleReg,
                rhs.fp(),
            );
            ref_ = kScratchDoubleReg;
        }
        EmitSimdCommutativeBinOp_vpmaxub_pmaxub(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
        SharedMacroAssemblerBase::Pcmpeqb_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            ref_,
        );
        SharedMacroAssemblerBase::Pcmpeqb_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        );
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_ge_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.op_eq(rhs) {
            SharedMacroAssemblerBase::Movaps_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                kScratchDoubleReg,
                rhs.fp(),
            );
            ref_ = kScratchDoubleReg;
        }
        EmitSimdCommutativeBinOp_vpminsb_pminsb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
        SharedMacroAssemblerBase::Pcmpeqb_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            ref_,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_ge_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.op_eq(rhs) {
            SharedMacroAssemblerBase::Movaps_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                kScratchDoubleReg,
                rhs.fp(),
            );
            ref_ = kScratchDoubleReg;
        }
        EmitSimdCommutativeBinOp_vpminub_pminub(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
        SharedMacroAssemblerBase::Pcmpeqb_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            ref_,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_eq(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpcmpeqw_pcmpeqw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_ne(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpcmpeqw_pcmpeqw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
        SharedMacroAssemblerBase::Pcmpeqw_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        );
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_gt_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vpcmpgtw_pcmpgtw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_gt_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.op_eq(rhs) {
            SharedMacroAssemblerBase::Movaps_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                kScratchDoubleReg,
                rhs.fp(),
            );
            ref_ = kScratchDoubleReg;
        }
        EmitSimdCommutativeBinOp_vpmaxuw_pmaxuw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
        SharedMacroAssemblerBase::Pcmpeqw_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            ref_,
        );
        SharedMacroAssemblerBase::Pcmpeqw_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        );
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_ge_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.op_eq(rhs) {
            SharedMacroAssemblerBase::Movaps_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                kScratchDoubleReg,
                rhs.fp(),
            );
            ref_ = kScratchDoubleReg;
        }
        EmitSimdCommutativeBinOp_vpminsw_pminsw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
        SharedMacroAssemblerBase::Pcmpeqw_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            ref_,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_ge_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.op_eq(rhs) {
            SharedMacroAssemblerBase::Movaps_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                kScratchDoubleReg,
                rhs.fp(),
            );
            ref_ = kScratchDoubleReg;
        }
        EmitSimdCommutativeBinOp_vpminuw_pminuw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
        SharedMacroAssemblerBase::Pcmpeqw_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            ref_,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_eq(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpcmpeqd_pcmpeqd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_ne(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpcmpeqd_pcmpeqd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
        SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        );
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_gt_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vpcmpgtd_pcmpgtd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_gt_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.op_eq(rhs) {
            SharedMacroAssemblerBase::Movaps_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                kScratchDoubleReg,
                rhs.fp(),
            );
            ref_ = kScratchDoubleReg;
        }
        EmitSimdCommutativeBinOp_vpmaxud_pmaxud(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
        SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            ref_,
        );
        SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        );
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_ge_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.op_eq(rhs) {
            SharedMacroAssemblerBase::Movaps_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                kScratchDoubleReg,
                rhs.fp(),
            );
            ref_ = kScratchDoubleReg;
        }
        EmitSimdCommutativeBinOp_vpminsd_pminsd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
        SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            ref_,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_ge_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        let mut ref_ = rhs.fp();
        if dst.op_eq(rhs) {
            SharedMacroAssemblerBase::Movaps_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                kScratchDoubleReg,
                rhs.fp(),
            );
            ref_ = kScratchDoubleReg;
        }
        EmitSimdCommutativeBinOp_vpminud_pminud(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
        SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            ref_,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_eq(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpcmpeqq_pcmpeqq(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_ne(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpcmpeqq_pcmpeqq(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
        SharedMacroAssemblerBase::Pcmpeqq_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        );
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_gt_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Different register alias requirements depending on CpuFeatures supported:
        if CpuFeatures::IsSupported(AVX) || CpuFeatures::IsSupported(SSE4_2) {
            // 1. AVX, or SSE4_2 no requirements (I64x2GtS takes care of aliasing).
            SharedMacroAssemblerBase::I64x2GtS(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                lhs.fp(),
                rhs.fp(),
                kScratchDoubleReg,
            );
        } else {
            // 2. Else, dst != lhs && dst != rhs (lhs == rhs is ok).
            if dst.op_eq(lhs) || dst.op_eq(rhs) {
                SharedMacroAssemblerBase::I64x2GtS(
                    this as *mut SharedMacroAssemblerBase,
                    kScratchDoubleReg2,
                    lhs.fp(),
                    rhs.fp(),
                    kScratchDoubleReg,
                );
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.fp(), kScratchDoubleReg2);
            } else {
                SharedMacroAssemblerBase::I64x2GtS(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    lhs.fp(),
                    rhs.fp(),
                    kScratchDoubleReg,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn emit_i64x2_ge_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Different register alias requirements depending on CpuFeatures supported:
        if CpuFeatures::IsSupported(AVX) {
            // 1. AVX, no requirements.
            SharedMacroAssemblerBase::I64x2GeS(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                lhs.fp(),
                rhs.fp(),
                kScratchDoubleReg,
            );
        } else if CpuFeatures::IsSupported(SSE4_2) {
            // 2. SSE4_2, dst != lhs.
            if dst.op_eq(lhs) {
                SharedMacroAssemblerBase::I64x2GeS(
                    this as *mut SharedMacroAssemblerBase,
                    kScratchDoubleReg2,
                    lhs.fp(),
                    rhs.fp(),
                    kScratchDoubleReg,
                );
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.fp(), kScratchDoubleReg2);
            } else {
                SharedMacroAssemblerBase::I64x2GeS(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    lhs.fp(),
                    rhs.fp(),
                    kScratchDoubleReg,
                );
            }
        } else {
            // 3. Else, dst != lhs && dst != rhs (lhs == rhs is ok).
            if dst.op_eq(lhs) || dst.op_eq(rhs) {
                SharedMacroAssemblerBase::I64x2GeS(
                    this as *mut SharedMacroAssemblerBase,
                    kScratchDoubleReg2,
                    lhs.fp(),
                    rhs.fp(),
                    kScratchDoubleReg,
                );
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.fp(), kScratchDoubleReg2);
            } else {
                SharedMacroAssemblerBase::I64x2GeS(
                    this as *mut SharedMacroAssemblerBase,
                    dst.fp(),
                    lhs.fp(),
                    rhs.fp(),
                    kScratchDoubleReg,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn emit_f32x4_eq(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vcmpeqps_cmpeqps(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_ne(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vcmpneqps_cmpneqps(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_lt(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vcmpltps_cmpltps(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_le(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vcmpleps_cmpleps(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_eq(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vcmpeqpd_cmpeqpd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_ne(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vcmpneqpd_cmpneqpd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_lt(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vcmpltpd_cmpltpd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_le(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vcmplepd_cmplepd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_s128_const(this: *mut Self, dst: LiftoffRegister, imms: *const u8) {
        let mut vals = rt::room!([usize; 2]);
        rt::memcpy_inline(&raw mut vals as *mut rt::c_void, imms as *const rt::c_void, size_of::<[usize; 2]>());
        MacroAssembler::Move_XMMRegister_usize_usize(this as *mut MacroAssembler, dst.fp(), vals[1], vals[0]);
    }

    #[inline]
    pub unsafe fn emit_s128_not(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        MacroAssembler::S128Not(this as *mut MacroAssembler, dst.fp(), src.fp(), kScratchDoubleReg);
    }

    #[inline]
    pub unsafe fn emit_s128_and(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpand_pand(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_s128_or(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpor_por(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_s128_xor(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpxor_pxor(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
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
        if (UseAvx10_1() || !CpuFeatures::IsSupported(AVX)) && !dst.op_eq(mask) {
            SharedMacroAssemblerBase::Movaps_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                mask.fp(),
            );
            MacroAssembler::S128Select(
                this as *mut MacroAssembler,
                dst.fp(),
                dst.fp(),
                src1.fp(),
                src2.fp(),
                kScratchDoubleReg,
            );
        } else {
            MacroAssembler::S128Select(
                this as *mut MacroAssembler,
                dst.fp(),
                mask.fp(),
                src1.fp(),
                src2.fp(),
                kScratchDoubleReg,
            );
        }
    }

    #[inline]
    pub unsafe fn emit_i8x16_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        if dst.fp().base.op_eq(src.fp().base) {
            SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                kScratchDoubleReg,
                kScratchDoubleReg,
            );
            SharedMacroAssemblerBase::Psignb_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                kScratchDoubleReg,
            );
        } else {
            SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                dst.fp(),
            );
            SharedMacroAssemblerBase::Psubb_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src.fp(),
            );
        }
    }

    #[inline]
    pub unsafe fn emit_v128_anytrue(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        EmitAnyTrue(this, dst, src);
    }

    #[inline]
    pub unsafe fn emit_i8x16_alltrue(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        EmitAllTrue_Pcmpeqb_XMMRegister_XMMRegister(
            this,
            dst,
            src,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_bitmask(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Pmovmskb_Register_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.gp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shl(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::I8x16Shl_Register(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.gp(),
            kScratchRegister,
            kScratchDoubleReg,
            kScratchDoubleReg2,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shli(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        SharedMacroAssemblerBase::I8x16Shl(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs as u8,
            kScratchRegister,
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shr_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::I8x16ShrS_Register(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.gp(),
            kScratchRegister,
            kScratchDoubleReg,
            kScratchDoubleReg2,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shri_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        SharedMacroAssemblerBase::I8x16ShrS(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs as u8,
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shr_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::I8x16ShrU_Register(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.gp(),
            kScratchRegister,
            kScratchDoubleReg,
            kScratchDoubleReg2,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_shri_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        SharedMacroAssemblerBase::I8x16ShrU(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs as u8,
            kScratchRegister,
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpaddb_paddb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_add_sat_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdCommutativeBinOp_vpaddsb_paddsb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_add_sat_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdCommutativeBinOp_vpaddusb_paddusb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vpsubb_psubb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_sub_sat_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdNonCommutativeBinOp_vpsubsb_psubsb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_sub_sat_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdNonCommutativeBinOp_vpsubusb_psubusb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_min_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpminsb_pminsb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_min_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpminub_pminub(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_max_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpmaxsb_pmaxsb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_max_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpmaxub_pmaxub(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        if dst.fp().base.op_eq(src.fp().base) {
            SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                kScratchDoubleReg,
                kScratchDoubleReg,
            );
            SharedMacroAssemblerBase::Psignw_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                kScratchDoubleReg,
            );
        } else {
            SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                dst.fp(),
            );
            SharedMacroAssemblerBase::Psubw_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src.fp(),
            );
        }
    }

    #[inline]
    pub unsafe fn emit_i16x8_alltrue(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        EmitAllTrue_Pcmpeqw_XMMRegister_XMMRegister(
            this,
            dst,
            src,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_bitmask(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        let tmp = kScratchDoubleReg;
        SharedMacroAssemblerBase::Packsswb_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            tmp,
            src.fp(),
        );
        SharedMacroAssemblerBase::Pmovmskb_Register_XMMRegister(this as *mut SharedMacroAssemblerBase, dst.gp(), tmp);
        Assembler::shrq_Register(this as *mut Assembler, dst.gp(), Immediate::new(8));
    }

    #[inline]
    pub unsafe fn emit_i16x8_shl(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdShiftOp_vpsllw_psllw_4(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shli(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        EmitSimdShiftOpImm_vpsllw_psllw_4(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shr_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdShiftOp_vpsraw_psraw_4(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shri_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        EmitSimdShiftOpImm_vpsraw_psraw_4(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shr_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdShiftOp_vpsrlw_psrlw_4(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_shri_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        EmitSimdShiftOpImm_vpsrlw_psrlw_4(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i16x8_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpaddw_paddw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_add_sat_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdCommutativeBinOp_vpaddsw_paddsw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_add_sat_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdCommutativeBinOp_vpaddusw_paddusw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vpsubw_psubw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_sub_sat_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdNonCommutativeBinOp_vpsubsw_psubsw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_sub_sat_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdNonCommutativeBinOp_vpsubusw_psubusw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_mul(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpmullw_pmullw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_min_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpminsw_pminsw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_min_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpminuw_pminuw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_max_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpmaxsw_pmaxsw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_max_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpmaxuw_pmaxuw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extadd_pairwise_i8x16_s(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler_MacroAssembler::I16x8ExtAddPairwiseI8x16S(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchDoubleReg,
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extadd_pairwise_i8x16_u(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler_MacroAssembler::I16x8ExtAddPairwiseI8x16U(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extmul_low_i8x16_s(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::I16x8ExtMulLow(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            kScratchDoubleReg,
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
        SharedMacroAssemblerBase::I16x8ExtMulLow(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            kScratchDoubleReg,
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
        SharedMacroAssemblerBase::I16x8ExtMulHighS(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_extmul_high_i8x16_u(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::I16x8ExtMulHighU(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_q15mulr_sat_s(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::I16x8Q15MulRSatS(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_relaxed_q15mulr_s(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        EmitSimdCommutativeBinOp_vpmulhrsw_pmulhrsw(
            this,
            dst,
            src1,
            src2,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSSE3),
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
        if !CpuFeatures::IsSupported(AVX) && dst.op_eq(lhs) && !dst.op_eq(rhs) {
            Assembler::movdqa_XMMRegister_XMMRegister(this as *mut Assembler, kScratchDoubleReg, lhs.fp());
            lhs_src = kScratchDoubleReg;
        }
        SharedMacroAssemblerBase::I16x8DotI8x16I7x16S(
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
        if CpuFeatures::IsSupported(AVX_VNNI) || CpuFeatures::IsSupported(AVX_VNNI_INT8) {
            SharedMacroAssemblerBase::I32x4DotI8x16I7x16AddS(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                lhs.fp(),
                rhs.fp(),
                acc.fp(),
                kScratchDoubleReg,
                kScratchDoubleReg,
            );
        } else {
            let tmp1 = Self::GetUnusedRegister_RegClass_LiftoffRegList(
                this,
                LiftoffAssembler_emit_i32x4_dot_i8x16_i7x16_add_s_tmp_rc,
                LiftoffRegList::new_LiftoffRegister_007f(dst, lhs, rhs, acc),
            );
            let tmp2 = Self::GetUnusedRegister_RegClass_LiftoffRegList(
                this,
                LiftoffAssembler_emit_i32x4_dot_i8x16_i7x16_add_s_tmp_rc,
                LiftoffRegList::new_LiftoffRegister_dcab(dst, lhs, rhs, acc, tmp1),
            );
            SharedMacroAssemblerBase::I32x4DotI8x16I7x16AddS(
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

pub const LiftoffAssembler_emit_i32x4_dot_i8x16_i7x16_add_s_tmp_rc: RegClass = kFpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i32x4_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        if dst.fp().base.op_eq(src.fp().base) {
            SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                kScratchDoubleReg,
                kScratchDoubleReg,
            );
            SharedMacroAssemblerBase::Psignd_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                kScratchDoubleReg,
            );
        } else {
            SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                dst.fp(),
            );
            SharedMacroAssemblerBase::Psubd_XMMRegister_XMMRegister(
                this as *mut SharedMacroAssemblerBase,
                dst.fp(),
                src.fp(),
            );
        }
    }

    #[inline]
    pub unsafe fn emit_i32x4_alltrue(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        EmitAllTrue_Pcmpeqd_XMMRegister_XMMRegister(
            this,
            dst,
            src,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_bitmask(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Movmskps_Register_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.gp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_shl(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdShiftOp_vpslld_pslld_5(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shli(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        EmitSimdShiftOpImm_vpslld_pslld_5(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shr_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdShiftOp_vpsrad_psrad_5(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shri_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        EmitSimdShiftOpImm_vpsrad_psrad_5(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shr_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdShiftOp_vpsrld_psrld_5(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_shri_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        EmitSimdShiftOpImm_vpsrld_psrld_5(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i32x4_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpaddd_paddd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vpsubd_psubd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_mul(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpmulld_pmulld(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_min_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpminsd_pminsd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_min_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpminud_pminud(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_max_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpmaxsd_pmaxsd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_max_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpmaxud_pmaxud(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_dot_i16x8_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdCommutativeBinOp_vpmaddwd_pmaddwd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_extadd_pairwise_i16x8_s(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler_MacroAssembler::I32x4ExtAddPairwiseI16x8S(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_extadd_pairwise_i16x8_u(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::I32x4ExtAddPairwiseI16x8U(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kScratchDoubleReg,
        );
    }
}

/// Helper function to check for register aliasing, AVX support, and moves
/// registers around before calling the actual macro-assembler function.
#[inline]
pub unsafe fn I32x4ExtMulHelper(
    assm: *mut LiftoffAssembler,
    dst: XMMRegister,
    src1: XMMRegister,
    src2: XMMRegister,
    low: bool,
    is_signed: bool,
) {
    // I32x4ExtMul requires dst == src1 if AVX is not supported.
    if CpuFeatures::IsSupported(AVX) || dst.base.op_eq(src1.base) {
        SharedMacroAssemblerBase::I32x4ExtMul(
            assm as *mut SharedMacroAssemblerBase,
            dst,
            src1,
            src2,
            kScratchDoubleReg,
            low,
            is_signed,
        );
    } else if dst.base.op_ne(src2.base) {
        // dst != src1 && dst != src2
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst, src1);
        SharedMacroAssemblerBase::I32x4ExtMul(
            assm as *mut SharedMacroAssemblerBase,
            dst,
            dst,
            src2,
            kScratchDoubleReg,
            low,
            is_signed,
        );
    } else {
        // dst == src2
        // Extended multiplication is commutative,
        Assembler::movaps_XMMRegister(assm as *mut Assembler, dst, src2);
        SharedMacroAssemblerBase::I32x4ExtMul(
            assm as *mut SharedMacroAssemblerBase,
            dst,
            dst,
            src1,
            kScratchDoubleReg,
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
        I32x4ExtMulHelper(this, dst.fp(), src1.fp(), src2.fp(), /* low= */ true, /* is_signed= */ true);
    }

    #[inline]
    pub unsafe fn emit_i32x4_extmul_low_i16x8_u(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        I32x4ExtMulHelper(this, dst.fp(), src1.fp(), src2.fp(), /* low= */ true, /* is_signed= */ false);
    }

    #[inline]
    pub unsafe fn emit_i32x4_extmul_high_i16x8_s(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        I32x4ExtMulHelper(this, dst.fp(), src1.fp(), src2.fp(), /* low= */ false, /* is_signed= */ true);
    }

    #[inline]
    pub unsafe fn emit_i32x4_extmul_high_i16x8_u(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        I32x4ExtMulHelper(this, dst.fp(), src1.fp(), src2.fp(), /* low= */ false, /* is_signed= */ false);
    }

    #[inline]
    pub unsafe fn emit_i64x2_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::I64x2Neg(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_alltrue(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        EmitAllTrue_Pcmpeqq_XMMRegister_XMMRegister(
            this,
            dst,
            src,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_shl(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdShiftOp_vpsllq_psllq_6(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i64x2_shli(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        EmitSimdShiftOpImm_vpsllq_psllq_6(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i64x2_shr_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        MacroAssembler::I64x2ShrS_Register(
            this as *mut MacroAssembler,
            dst.fp(),
            lhs.fp(),
            rhs.gp(),
            kScratchDoubleReg,
            kScratchDoubleReg2,
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_shri_s(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        MacroAssembler::I64x2ShrS(
            this as *mut MacroAssembler,
            dst.fp(),
            lhs.fp(),
            (rhs & 0x3F) as u8,
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_shr_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdShiftOp_vpsrlq_psrlq_6(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i64x2_shri_u(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: i32) {
        EmitSimdShiftOpImm_vpsrlq_psrlq_6(this, dst, lhs, rhs);
    }

    #[inline]
    pub unsafe fn emit_i64x2_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vpaddq_paddq(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vpsubq_psubq(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_mul(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        if UseAvx10_1() {
            MacroAssembler::I64x2Mul(
                this as *mut MacroAssembler,
                dst.fp(),
                lhs.fp(),
                rhs.fp(),
                RegisterBase::<XMMRegister>::internal_no_reg_b50a2(),
                RegisterBase::<XMMRegister>::internal_no_reg_b50a2(),
            );
        } else {
            let tmp1 = Self::GetUnusedRegister_RegClass_LiftoffRegList(
                this,
                LiftoffAssembler_emit_i64x2_mul_tmp_rc,
                LiftoffRegList::new_LiftoffRegister_5c2b(dst, lhs, rhs),
            );
            let tmp2 = Self::GetUnusedRegister_RegClass_LiftoffRegList(
                this,
                LiftoffAssembler_emit_i64x2_mul_tmp_rc,
                LiftoffRegList::new_LiftoffRegister_007f(dst, lhs, rhs, tmp1),
            );
            MacroAssembler::I64x2Mul(this as *mut MacroAssembler, dst.fp(), lhs.fp(), rhs.fp(), tmp1.fp(), tmp2.fp());
        }
    }
}

pub const LiftoffAssembler_emit_i64x2_mul_tmp_rc: RegClass = kFpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_i64x2_extmul_low_i32x4_s(
        this: *mut Self,
        dst: LiftoffRegister,
        src1: LiftoffRegister,
        src2: LiftoffRegister,
    ) {
        SharedMacroAssemblerBase::I64x2ExtMul(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            kScratchDoubleReg,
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
        SharedMacroAssemblerBase::I64x2ExtMul(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            kScratchDoubleReg,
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
        SharedMacroAssemblerBase::I64x2ExtMul(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            kScratchDoubleReg,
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
        SharedMacroAssemblerBase::I64x2ExtMul(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            kScratchDoubleReg,
            /* low= */ false,
            /* is_signed= */ false,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_bitmask(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Movmskpd_Register_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.gp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_sconvert_i32x4_low(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Pmovsxdq_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_sconvert_i32x4_high(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::I64x2SConvertI32x4High(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i64x2_uconvert_i32x4_low(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Pmovzxdq_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_uconvert_i32x4_high(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::I64x2UConvertI32x4High(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler_MacroAssembler::Absps(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler_MacroAssembler::Negps(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_sqrt(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Sqrtps_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_ceil(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::Roundps_XMMRegister_fbec(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kRoundUp,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_floor(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::Roundps_XMMRegister_fbec(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kRoundDown,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_trunc(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::Roundps_XMMRegister_fbec(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kRoundToZero,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_nearest_int(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::Roundps_XMMRegister_fbec(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kRoundToNearest,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Addition is not commutative in the presence of NaNs.
        EmitSimdNonCommutativeBinOp_vaddps_addps(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vsubps_subps(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_mul(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vmulps_mulps(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_div(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vdivps_divps(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_min(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::F32x4Min(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_max(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::F32x4Max(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_pmin(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Due to the way minps works, pmin(a, b) = minps(b, a).
        EmitSimdNonCommutativeBinOp_vminps_minps(
            this,
            dst,
            rhs,
            lhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_pmax(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Due to the way maxps works, pmax(a, b) = maxps(b, a).
        EmitSimdNonCommutativeBinOp_vmaxps_maxps(
            this,
            dst,
            rhs,
            lhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_relaxed_min(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdNonCommutativeBinOp_vminps_minps(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_relaxed_max(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdNonCommutativeBinOp_vmaxps_maxps(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler_MacroAssembler::Abspd(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler_MacroAssembler::Negpd(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_sqrt(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Sqrtpd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_ceil(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::Roundpd_XMMRegister_2a1b(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kRoundUp,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64x2_floor(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::Roundpd_XMMRegister_2a1b(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kRoundDown,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64x2_trunc(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::Roundpd_XMMRegister_2a1b(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kRoundToZero,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64x2_nearest_int(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        SharedMacroAssemblerBase::Roundpd_XMMRegister_2a1b(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kRoundToNearest,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f64x2_add(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vaddpd_addpd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_sub(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vsubpd_subpd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_mul(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdCommutativeBinOp_vmulpd_mulpd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_div(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vdivpd_divpd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_min(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::F64x2Min(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_max(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        SharedMacroAssemblerBase::F64x2Max(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            lhs.fp(),
            rhs.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_relaxed_min(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdNonCommutativeBinOp_vminpd_minpd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_relaxed_max(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdNonCommutativeBinOp_vmaxpd_maxpd(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_pmin(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Due to the way minpd works, pmin(a, b) = minpd(b, a).
        EmitSimdNonCommutativeBinOp_vminpd_minpd(
            this,
            dst,
            rhs,
            lhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_pmax(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        // Due to the way maxpd works, pmax(a, b) = maxpd(b, a).
        EmitSimdNonCommutativeBinOp_vmaxpd_maxpd(
            this,
            dst,
            rhs,
            lhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_convert_low_i32x4_s(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Cvtdq2pd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_convert_low_i32x4_u(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler_MacroAssembler::F64x2ConvertLowI32x4U(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn emit_f64x2_promote_low_f32x4(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Cvtps2pd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_sconvert_f32x4(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler_MacroAssembler::I32x4SConvertF32x4(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchDoubleReg,
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_uconvert_f32x4(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler_MacroAssembler::I32x4TruncF32x4U(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchDoubleReg,
            kScratchDoubleReg2,
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_sconvert_i32x4(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Cvtdq2ps_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_f32x4_uconvert_i32x4(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Pxor_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        ); // Zeros.
        SharedMacroAssemblerBase::Pblendw_XMMRegister_XMMRegister_u8(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            src.fp(),
            0x55,
        ); // Get lo 16 bits.
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpsubd_XMMRegister(this as *mut Assembler, dst.fp(), src.fp(), kScratchDoubleReg); // Get hi 16 bits.
        } else {
            if dst.fp().base.op_ne(src.fp().base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.fp(), src.fp());
            }
            Assembler::psubd_XMMRegister(this as *mut Assembler, dst.fp(), kScratchDoubleReg);
        }
        SharedMacroAssemblerBase::Cvtdq2ps_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        ); // Convert lo exactly.
        SharedMacroAssemblerBase::Psrld_XMMRegister_u8(this as *mut SharedMacroAssemblerBase, dst.fp(), 1); // Divide by 2 to get in unsigned range.
        SharedMacroAssemblerBase::Cvtdq2ps_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            dst.fp(),
        ); // Convert hi, exactly.
        SharedMacroAssemblerBase::Addps_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            dst.fp(),
        ); // Double hi, exactly.
        SharedMacroAssemblerBase::Addps_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            kScratchDoubleReg,
        ); // Add hi and lo, may round.
    }

    #[inline]
    pub unsafe fn emit_f32x4_demote_f64x2_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Cvtpd2ps_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_sconvert_i16x8(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdNonCommutativeBinOp_vpacksswb_packsswb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_uconvert_i16x8(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdNonCommutativeBinOp_vpackuswb_packuswb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_sconvert_i32x4(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdNonCommutativeBinOp_vpackssdw_packssdw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_uconvert_i32x4(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdNonCommutativeBinOp_vpackusdw_packusdw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SSE4_1),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_sconvert_i8x16_low(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Pmovsxbw_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_sconvert_i8x16_high(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::I16x8SConvertI8x16High(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i16x8_uconvert_i8x16_low(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Pmovzxbw_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_uconvert_i8x16_high(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::I16x8UConvertI8x16High(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_sconvert_i16x8_low(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Pmovsxwd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_sconvert_i16x8_high(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::I32x4SConvertI16x8High(this as *mut SharedMacroAssemblerBase, dst.fp(), src.fp());
    }

    #[inline]
    pub unsafe fn emit_i32x4_uconvert_i16x8_low(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Pmovzxwd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_uconvert_i16x8_high(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::I32x4UConvertI16x8High(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_trunc_sat_f64x2_s_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler_MacroAssembler::I32x4TruncSatF64x2SZero(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchDoubleReg,
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_trunc_sat_f64x2_u_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssembler_MacroAssembler::I32x4TruncSatF64x2UZero(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchDoubleReg,
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn emit_s128_and_not(this: *mut Self, dst: LiftoffRegister, lhs: LiftoffRegister, rhs: LiftoffRegister) {
        EmitSimdNonCommutativeBinOp_vandnps_andnps(
            this,
            dst,
            rhs,
            lhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_rounding_average_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdCommutativeBinOp_vpavgb_pavgb(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_rounding_average_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) {
        EmitSimdCommutativeBinOp_vpavgw_pavgw(
            this,
            dst,
            lhs,
            rhs,
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt),
        );
    }

    #[inline]
    pub unsafe fn emit_i8x16_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Pabsb_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i16x8_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Pabsw_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i32x4_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        SharedMacroAssemblerBase::Pabsd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src.fp(),
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) {
        MacroAssembler::I64x2Abs(this as *mut MacroAssembler, dst.fp(), src.fp(), kScratchDoubleReg);
    }

    #[inline]
    pub unsafe fn emit_i8x16_extract_lane_s(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        SharedMacroAssemblerBase::Pextrb_Register_XMMRegister_u8(
            this as *mut SharedMacroAssemblerBase,
            dst.gp(),
            lhs.fp(),
            imm_lane_idx,
        );
        Assembler::movsxbl_Register(this as *mut Assembler, dst.gp(), dst.gp());
    }

    #[inline]
    pub unsafe fn emit_i8x16_extract_lane_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        SharedMacroAssemblerBase::Pextrb_Register_XMMRegister_u8(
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
        SharedMacroAssemblerBase::Pextrw_Register_XMMRegister_u8(
            this as *mut SharedMacroAssemblerBase,
            dst.gp(),
            lhs.fp(),
            imm_lane_idx,
        );
        Assembler::movsxwl_Register(this as *mut Assembler, dst.gp(), dst.gp());
    }

    #[inline]
    pub unsafe fn emit_i16x8_extract_lane_u(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        SharedMacroAssemblerBase::Pextrw_Register_XMMRegister_u8(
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
        SharedMacroAssembler_MacroAssembler::Pextrd(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.gp(),
            lhs.fp(),
            imm_lane_idx,
        );
    }

    #[inline]
    pub unsafe fn emit_i64x2_extract_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        MacroAssembler::Pextrq(this as *mut MacroAssembler, dst.gp(), lhs.fp(), imm_lane_idx as i8);
    }

    #[inline]
    pub unsafe fn emit_f32x4_extract_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) {
        SharedMacroAssemblerBase::F32x4ExtractLane(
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
        SharedMacroAssemblerBase::F64x2ExtractLane(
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
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpinsrb_Register(this as *mut Assembler, dst.fp(), src1.fp(), src2.gp(), imm_lane_idx);
        } else {
            if dst.fp().base.op_ne(src1.fp().base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.fp(), src1.fp());
            }
            Assembler::pinsrb_Register(this as *mut Assembler, dst.fp(), src2.gp(), imm_lane_idx);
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
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpinsrw_Register(this as *mut Assembler, dst.fp(), src1.fp(), src2.gp(), imm_lane_idx);
        } else {
            if dst.fp().base.op_ne(src1.fp().base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.fp(), src1.fp());
            }
            Assembler::pinsrw_Register(this as *mut Assembler, dst.fp(), src2.gp(), imm_lane_idx);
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
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpinsrd_Register(this as *mut Assembler, dst.fp(), src1.fp(), src2.gp(), imm_lane_idx);
        } else {
            if dst.fp().base.op_ne(src1.fp().base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.fp(), src1.fp());
            }
            Assembler::pinsrd_Register(this as *mut Assembler, dst.fp(), src2.gp(), imm_lane_idx);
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
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vpinsrq_Register(this as *mut Assembler, dst.fp(), src1.fp(), src2.gp(), imm_lane_idx);
        } else {
            if dst.fp().base.op_ne(src1.fp().base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.fp(), src1.fp());
            }
            Assembler::pinsrq_Register(this as *mut Assembler, dst.fp(), src2.gp(), imm_lane_idx);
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
        if CpuFeatures::IsSupported(AVX) {
            Assembler::vinsertps_XMMRegister(
                this as *mut Assembler,
                dst.fp(),
                src1.fp(),
                src2.fp(),
                (imm_lane_idx << 4) & 0x30,
            );
        } else {
            if dst.fp().base.op_ne(src1.fp().base) {
                Assembler::movaps_XMMRegister(this as *mut Assembler, dst.fp(), src1.fp());
            }
            Assembler::insertps_XMMRegister(this as *mut Assembler, dst.fp(), src2.fp(), (imm_lane_idx << 4) & 0x30);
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
        SharedMacroAssemblerBase::F64x2ReplaceLane(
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
        SharedMacroAssemblerBase::F32x4Qfma(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            src3.fp(),
            kScratchDoubleReg,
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
        SharedMacroAssemblerBase::F32x4Qfms(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            src3.fp(),
            kScratchDoubleReg,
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
        SharedMacroAssemblerBase::F64x2Qfma(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            src3.fp(),
            kScratchDoubleReg,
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
        SharedMacroAssemblerBase::F64x2Qfms(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            src1.fp(),
            src2.fp(),
            src3.fp(),
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn emit_f16x8_splat(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::IsSupported(F16C) {
            return false;
        }
        MacroAssembler::F16x8Splat(this as *mut MacroAssembler, dst.fp(), src.fp());
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_extract_lane(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        imm_lane_idx: u8,
    ) -> bool {
        if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
            return false;
        }
        SharedMacroAssemblerBase::Pextrw_Register_XMMRegister_u8(
            this as *mut SharedMacroAssemblerBase,
            kScratchRegister,
            lhs.fp(),
            imm_lane_idx,
        );
        Assembler::vmovd_XMMRegister_Register(this as *mut Assembler, dst.fp(), kScratchRegister);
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
        if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
            return false;
        }
        Assembler::vcvtps2ph(this as *mut Assembler, kScratchDoubleReg, src2.fp(), 0);
        Assembler::vmovd_Register_XMMRegister(this as *mut Assembler, kScratchRegister, kScratchDoubleReg);
        Assembler::vpinsrw_Register(this as *mut Assembler, dst.fp(), src1.fp(), kScratchRegister, imm_lane_idx);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_abs(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::IsSupported(AVX) {
            return false;
        }
        SharedMacroAssembler_MacroAssembler::Absph(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchRegister,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_neg(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::IsSupported(AVX) {
            return false;
        }
        SharedMacroAssembler_MacroAssembler::Negph(
            this as *mut SharedMacroAssembler_MacroAssembler,
            dst.fp(),
            src.fp(),
            kScratchRegister,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_sqrt(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if UseAvx10_1() {
            Assembler::vsqrtph(this as *mut Assembler, dst.fp(), src.fp());
            return true;
        }
        if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, ydst, src.fp());
        Assembler::vsqrtps_YMMRegister_YMMRegister(this as *mut Assembler, ydst, ydst);
        Assembler::vcvtps2ph_YMMRegister(this as *mut Assembler, dst.fp(), ydst, 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_ceil(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if UseAvx10_1() {
            Assembler::vrndscaleph(this as *mut Assembler, dst.fp(), src.fp(), kRoundUp);
            return true;
        }
        if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, ydst, src.fp());
        Assembler::vroundps_YMMRegister(this as *mut Assembler, ydst, ydst, kRoundUp);
        Assembler::vcvtps2ph_YMMRegister(this as *mut Assembler, dst.fp(), ydst, 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_floor(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if UseAvx10_1() {
            Assembler::vrndscaleph(this as *mut Assembler, dst.fp(), src.fp(), kRoundDown);
            return true;
        }
        if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, ydst, src.fp());
        Assembler::vroundps_YMMRegister(this as *mut Assembler, ydst, ydst, kRoundDown);
        Assembler::vcvtps2ph_YMMRegister(this as *mut Assembler, dst.fp(), ydst, 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_trunc(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if UseAvx10_1() {
            Assembler::vrndscaleph(this as *mut Assembler, dst.fp(), src.fp(), kRoundToZero);
            return true;
        }
        if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, ydst, src.fp());
        Assembler::vroundps_YMMRegister(this as *mut Assembler, ydst, ydst, kRoundToZero);
        Assembler::vcvtps2ph_YMMRegister(this as *mut Assembler, dst.fp(), ydst, 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_nearest_int(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if UseAvx10_1() {
            Assembler::vrndscaleph(this as *mut Assembler, dst.fp(), src.fp(), kRoundToNearest);
            return true;
        }
        if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        Assembler::vcvtph2ps_YMMRegister(this as *mut Assembler, ydst, src.fp());
        Assembler::vroundps_YMMRegister(this as *mut Assembler, ydst, ydst, kRoundToNearest);
        Assembler::vcvtps2ph_YMMRegister(this as *mut Assembler, dst.fp(), ydst, 0);
        true
    }
}

pub unsafe fn F16x8CmpOpViaF32_vcmpeqps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::IsSupported(F16C) {
        return false;
    }
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, kScratchSimd256Reg, rhs.fp());
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, ydst, lhs.fp());
    Assembler::vcmpeqps_YMMRegister(assm as *mut Assembler, ydst, ydst, kScratchSimd256Reg);
    Assembler::vextractf128(assm as *mut Assembler, kScratchDoubleReg, ydst, 1);
    Assembler::vpackssdw_XMMRegister(assm as *mut Assembler, dst.fp(), dst.fp(), kScratchDoubleReg);
    true
}

pub unsafe fn F16x8CmpOpViaF32_vcmpleps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::IsSupported(F16C) {
        return false;
    }
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, kScratchSimd256Reg, rhs.fp());
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, ydst, lhs.fp());
    Assembler::vcmpleps_YMMRegister_YMMRegister_YMMRegister(assm as *mut Assembler, ydst, ydst, kScratchSimd256Reg);
    Assembler::vextractf128(assm as *mut Assembler, kScratchDoubleReg, ydst, 1);
    Assembler::vpackssdw_XMMRegister(assm as *mut Assembler, dst.fp(), dst.fp(), kScratchDoubleReg);
    true
}

pub unsafe fn F16x8CmpOpViaF32_vcmpltps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::IsSupported(F16C) {
        return false;
    }
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, kScratchSimd256Reg, rhs.fp());
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, ydst, lhs.fp());
    Assembler::vcmpltps_YMMRegister(assm as *mut Assembler, ydst, ydst, kScratchSimd256Reg);
    Assembler::vextractf128(assm as *mut Assembler, kScratchDoubleReg, ydst, 1);
    Assembler::vpackssdw_XMMRegister(assm as *mut Assembler, dst.fp(), dst.fp(), kScratchDoubleReg);
    true
}

pub unsafe fn F16x8CmpOpViaF32_vcmpneqps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::IsSupported(F16C) {
        return false;
    }
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, kScratchSimd256Reg, rhs.fp());
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, ydst, lhs.fp());
    Assembler::vcmpneqps_YMMRegister(assm as *mut Assembler, ydst, ydst, kScratchSimd256Reg);
    Assembler::vextractf128(assm as *mut Assembler, kScratchDoubleReg, ydst, 1);
    Assembler::vpackssdw_XMMRegister(assm as *mut Assembler, dst.fp(), dst.fp(), kScratchDoubleReg);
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
        F16x8CmpOpViaF32_vcmpeqps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_ne(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        F16x8CmpOpViaF32_vcmpneqps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_lt(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        F16x8CmpOpViaF32_vcmpltps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_le(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        F16x8CmpOpViaF32_vcmpleps(this, dst, lhs, rhs)
    }
}

pub unsafe fn F16x8BinOpViaF32_vaddps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
        return false;
    }
    let tmp = LiftoffAssembler::GetUnusedRegister_RegClass_LiftoffRegList(
        assm,
        F16x8BinOpViaF32_res_rc,
        LiftoffRegList::new_LiftoffRegister_5c2b(dst, lhs, rhs),
    );
    let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, ytmp, lhs.fp());
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, kScratchSimd256Reg, rhs.fp());
    Assembler::vaddps_YMMRegister_YMMRegister_YMMRegister(assm as *mut Assembler, ydst, ytmp, kScratchSimd256Reg);
    Assembler::vcvtps2ph_YMMRegister(assm as *mut Assembler, dst.fp(), ydst, 0);
    true
}

pub unsafe fn F16x8BinOpViaF32_vdivps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
        return false;
    }
    let tmp = LiftoffAssembler::GetUnusedRegister_RegClass_LiftoffRegList(
        assm,
        F16x8BinOpViaF32_res_rc,
        LiftoffRegList::new_LiftoffRegister_5c2b(dst, lhs, rhs),
    );
    let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, ytmp, lhs.fp());
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, kScratchSimd256Reg, rhs.fp());
    Assembler::vdivps_YMMRegister_YMMRegister_YMMRegister(assm as *mut Assembler, ydst, ytmp, kScratchSimd256Reg);
    Assembler::vcvtps2ph_YMMRegister(assm as *mut Assembler, dst.fp(), ydst, 0);
    true
}

pub unsafe fn F16x8BinOpViaF32_vmaxps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
        return false;
    }
    let tmp = LiftoffAssembler::GetUnusedRegister_RegClass_LiftoffRegList(
        assm,
        F16x8BinOpViaF32_res_rc,
        LiftoffRegList::new_LiftoffRegister_5c2b(dst, lhs, rhs),
    );
    let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, ytmp, lhs.fp());
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, kScratchSimd256Reg, rhs.fp());
    Assembler::vmaxps_YMMRegister_YMMRegister_YMMRegister(assm as *mut Assembler, ydst, ytmp, kScratchSimd256Reg);
    Assembler::vcvtps2ph_YMMRegister(assm as *mut Assembler, dst.fp(), ydst, 0);
    true
}

pub unsafe fn F16x8BinOpViaF32_vminps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
        return false;
    }
    let tmp = LiftoffAssembler::GetUnusedRegister_RegClass_LiftoffRegList(
        assm,
        F16x8BinOpViaF32_res_rc,
        LiftoffRegList::new_LiftoffRegister_5c2b(dst, lhs, rhs),
    );
    let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, ytmp, lhs.fp());
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, kScratchSimd256Reg, rhs.fp());
    Assembler::vminps_YMMRegister_YMMRegister_YMMRegister(assm as *mut Assembler, ydst, ytmp, kScratchSimd256Reg);
    Assembler::vcvtps2ph_YMMRegister(assm as *mut Assembler, dst.fp(), ydst, 0);
    true
}

pub unsafe fn F16x8BinOpViaF32_vmulps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
        return false;
    }
    let tmp = LiftoffAssembler::GetUnusedRegister_RegClass_LiftoffRegList(
        assm,
        F16x8BinOpViaF32_res_rc,
        LiftoffRegList::new_LiftoffRegister_5c2b(dst, lhs, rhs),
    );
    let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, ytmp, lhs.fp());
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, kScratchSimd256Reg, rhs.fp());
    Assembler::vmulps_YMMRegister_YMMRegister_YMMRegister(assm as *mut Assembler, ydst, ytmp, kScratchSimd256Reg);
    Assembler::vcvtps2ph_YMMRegister(assm as *mut Assembler, dst.fp(), ydst, 0);
    true
}

pub unsafe fn F16x8BinOpViaF32_vsubps(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    lhs: LiftoffRegister,
    rhs: LiftoffRegister,
) -> bool {
    if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
        return false;
    }
    let tmp = LiftoffAssembler::GetUnusedRegister_RegClass_LiftoffRegList(
        assm,
        F16x8BinOpViaF32_res_rc,
        LiftoffRegList::new_LiftoffRegister_5c2b(dst, lhs, rhs),
    );
    let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
    let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
    // dst can overlap with rhs or lhs, so cannot be used as temporary reg.
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, ytmp, lhs.fp());
    Assembler::vcvtph2ps_YMMRegister(assm as *mut Assembler, kScratchSimd256Reg, rhs.fp());
    Assembler::vsubps_YMMRegister_YMMRegister_YMMRegister(assm as *mut Assembler, ydst, ytmp, kScratchSimd256Reg);
    Assembler::vcvtps2ph_YMMRegister(assm as *mut Assembler, dst.fp(), ydst, 0);
    true
}

pub const F16x8BinOpViaF32_res_rc: RegClass = kFpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_add(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if UseAvx10_1() {
            Assembler::vaddph(this as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
            return true;
        }
        F16x8BinOpViaF32_vaddps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_sub(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if UseAvx10_1() {
            Assembler::vsubph(this as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
            return true;
        }
        F16x8BinOpViaF32_vsubps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_mul(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if UseAvx10_1() {
            Assembler::vmulph(this as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
            return true;
        }
        F16x8BinOpViaF32_vmulps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_div(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if UseAvx10_1() {
            Assembler::vdivph(this as *mut Assembler, dst.fp(), lhs.fp(), rhs.fp());
            return true;
        }
        F16x8BinOpViaF32_vdivps(this, dst, lhs, rhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_min(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if !UseAvx10_1() && !CpuFeatures::IsSupported(F16C) {
            return false;
        }
        let tmp = Self::GetUnusedRegister_RegClass_LiftoffRegList(
            this,
            LiftoffAssembler_emit_f16x8_min_res_rc,
            LiftoffRegList::new_LiftoffRegister_5c2b(dst, lhs, rhs),
        );
        let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        MacroAssembler::F16x8Min(this as *mut MacroAssembler, ydst, lhs.fp(), rhs.fp(), kScratchSimd256Reg, ytmp);
        true
    }
}

pub const LiftoffAssembler_emit_f16x8_min_res_rc: RegClass = kFpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_max(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if !UseAvx10_1() && !CpuFeatures::IsSupported(F16C) {
            return false;
        }
        let tmp = Self::GetUnusedRegister_RegClass_LiftoffRegList(
            this,
            LiftoffAssembler_emit_f16x8_max_res_rc,
            LiftoffRegList::new_LiftoffRegister_5c2b(dst, lhs, rhs),
        );
        let ytmp = YMMRegister::from_code(tmp.fp().base.code() as i32);
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        MacroAssembler::F16x8Max(this as *mut MacroAssembler, ydst, lhs.fp(), rhs.fp(), kScratchSimd256Reg, ytmp);
        true
    }
}

pub const LiftoffAssembler_emit_f16x8_max_res_rc: RegClass = kFpReg;

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn emit_f16x8_pmin(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if UseAvx10_1() {
            Assembler::vminph(this as *mut Assembler, dst.fp(), rhs.fp(), lhs.fp());
            return true;
        }
        // Due to the way minps works, pmin(a, b) = minps(b, a).
        F16x8BinOpViaF32_vminps(this, dst, rhs, lhs)
    }

    #[inline]
    pub unsafe fn emit_f16x8_pmax(
        this: *mut Self,
        dst: LiftoffRegister,
        lhs: LiftoffRegister,
        rhs: LiftoffRegister,
    ) -> bool {
        if UseAvx10_1() {
            Assembler::vmaxph(this as *mut Assembler, dst.fp(), rhs.fp(), lhs.fp());
            return true;
        }
        // Due to the way maxps works, pmax(a, b) = maxps(b, a).
        F16x8BinOpViaF32_vmaxps(this, dst, rhs, lhs)
    }

    #[inline]
    pub unsafe fn emit_i16x8_sconvert_f16x8(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::IsSupported(F16C) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        MacroAssembler::I16x8SConvertF16x8(
            this as *mut MacroAssembler,
            ydst,
            src.fp(),
            kScratchSimd256Reg,
            kScratchRegister,
        );
        true
    }

    #[inline]
    pub unsafe fn emit_i16x8_uconvert_f16x8(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::IsSupported(F16C) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        MacroAssembler::I16x8TruncF16x8U(this as *mut MacroAssembler, ydst, src.fp(), kScratchSimd256Reg);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_sconvert_i16x8(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::IsSupported(F16C) {
            return false;
        }
        MacroAssembler::F16x8SConvertI16x8(this as *mut MacroAssembler, dst.fp(), src.fp(), kScratchSimd256Reg);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_uconvert_i16x8(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::IsSupported(F16C) {
            return false;
        }
        MacroAssembler::F16x8UConvertI16x8(this as *mut MacroAssembler, dst.fp(), src.fp(), kScratchSimd256Reg);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_demote_f32x4_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::IsSupported(F16C) {
            return false;
        }
        Assembler::vcvtps2ph(this as *mut Assembler, dst.fp(), src.fp(), 0);
        true
    }

    #[inline]
    pub unsafe fn emit_f16x8_demote_f64x2_zero(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
            return false;
        }
        let tmp = Self::GetUnusedRegister_RegClass_LiftoffRegList(this, kGpReg, LiftoffRegList::new());
        let ftmp = Self::GetUnusedRegister_RegClass_LiftoffRegList(
            this,
            kFpReg,
            LiftoffRegList::new_LiftoffRegister_LiftoffRegister(dst, src),
        );
        let ftmp2 = Self::GetUnusedRegister_RegClass_LiftoffRegList(
            this,
            kFpReg,
            LiftoffRegList::new_LiftoffRegister_5c2b(dst, src, ftmp),
        );
        SharedMacroAssemblerBase::F64x2ExtractLane(this as *mut SharedMacroAssemblerBase, ftmp.fp(), src.fp(), 1);
        MacroAssembler::Cvtpd2ph(this as *mut MacroAssembler, ftmp2.fp(), ftmp.fp(), tmp.gp());
        // Cvtpd2ph requires dst and src to not overlap.
        if dst.op_eq(src) {
            Self::Move_XMMRegister(this, ftmp.fp(), src.fp(), kF64);
            MacroAssembler::Cvtpd2ph(this as *mut MacroAssembler, dst.fp(), ftmp.fp(), tmp.gp());
        } else {
            MacroAssembler::Cvtpd2ph(this as *mut MacroAssembler, dst.fp(), src.fp(), tmp.gp());
        }
        Assembler::vmovd_Register_XMMRegister(this as *mut Assembler, tmp.gp(), ftmp2.fp());
        Assembler::vpinsrw_Register(this as *mut Assembler, dst.fp(), dst.fp(), tmp.gp(), 1);
        // Set ftmp to 0.
        Assembler::pxor_XMMRegister(this as *mut Assembler, ftmp.fp(), ftmp.fp());
        // Reset all unaffected lanes.
        SharedMacroAssemblerBase::F64x2ReplaceLane(
            this as *mut SharedMacroAssemblerBase,
            dst.fp(),
            dst.fp(),
            ftmp.fp(),
            1,
        );
        Assembler::vinsertps_XMMRegister(this as *mut Assembler, dst.fp(), dst.fp(), ftmp.fp(), (1 << 4) & 0x30);
        true
    }

    #[inline]
    pub unsafe fn emit_f32x4_promote_low_f16x8(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister) -> bool {
        if !CpuFeatures::IsSupported(F16C) {
            return false;
        }
        Assembler::vcvtph2ps(this as *mut Assembler, dst.fp(), src.fp());
        true
    }
}

pub unsafe fn F16x8FmaNative_vfmadd213ph(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    src1: LiftoffRegister,
    src2: LiftoffRegister,
    src3: LiftoffRegister,
) {
    if dst.op_eq(src1) {
        Assembler::vfmadd213ph_XMMRegister(assm as *mut Assembler, dst.fp(), src2.fp(), src3.fp());
    } else if dst.op_eq(src2) {
        Assembler::vfmadd213ph_XMMRegister(assm as *mut Assembler, dst.fp(), src1.fp(), src3.fp());
    } else {
        let result: XMMRegister = if dst.op_eq(src3) { kScratchDoubleReg } else { dst.fp() };
        SharedMacroAssemblerBase::Movdqa_XMMRegister_XMMRegister(
            assm as *mut SharedMacroAssemblerBase,
            result,
            src1.fp(),
        );
        Assembler::vfmadd213ph_XMMRegister(assm as *mut Assembler, result, src2.fp(), src3.fp());
        if result.base.op_ne(dst.fp().base) {
            SharedMacroAssemblerBase::Movdqa_XMMRegister_XMMRegister(
                assm as *mut SharedMacroAssemblerBase,
                dst.fp(),
                result,
            );
        }
    }
}

pub unsafe fn F16x8FmaNative_vfnmadd213ph(
    assm: *mut LiftoffAssembler,
    dst: LiftoffRegister,
    src1: LiftoffRegister,
    src2: LiftoffRegister,
    src3: LiftoffRegister,
) {
    if dst.op_eq(src1) {
        Assembler::vfnmadd213ph_XMMRegister(assm as *mut Assembler, dst.fp(), src2.fp(), src3.fp());
    } else if dst.op_eq(src2) {
        Assembler::vfnmadd213ph_XMMRegister(assm as *mut Assembler, dst.fp(), src1.fp(), src3.fp());
    } else {
        let result: XMMRegister = if dst.op_eq(src3) { kScratchDoubleReg } else { dst.fp() };
        SharedMacroAssemblerBase::Movdqa_XMMRegister_XMMRegister(
            assm as *mut SharedMacroAssemblerBase,
            result,
            src1.fp(),
        );
        Assembler::vfnmadd213ph_XMMRegister(assm as *mut Assembler, result, src2.fp(), src3.fp());
        if result.base.op_ne(dst.fp().base) {
            SharedMacroAssemblerBase::Movdqa_XMMRegister_XMMRegister(
                assm as *mut SharedMacroAssemblerBase,
                dst.fp(),
                result,
            );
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
        if UseAvx10_1() {
            F16x8FmaNative_vfmadd213ph(this, dst, src1, src2, src3);
            return true;
        }
        if !CpuFeatures::IsSupported(F16C) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        let tmp = YMMRegister::from_code(kScratchDoubleReg.base.code() as i32);
        let tmp2 = YMMRegister::from_code(kScratchDoubleReg2.base.code() as i32);
        MacroAssembler::F16x8Qfma(this as *mut MacroAssembler, ydst, src1.fp(), src2.fp(), src3.fp(), tmp, tmp2);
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
        if UseAvx10_1() {
            F16x8FmaNative_vfnmadd213ph(this, dst, src1, src2, src3);
            return true;
        }
        if !CpuFeatures::IsSupported(F16C) {
            return false;
        }
        let ydst = YMMRegister::from_code(dst.fp().base.code() as i32);
        let tmp = YMMRegister::from_code(kScratchDoubleReg.base.code() as i32);
        let tmp2 = YMMRegister::from_code(kScratchDoubleReg2.base.code() as i32);
        MacroAssembler::F16x8Qfms(this as *mut MacroAssembler, ydst, src1.fp(), src2.fp(), src3.fp(), tmp, tmp2);
        true
    }

    #[inline]
    pub unsafe fn supports_f16_mem_access(this: *mut Self) -> bool { CpuFeatures::IsSupported(F16C) }

    #[inline]
    pub unsafe fn set_trap_on_oob_mem64(this: *mut Self, index: Register, max_index: usize, trap_label: *mut Label) {
        if is_uint31_usize(max_index) {
            Assembler::cmpq_Register_Immediate(this as *mut Assembler, index, Immediate::new(max_index as i32));
        } else {
            Assembler::movq_Register_Immediate64(
                this as *mut Assembler,
                kScratchRegister,
                Immediate64::new(max_index as isize),
            );
            Assembler::cmpq_Register_Register(this as *mut Assembler, index, kScratchRegister);
        }
        Assembler::j_Label_ptr(this as *mut Assembler, above_equal, trap_label, Label::kFar);
    }

    /// Increment a code coverage counter. Counters are per-NativeModule, not
    /// per-Isolate, and this operation is not atomic, therefore it is possible to
    /// have races.
    #[inline]
    pub unsafe fn emit_inc_i32_at(this: *mut Self, address: usize) {
        let counter_addr = kScratchRegister;
        Assembler::movq_Register_Immediate64(this as *mut Assembler, counter_addr, Immediate64::new(address as isize));
        Assembler::incl_Operand(this as *mut Assembler, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, counter_addr, 0);
            *v_1
        });
    }

    #[inline]
    pub unsafe fn StackCheck(this: *mut Self, ool_code: *mut Label) {
        Assembler::cmpq_Register_Operand(
            this as *mut Assembler,
            rsp,
            MacroAssembler::StackLimitAsOperand(this as *mut MacroAssembler, stack_limit_kind::kInterruptStackLimit),
        );
        Assembler::j_Label_ptr(this as *mut Assembler, below_equal, ool_code, Label::kFar);
    }

    #[inline]
    pub unsafe fn PushRegisters(this: *mut Self, regs: LiftoffRegList) {
        let mut gp_regs = regs.op_and(kGpCacheRegList);
        while !gp_regs.is_empty() {
            let reg = gp_regs.GetFirstRegSet();
            Assembler::pushq_Register(this as *mut Assembler, reg.gp());
            LiftoffRegList::clear_LiftoffRegister(&raw mut gp_regs, reg);
        }
        let mut fp_regs = regs.op_and(kFpCacheRegList);
        let num_fp_regs = fp_regs.GetNumRegsSet();
        if num_fp_regs != 0 {
            MacroAssembler::AllocateStackSpace(
                this as *mut MacroAssembler,
                (num_fp_regs as i32).wrapping_mul(kSimd128Size),
            );
            let mut offset: u32 = 0;
            while !fp_regs.is_empty() {
                let reg = fp_regs.GetFirstRegSet();
                SharedMacroAssemblerBase::Movdqu_Operand_XMMRegister(
                    this as *mut SharedMacroAssemblerBase,
                    {
                        rt::local!(v_1, Operand);
                        Operand::ctor_Register_i32(v_1, rsp, offset as i32);
                        *v_1
                    },
                    reg.fp(),
                );
                LiftoffRegList::clear_LiftoffRegister(&raw mut fp_regs, reg);
                offset = offset.wrapping_add(kSimd128Size as u32);
            }
        }
    }

    #[inline]
    pub unsafe fn PopRegisters(this: *mut Self, regs: LiftoffRegList) {
        let mut fp_regs = regs.op_and(kFpCacheRegList);
        let mut fp_offset: u32 = 0;
        while !fp_regs.is_empty() {
            let reg = fp_regs.GetFirstRegSet();
            SharedMacroAssemblerBase::Movdqu_XMMRegister_Operand(this as *mut SharedMacroAssemblerBase, reg.fp(), {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, fp_offset as i32);
                *v_1
            });
            LiftoffRegList::clear_LiftoffRegister(&raw mut fp_regs, reg);
            fp_offset = fp_offset.wrapping_add(kSimd128Size as u32);
        }
        if fp_offset != 0 {
            Assembler::addq_Register_Immediate(this as *mut Assembler, rsp, Immediate::new(fp_offset as i32));
        }
        let mut gp_regs = regs.op_and(kGpCacheRegList);
        let pad_gp = false;
        while !gp_regs.is_empty() {
            let reg = gp_regs.GetLastRegSet();
            Assembler::popq_Register(this as *mut Assembler, reg.gp());
            LiftoffRegList::clear_LiftoffRegister(&raw mut gp_regs, reg);
        }
        if pad_gp {
            Assembler::addq_Register_Immediate(this as *mut Assembler, rsp, Immediate::new(kSystemPointerSize));
        }
    }

    #[inline]
    pub unsafe fn RecordSpillsInSafepoint(
        this: *mut Self,
        safepoint: *mut SafepointTableBuilder_Safepoint,
        all_spills: LiftoffRegList,
        ref_spills: LiftoffRegList,
        mut spill_offset: i32,
    ) {
        let fp_spills = all_spills.op_and(kFpCacheRegList);
        let mut spill_space_size = (fp_spills.GetNumRegsSet() as i32).wrapping_mul(kSimd128Size);
        let mut gp_spills = all_spills.op_and(kGpCacheRegList);
        while !gp_spills.is_empty() {
            let reg = gp_spills.GetFirstRegSet();
            if ref_spills.has_LiftoffRegister(reg) {
                SafepointTableBuilder_Safepoint::DefineTaggedStackSlot(safepoint, spill_offset);
            }
            LiftoffRegList::clear_LiftoffRegister(&raw mut gp_spills, reg);
            spill_offset = spill_offset.wrapping_add(1);
            spill_space_size = spill_space_size.wrapping_add(kSystemPointerSize);
        }
        // Record the number of additional spill slots.
        Self::RecordOolSpillSpaceSize(this, spill_space_size);
    }

    #[inline]
    pub unsafe fn DropStackSlotsAndRet(this: *mut Self, mut num_stack_slots: u32) {
        // Like arm64's DropSlots, also drop the caller's padding slot (if any).
        num_stack_slots = AddArgumentPaddingSlots(num_stack_slots as i32) as u32;
        Assembler::ret_(this as *mut Assembler, (num_stack_slots as i32).wrapping_mul(kSystemPointerSize));
    }

    /// Execute a C call. Arguments are pushed to the stack and a pointer to this
    /// region is passed to the C function. If {out_argument_kind != kVoid},
    /// this is the return value of the C function, stored in {rets[0]}. Further
    /// outputs (specified in {sig->returns()}) are read from the buffer and stored
    /// in the remaining {rets} registers.
    #[inline]
    pub unsafe fn CallCWithStackBuffer(
        this: *mut Self,
        args: initializer_list<LiftoffVarState>,
        rets: *const LiftoffRegister,
        return_kind: ValueKind,
        out_argument_kind: ValueKind,
        stack_bytes: i32,
        ext_ref: ExternalReference,
    ) {
        MacroAssembler::AllocateStackSpace(this as *mut MacroAssembler, stack_bytes);
        let mut arg_offset: i32 = 0;
        for arg in rt::each(args.begin(), args.end()) {
            rt::local!(dst, Operand);
            Operand::ctor_Register_i32(dst, rsp, arg_offset);
            StoreToMemory(this, *dst, *arg);
            arg_offset = arg_offset.wrapping_add(value_kind_size((*arg).kind()));
        }
        // Pass a pointer to the buffer with the arguments to the C function.
        Assembler::movq_Register_Register(this as *mut Assembler, (*kCArgRegs.p())[0], rsp);
        let kNumCCallArgs: i32 = 1;
        // Now call the C function.
        MacroAssembler::PrepareCallCFunction(this as *mut MacroAssembler, kNumCCallArgs);
        MacroAssembler::CallCFunction(
            this as *mut MacroAssembler,
            ext_ref,
            kNumCCallArgs,
            set_isolate_data_slots::kYes,
            std::ptr::null_mut::<Label>(),
        );
        // Move return value to the right register.
        let mut next_result_reg = rets;
        if return_kind != kVoid {
            let kReturnReg = rax;
            if kReturnReg.base.op_ne((*next_result_reg).gp().base) {
                Self::Move(this, *next_result_reg, LiftoffRegister::new_Register(kReturnReg), return_kind);
            }
            next_result_reg = next_result_reg.add(1);
        }
        // Load potential output value from the buffer on the stack.
        if out_argument_kind != kVoid {
            LoadFromStack(
                this,
                *next_result_reg,
                {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, rsp, 0);
                    *v_1
                },
                out_argument_kind,
            );
        }
        Assembler::addq_Register_Immediate(this as *mut Assembler, rsp, Immediate::new(stack_bytes));
    }

    /// Execute a C call with arguments passed according to the C calling
    /// conventions.
    #[inline]
    pub unsafe fn CallC(this: *mut Self, args: initializer_list<LiftoffVarState>, ext_ref: ExternalReference) {
        // First, prepare the stack for the C call.
        let num_args = args.size() as i32;
        MacroAssembler::PrepareCallCFunction(this as *mut MacroAssembler, num_args);
        // Then execute the parallel register move and also move values to parameter
        // stack slots.
        let mut reg_args: i32 = 0;
        let mut stack_args: i32 = 0;
        rt::local!(parallel_move, ParallelMove);
        ParallelMove::ctor(parallel_move, this);
        let _parallel_move = rt::guard(parallel_move);
        for arg in rt::each(args.begin(), args.end()) {
            if reg_args < rt::len(kCArgRegs.p()) as i32 {
                ParallelMove::LoadIntoRegister(
                    parallel_move,
                    LiftoffRegister::new_Register(*(kCArgRegs.p() as *const Register).offset(reg_args as isize)),
                    *arg,
                );
                reg_args = reg_args.wrapping_add(1);
            } else {
                rt::local!(dst, Operand);
                Operand::ctor_Register_i32(dst, rsp, stack_args.wrapping_mul(kSystemPointerSize));
                StoreToMemory(this, *dst, *arg);
                stack_args = stack_args.wrapping_add(1);
            }
        }
        ParallelMove::Execute(parallel_move);
        // Now call the C function.
        MacroAssembler::CallCFunction(
            this as *mut MacroAssembler,
            ext_ref,
            num_args,
            set_isolate_data_slots::kYes,
            std::ptr::null_mut::<Label>(),
        );
    }

    #[inline]
    pub unsafe fn CallNativeWasmCode(this: *mut Self, addr: usize) {
        Assembler::near_call(this as *mut Assembler, addr as isize, RelocInfo::WASM_CALL);
    }

    #[inline]
    pub unsafe fn TailCallNativeWasmCode(this: *mut Self, addr: usize) {
        Assembler::near_jmp(this as *mut Assembler, addr as isize, RelocInfo::WASM_CALL);
    }

    #[inline]
    pub unsafe fn CallIndirect(this: *mut Self, call_descriptor: *mut CallDescriptor, target: Register) {
        MacroAssembler::CallWasmCodePointer(
            this as *mut MacroAssembler,
            target,
            CallDescriptor::signature_hash(call_descriptor),
            call_jump_mode::kCall,
        );
    }

    #[inline]
    pub unsafe fn TailCallIndirect(this: *mut Self, call_descriptor: *mut CallDescriptor, target: Register) {
        MacroAssembler::CallWasmCodePointer(
            this as *mut MacroAssembler,
            target,
            CallDescriptor::signature_hash(call_descriptor),
            call_jump_mode::kTailCall,
        );
    }

    #[inline]
    pub unsafe fn CallBuiltin(this: *mut Self, builtin: Builtin) {
        if builtin != builtin::WasmLiftoffFrameSetup {
            // {kWasmLiftoffFrameSetup} is called at function entry before {rbp} is
            // pushed, while {rsp} still points to the caller's return address
            // ({rsp % 16 == 8}).
        }
        // A direct call to a builtin. Just encode the builtin index. This will be
        // patched at relocation.
        Assembler::near_call(this as *mut Assembler, builtin as isize, RelocInfo::WASM_STUB_CALL);
    }

    /// Reserve space in the current frame, store address to space in {addr}.
    #[inline]
    pub unsafe fn AllocateStackSlot(this: *mut Self, addr: Register, size: u32) {
        MacroAssembler::AllocateStackSpace(this as *mut MacroAssembler, size as i32);
        Assembler::movq_Register_Register(this as *mut Assembler, addr, rsp);
    }

    #[inline]
    pub unsafe fn DeallocateStackSlot(this: *mut Self, size: u32) {
        Assembler::addq_Register_Immediate(this as *mut Assembler, rsp, Immediate::new(size as i32));
    }

    /// Instrumentation for shadow-stack-compatible OSR on x64.
    #[inline]
    pub unsafe fn MaybeOSR(this: *mut Self) {
        Assembler::cmpq_Operand_Immediate(this as *mut Assembler, *kOSRTargetSlot.p(), Immediate::new(0));
        Assembler::j(
            this as *mut Assembler,
            not_equal,
            builtin::WasmOnStackReplace as usize,
            RelocInfo::WASM_STUB_CALL,
        );
    }

    #[inline]
    pub unsafe fn AssertOSREmpty(this: *mut Self) {
        if FlagValues::debug_code.to_bool() {
            Assembler::cmpq_Operand_Immediate(this as *mut Assembler, *kOSRTargetSlot.p(), Immediate::new(0));
            MacroAssembler::Check(this as *mut MacroAssembler, equal, abort_reason::kOSREmptyCheckFailed);
        }
    }
}

impl LiftoffStackSlots {
    #[inline]
    pub unsafe fn Construct(this: *mut Self, param_slots: i32) {
        Self::SortInPushOrder(this);
        // With V8_X64_16BYTE_STACK_ALIGNMENT, the outgoing argument area must be an
        // even number of slots so that rsp is still 16-byte aligned at the call.
        // Like arm64 (which claims RoundUp(param_slots, 2)), the padding slot sits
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
        // CodeGenerator::AssembleReturn), like on arm64.
        let mut last_stack_slot = AddArgumentPaddingSlots(param_slots);
        for slot in rt::each(
            SmallVector_Slot_8::begin(&raw mut (*this).slots_),
            SmallVector_Slot_8::end(&raw mut (*this).slots_),
        ) {
            let stack_slot = (*slot).dst_slot_;
            let stack_decrement = last_stack_slot.wrapping_sub(stack_slot).wrapping_mul(kSystemPointerSize);
            last_stack_slot = stack_slot;
            let src = &raw const (*slot).src_;
            match (*src).loc() {
                LiftoffVarState::kStack => {
                    if (*src).kind() == kI32 {
                        MacroAssembler::AllocateStackSpace(
                            (*this).asm_ as *mut MacroAssembler,
                            stack_decrement.wrapping_sub(kSystemPointerSize),
                        );
                        // Load i32 values to a register first to ensure they are zero
                        // extended.
                        Assembler::movl_Register_Operand(
                            (*this).asm_ as *mut Assembler,
                            kScratchRegister,
                            GetStackSlot((*slot).src_offset_ as i32),
                        );
                        Assembler::pushq_Register((*this).asm_ as *mut Assembler, kScratchRegister);
                    } else if (*src).kind() == kS128 {
                        MacroAssembler::AllocateStackSpace(
                            (*this).asm_ as *mut MacroAssembler,
                            stack_decrement.wrapping_sub(kSimd128Size),
                        );
                        // Since offsets are subtracted from sp, we need a smaller offset to
                        // push the top of a s128 value.
                        Assembler::pushq(
                            (*this).asm_ as *mut Assembler,
                            GetStackSlot((*slot).src_offset_.wrapping_sub(8) as i32),
                        );
                        Assembler::pushq((*this).asm_ as *mut Assembler, GetStackSlot((*slot).src_offset_ as i32));
                    } else {
                        MacroAssembler::AllocateStackSpace(
                            (*this).asm_ as *mut MacroAssembler,
                            stack_decrement.wrapping_sub(kSystemPointerSize),
                        );
                        // For all other types, just push the whole (8-byte) stack slot.
                        // This is also ok for f32 values (even though we copy 4 uninitialized
                        // bytes), because f32 and f64 values are clearly distinguished in
                        // Turbofan, so the uninitialized bytes are never accessed.
                        Assembler::pushq((*this).asm_ as *mut Assembler, GetStackSlot((*slot).src_offset_ as i32));
                    }
                }
                LiftoffVarState::kRegister => {
                    let pushed: i32 = if (*src).kind() == kS128 { kSimd128Size } else { kSystemPointerSize };
                    push((*this).asm_, (*src).reg(), (*src).kind(), stack_decrement.wrapping_sub(pushed));
                }
                LiftoffVarState::kIntConst => {
                    MacroAssembler::AllocateStackSpace(
                        (*this).asm_ as *mut MacroAssembler,
                        stack_decrement.wrapping_sub(kSystemPointerSize),
                    );
                    Assembler::pushq_Immediate((*this).asm_ as *mut Assembler, Immediate::new((*src).i32_const()));
                }
                _ => {}
            }
        }
    }
}
