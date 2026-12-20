// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/liftoff-assembler-inl.h, src/wasm/baseline/liftoff-assembler.cc, src/wasm/baseline/liftoff-assembler.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::{kHeapObjectTag, kSmiTagSize};
use crate::lib::__algorithm::sort::sort_Slot_ptr_Lambda;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__memory::unique_ptr::unique_ptr_AssemblerBuffer;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{dec, hex};
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::memory::{Free, Malloc};
use crate::src::base::small_vector::{
    base_SmallVector_cb3a9, base_SmallVector_fb147, base_kInlineSize_d7631, base_kInlineSize_ff5f3,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{
    base_VectorOf_T_usize_249_128b5, base_VectorOf_T_usize_249_a1b3f, base_Vector_02473, base_Vector_d161b,
};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, builtin_call_jump_mode};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::register::AddArgumentPaddingSlots;
use crate::src::codegen::safepoint_table::SafepointTableBuilder_Safepoint;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, kEqual, kGreaterThan, kGreaterThanEqual, kLessThan, kLessThanEqual, kNotEqual,
    kUnsignedGreaterThan, kUnsignedGreaterThanEqual, kUnsignedLessThan, kUnsignedLessThanEqual,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{Register, kReturnRegister0, kWasmImplicitArgRegister, no_reg};
use crate::src::common::globals::{WasmCodePointer, kInt32Size, kSystemPointerSize, kTaggedSize, kUInt32Size};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::copies::base::iterator::Reversed_970c;
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::code_sandboxing_mode::CodeSandboxingMode;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::baseline::liftoff_bailout_reasons::{LiftoffBailoutReason, kNoReason};
use crate::src::wasm::baseline::liftoff_register::{
    GetCacheRegList, LiftoffRegList, LiftoffRegister, RegClass, RegPairHalf, kAfterMaxLiftoffRegCode, kFpCacheRegList,
    kFpReg, kFpRegPair, kGpCacheRegList, kGpReg, kGpRegPair, kHasIndependentSimd128Regs, kHighWord, kLowWord,
    kNeedI64RegPair, kNeedS128RegPair, kSimd128Reg, needs_fp_reg_pair, needs_gp_reg_pair, op_shl_LiftoffRegister,
    reg_class_for,
};
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::baseline::parallel_move::ParallelMove;
use crate::src::wasm::value_type::{LoadType, StoreType, ValueKind, ValueType, is_reference, kI32, kI64, kRef, name};
use crate::src::wasm::wasm_linkage::{kFpReturnRegisters, kGpParamRegisters, kGpReturnRegisters, kSimd128ReturnRegisters};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneVector};

impl LiftoffAssembler {
    // Include the non-inl header before the rest of the headers.

    // Include platform specific implementation.

    #[inline(always)]
    pub unsafe fn NextSpillOffset_i32(kind: ValueKind, top_spill_offset: i32) -> i32 {
        let mut offset = top_spill_offset.wrapping_add(Self::SlotSizeForType(kind));
        if Self::NeedsAlignment(kind) {
            offset = RoundUp_i32(offset, Self::SlotSizeForType(kind) as isize);
        }
        offset
    }

    #[inline(always)]
    pub unsafe fn NextSpillOffset(this: *mut Self, kind: ValueKind) -> i32 {
        Self::NextSpillOffset_i32(kind, Self::TopSpillOffset(this))
    }

    #[inline]
    pub unsafe fn TopSpillOffset(this: *const Self) -> i32 {
        if base_SmallVector_cb3a9::<LiftoffVarState, 16>::empty(&raw const (*this).cache_state_.stack_state.base) {
            Self::StaticStackFrameSize()
        } else {
            (*base_SmallVector_cb3a9::<LiftoffVarState, 16>::back_const(
                &raw const (*this).cache_state_.stack_state.base,
            ))
            .offset()
        }
    }

    #[inline]
    pub unsafe fn PushRegister(this: *mut Self, mut kind: ValueKind, mut reg: LiftoffRegister) {
        LiftoffAssembler_CacheState::inc_used(&raw mut (*this).cache_state_, reg);
        base_SmallVector_cb3a9::<LiftoffVarState, 16>::emplace_back_ValueKind_ref_LiftoffRegister_ref_i32_ref_219(
            &raw mut (*this).cache_state_.stack_state.base,
            &raw mut kind,
            &raw mut reg,
            &mut Self::NextSpillOffset(this, kind),
        );
    }

    /// Assumes that the exception is in {kReturnRegister0}. This is where the
    /// exception is stored by the unwinder after a throwing call.
    #[inline]
    pub unsafe fn PushException(this: *mut Self) {
        let mut reg = LiftoffRegister::new_Register(kReturnRegister0);
        // This is used after a call, so {kReturnRegister0} is not used yet.
        LiftoffAssembler_CacheState::inc_used(&raw mut (*this).cache_state_, reg);
        base_SmallVector_cb3a9::<LiftoffVarState, 16>::emplace_back_ValueKind_ref_LiftoffRegister_ref_i32_ref_219(
            &raw mut (*this).cache_state_.stack_state.base,
            &mut kRef,
            &raw mut reg,
            &mut Self::NextSpillOffset(this, kRef),
        );
    }

    #[inline]
    pub unsafe fn PushConstant(this: *mut Self, mut kind: ValueKind, mut i32_const: i32) {
        base_SmallVector_cb3a9::<LiftoffVarState, 16>::emplace_back_ValueKind_ref_i32_ref_i32(
            &raw mut (*this).cache_state_.stack_state.base,
            &raw mut kind,
            &raw mut i32_const,
            &mut Self::NextSpillOffset(this, kind),
        );
    }

    #[inline]
    pub unsafe fn PushStack(this: *mut Self, mut kind: ValueKind) {
        base_SmallVector_cb3a9::<LiftoffVarState, 16>::emplace_back_ValueKind_ref_i32_ref_219(
            &raw mut (*this).cache_state_.stack_state.base,
            &raw mut kind,
            &mut Self::NextSpillOffset(this, kind),
        );
    }

    /// Load a non-register cache slot to a given (fixed) register.
    #[inline]
    pub unsafe fn LoadToFixedRegister(this: *mut Self, slot: LiftoffVarState, reg: LiftoffRegister) {
        if slot.is_const() {
            Self::LoadConstant(this, reg, LiftoffVarState::constant(&raw const slot));
        } else {
            Self::Fill(this, reg, slot.offset(), slot.kind());
        }
    }

    #[inline]
    pub unsafe fn PopToFixedRegister(this: *mut Self, reg: LiftoffRegister) {
        let slot = *base_SmallVector_cb3a9::<LiftoffVarState, 16>::back(&raw mut (*this).cache_state_.stack_state.base);
        base_SmallVector_cb3a9::<LiftoffVarState, 16>::pop_back(&raw mut (*this).cache_state_.stack_state.base, 1);
        if slot.is_reg() {
            LiftoffAssembler_CacheState::dec_used(&raw mut (*this).cache_state_, slot.reg());
            if slot.reg().op_eq(reg) {
                return;
            }
            if LiftoffAssembler_CacheState::is_used(&raw const (*this).cache_state_, reg) {
                Self::SpillRegister(this, reg);
            }
            Self::Move(this, reg, slot.reg(), slot.kind());
            return;
        }
        if LiftoffAssembler_CacheState::is_used(&raw const (*this).cache_state_, reg) {
            Self::SpillRegister(this, reg);
        }
        Self::LoadToFixedRegister(this, slot, reg);
    }

    #[inline]
    pub unsafe fn LoadSmiAsInt32(this: *mut Self, dst: LiftoffRegister, src_addr: Register, offset: i32) {
        Self::Load(
            this,
            dst,
            src_addr,
            no_reg,
            offset as usize,
            LoadType::new(LoadType::kI32Load),
            std::ptr::null_mut::<u32>(),
            false,
            false,
            false,
        );
        Self::emit_i32_sari(this, dst.gp(), dst.gp(), kSmiTagSize);
    }

    #[inline]
    pub unsafe fn LoadCodePointer(this: *mut Self, dst: Register, src_addr: Register, field_offset: i32) {
        Self::Load(
            this,
            LiftoffRegister::new_Register(dst),
            src_addr,
            no_reg,
            field_offset.wrapping_sub(kHeapObjectTag) as usize,
            LoadType::new(LoadType::kI32Load),
            std::ptr::null_mut::<u32>(),
            false,
            false,
            false,
        );
    }

    #[inline]
    pub unsafe fn emit_ptrsize_add(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        Self::emit_i64_add(
            this,
            LiftoffRegister::new_Register(dst),
            LiftoffRegister::new_Register(lhs),
            LiftoffRegister::new_Register(rhs),
        );
    }

    #[inline]
    pub unsafe fn emit_ptrsize_sub(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        Self::emit_i64_sub(
            this,
            LiftoffRegister::new_Register(dst),
            LiftoffRegister::new_Register(lhs),
            LiftoffRegister::new_Register(rhs),
        );
    }

    #[inline]
    pub unsafe fn emit_ptrsize_shri(this: *mut Self, dst: Register, src: Register, amount: i32) {
        Self::emit_i64_shri(this, LiftoffRegister::new_Register(dst), LiftoffRegister::new_Register(src), amount);
    }

    #[inline]
    pub unsafe fn emit_ptrsize_addi(this: *mut Self, dst: Register, lhs: Register, imm: isize) {
        Self::emit_i64_addi(this, LiftoffRegister::new_Register(dst), LiftoffRegister::new_Register(lhs), imm);
    }

    #[inline]
    pub unsafe fn emit_ptrsize_muli(this: *mut Self, dst: Register, lhs: Register, imm: i32) {
        Self::emit_i64_muli(this, LiftoffRegister::new_Register(dst), LiftoffRegister::new_Register(lhs), imm);
    }

    #[inline]
    pub unsafe fn bailout(this: *mut Self, reason: LiftoffBailoutReason, detail: *const i8) {
        if (*this).bailout_reason_ != kNoReason {
            return;
        }
        (*this).bailout_reason_ = reason;
        (*this).bailout_detail_ = detail;
    }

    #[inline]
    pub unsafe fn LoadMemoryStart(this: *mut Self, dst: Register, instance_data: Register, mem_index: i32) {
        if mem_index == 0 {
            Self::LoadFromInstance(
                this,
                dst,
                instance_data,
                WasmTrustedInstanceData::kMemory0StartOffset as i32,
                size_of::<usize>() as i32,
            );
        } else {
            Self::LoadProtectedPointer(
                this,
                dst,
                instance_data,
                WasmTrustedInstanceData::kProtectedMemoryBasesAndSizesOffset as i32,
            );
            let buffer_offset = TrustedByteArray::OffsetOfDataStart_TrustedFixedAddressArray()
                .wrapping_sub(kHeapObjectTag)
                .wrapping_add(kSystemPointerSize.wrapping_mul(mem_index).wrapping_mul(2));
            Self::LoadFullPointer(this, dst, dst, buffer_offset);
        }
    }

    #[inline]
    pub unsafe fn RestoreCachedRegisters(
        this: *mut Self,
        mut instance_data: Register,
        mut reload_instance_data: bool,
        mem_start: Register,
        reload_mem_start: bool,
        mem_index: i32,
    ) {
        if reload_mem_start && instance_data.base.op_eq(no_reg.base) {
            // If there is no instance data available, load it first into the mem_start
            // register.
            instance_data = mem_start;
            reload_instance_data = true;
        }
        if reload_instance_data {
            Self::LoadInstanceDataFromFrame(this, instance_data);
        }
        if reload_mem_start {
            Self::LoadMemoryStart(this, mem_start, instance_data, mem_index);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterReuseMap {
    /// {map_} holds pairs of <src, dst>.
    pub map_: base_SmallVector_fb147<LiftoffRegister, 8>,
}

impl rt::Destroy for RegisterReuseMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegisterReuseMap) { RegisterReuseMap::dtor(this) }
}

impl RegisterReuseMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <base_SmallVector_fb147<LiftoffRegister, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).map_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<LiftoffRegister, 8>>::base_dtor_3888b(&raw mut (*this).map_);
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, mut src: LiftoffRegister, mut dst: LiftoffRegister) {
        let previous = Self::Lookup(this, src);
        if previous.__Cr_to_bool_const_b2e93() {
            return;
        }
        <base_SmallVector_fb147<LiftoffRegister, 8>>::emplace_back_LiftoffRegister_ref(
            &raw mut (*this).map_,
            &raw mut src,
        );
        <base_SmallVector_fb147<LiftoffRegister, 8>>::emplace_back_LiftoffRegister_ref(
            &raw mut (*this).map_,
            &raw mut dst,
        );
    }

    #[inline]
    pub unsafe fn Lookup(this: *mut Self, src: LiftoffRegister) -> __Cr_optional_15d95<LiftoffRegister> {
        let mut it = <base_SmallVector_fb147<LiftoffRegister, 8>>::begin(&raw mut (*this).map_);
        let end = <base_SmallVector_fb147<LiftoffRegister, 8>>::end(&raw mut (*this).map_);
        while it != end {
            if (*it).is_gp_pair() == src.is_gp_pair() && (*it).is_fp_pair() == src.is_fp_pair() && (*it).op_eq(src) {
                return __Cr_optional_15d95::<LiftoffRegister>::__Cr_new_T_389_124fd(*it.add(1));
            }
            it = it.add(2);
        }
        __Cr_optional_15d95::<LiftoffRegister>::__Cr_new_0c043()
    }
}

pub type MergeKeepStackSlots = bool;
pub const kKeepStackSlots: MergeKeepStackSlots = true;
pub const kTurnStackSlotsIntoRegisters: MergeKeepStackSlots = false;

pub type MergeAllowConstants = bool;
pub const kConstantsAllowed: MergeAllowConstants = true;
pub const kConstantsNotAllowed: MergeAllowConstants = false;

pub type MergeAllowRegisters = bool;
pub const kRegistersAllowed: MergeAllowRegisters = true;
pub const kRegistersNotAllowed: MergeAllowRegisters = false;

pub type ReuseRegisters = bool;
pub const kReuseRegisters: ReuseRegisters = true;
pub const kNoReuseRegisters: ReuseRegisters = false;

/// {InitMergeRegion} is a helper used by {MergeIntoNewState} to initialize
/// a part of the target stack ([target, target+count]) from [source,
/// source+count]. The parameters specify how to initialize the part. The goal is
/// to set up the region such that later merges (via {MergeStackWith} /
/// {MergeFullStackWith} can successfully transfer their values to this new
/// state.
pub unsafe fn InitMergeRegion(
    target_state: *mut LiftoffAssembler_CacheState,
    mut source: *const LiftoffVarState,
    mut target: *mut LiftoffVarState,
    count: u32,
    keep_stack_slots: MergeKeepStackSlots,
    allow_constants: MergeAllowConstants,
    allow_registers: MergeAllowRegisters,
    reuse_registers: ReuseRegisters,
    used_regs: LiftoffRegList,
    mut new_stack_offset: i32,
    parallel_move: *mut ParallelMove,
) {
    rt::local!(register_reuse_map, RegisterReuseMap);
    RegisterReuseMap::ctor(register_reuse_map);
    let _register_reuse_map = rt::guard(register_reuse_map);
    let source_end = source.offset(count as isize);
    while source < source_end {
        'next: {
            if (*source).is_stack() && keep_stack_slots {
                *target = *source;
                // If {new_stack_offset} is set, we want to recompute stack offsets for
                // the region we are initializing such that they are contiguous. If
                // {new_stack_offset} is zero (which is an illegal stack offset), we just
                // keep the source offsets.
                if new_stack_offset != 0 {
                    new_stack_offset = LiftoffAssembler::NextSpillOffset_i32((*source).kind(), new_stack_offset);
                    if new_stack_offset != (*source).offset() {
                        LiftoffVarState::set_offset(target, new_stack_offset);
                        ParallelMove::TransferToStack(parallel_move, new_stack_offset, source);
                    }
                }
                break 'next;
            }
            if (*source).is_const() && allow_constants {
                *target = *source;
                break 'next;
            }
            let mut reg = __Cr_optional_15d95::<LiftoffRegister>::__Cr_new_0c043();
            let mut needs_reg_transfer = true;
            if allow_registers {
                // First try: Keep the same register, if it's free.
                if (*source).is_reg() && LiftoffAssembler_CacheState::is_free(target_state, (*source).reg()) {
                    __Cr_optional_15d95::<LiftoffRegister>::__Cr_op_assign_T_444_1bbeb(&raw mut reg, (*source).reg());
                    needs_reg_transfer = false;
                }
                // Second try: Use the same register we used before (if we reuse
                // registers).
                if !reg.__Cr_to_bool_const_b2e93() && reuse_registers {
                    reg = RegisterReuseMap::Lookup(register_reuse_map, (*source).reg());
                }
                // Third try: Use any free register.
                let rc = reg_class_for((*source).kind());
                if !reg.__Cr_to_bool_const_b2e93()
                    && LiftoffAssembler_CacheState::has_unused_register_RegClass(target_state, rc, used_regs)
                {
                    __Cr_optional_15d95::<LiftoffRegister>::__Cr_op_assign_T_444_1bbeb(
                        &raw mut reg,
                        LiftoffAssembler_CacheState::unused_register(target_state, rc, used_regs),
                    );
                }
            }
            // See above: Recompute the stack offset if requested.
            let mut target_offset = (*source).offset();
            if new_stack_offset != 0 {
                new_stack_offset = LiftoffAssembler::NextSpillOffset_i32((*source).kind(), new_stack_offset);
                target_offset = new_stack_offset;
            }
            if reg.__Cr_to_bool_const_b2e93() {
                if needs_reg_transfer {
                    ParallelMove::LoadIntoRegister(
                        parallel_move,
                        *__Cr_optional_15d95::<LiftoffRegister>::__Cr_op_deref_67575(&raw mut reg),
                        *source,
                    );
                }
                if reuse_registers {
                    RegisterReuseMap::Add(
                        register_reuse_map,
                        (*source).reg(),
                        *__Cr_optional_15d95::<LiftoffRegister>::__Cr_op_deref_67575(&raw mut reg),
                    );
                }
                LiftoffAssembler_CacheState::inc_used(
                    target_state,
                    *__Cr_optional_15d95::<LiftoffRegister>::__Cr_op_deref_67575(&raw mut reg),
                );
                *target = LiftoffVarState::new_LiftoffRegister(
                    (*source).kind(),
                    *__Cr_optional_15d95::<LiftoffRegister>::__Cr_op_deref_67575(&raw mut reg),
                    target_offset,
                );
            } else {
                // No free register; make this a stack slot.
                *target = LiftoffVarState::new((*source).kind(), target_offset);
                ParallelMove::TransferToStack(parallel_move, target_offset, source);
            }
        }
        source = source.add(1);
        target = target.add(1);
    }
}

impl LiftoffAssembler {
    /// These methods handle control-flow merges. {MergeIntoNewState} is used to
    /// generate a new {CacheState} for a merge point, and also emits code to
    /// transfer values from the current state to the new merge state.
    /// {MergeFullStackWith} and {MergeStackWith} then later generate the code for
    /// more merges into an existing state.
    pub unsafe fn MergeIntoNewState(
        ret: *mut LiftoffAssembler_CacheState,
        this: *mut Self,
        num_locals: u32,
        arity: u32,
        stack_depth: u32,
        ignore_locals: LiftoffAssembler_IgnoreLocals,
    ) {
        LiftoffAssembler_CacheState::ctor(ret, Self::zone(this));
        // The source state looks like this:
        // |------locals------|---(stack prefix)---|--(discarded)--|----merge----|
        //  <-- num_locals --> <-- stack_depth  -->                 <-- arity -->
        //
        // We compute the following target state from it:
        // |------locals------|---(stack prefix)----|----merge----|
        //  <-- num_locals --> <-- stack_depth   --> <-- arity -->
        //
        // The target state will have dropped the "(discarded)" region, and the
        // "locals" and "merge" regions have been modified to avoid any constants and
        // avoid duplicate register uses. This ensures that later merges can
        // successfully transfer into the target state.
        // The "stack prefix" region will be identical for any source that merges into
        // that state.

        if (*this).cache_state_.cached_instance_data.base.op_ne(no_reg.base) {
            LiftoffAssembler_CacheState::SetInstanceCacheRegister(ret, (*this).cache_state_.cached_instance_data);
        }
        if (*this).cache_state_.cached_mem_start.base.op_ne(no_reg.base) {
            LiftoffAssembler_CacheState::SetMemStartCacheRegister(
                ret,
                (*this).cache_state_.cached_mem_start,
                (*this).cache_state_.cached_mem_index,
            );
        }
        let effective_num_locals: u32 = if ignore_locals == Self::kIgnoreLocals { 0 } else { num_locals };
        let target_height = effective_num_locals.wrapping_add(stack_depth).wrapping_add(arity);
        // Can't copy more values than we have. If this fails, you may have passed
        // a {stack_depth} that includes locals.
        base_SmallVector_cb3a9::<LiftoffVarState, 16>::resize_no_init(
            &raw mut (*ret).stack_state.base,
            target_height as usize,
        );
        let source_begin =
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::data(&raw mut (*this).cache_state_.stack_state.base)
                as *const LiftoffVarState;
        let target_begin = base_SmallVector_cb3a9::<LiftoffVarState, 16>::data(&raw mut (*ret).stack_state.base);
        // Compute the starts of the different regions, for source and target (see
        // pictograms above).
        let locals_source = source_begin;
        let stack_prefix_source = source_begin.offset(num_locals as isize);
        let discarded_source = stack_prefix_source.offset(stack_depth as isize);
        let merge_source =
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::end(&raw mut (*this).cache_state_.stack_state.base)
                .offset((arity as isize).wrapping_neg()) as *const LiftoffVarState;
        let locals_target = target_begin;
        let stack_prefix_target = target_begin.offset(effective_num_locals as isize);
        let merge_target = target_begin.offset(effective_num_locals as isize).offset(stack_depth as isize);
        // Try to keep locals and the merge region in their registers. Registers used
        // multiple times need to be copied to another free register. Compute the list
        // of used registers.
        let mut used_regs = LiftoffRegList::new();
        let range_1 = base_VectorOf_T_usize_249_128b5::<LiftoffVarState>(locals_source, effective_num_locals as usize);
        for src in rt::each(range_1.begin(), range_1.end()) {
            if (*src).is_reg() {
                LiftoffRegList::set_LiftoffRegister(&raw mut used_regs, (*src).reg());
            }
        }
        // If there is more than one operand in the merge region, a stack-to-stack
        // move can interfere with a register reload, which would not be handled
        // correctly by the ParallelMove. To avoid this, spill all registers in
        // this region.
        let allow_registers: MergeAllowRegisters = if arity <= 1 { kRegistersAllowed } else { kRegistersNotAllowed };
        if allow_registers {
            let range_2 = base_VectorOf_T_usize_249_128b5::<LiftoffVarState>(merge_source, arity as usize);
            for src in rt::each(range_2.begin(), range_2.end()) {
                if (*src).is_reg() {
                    LiftoffRegList::set_LiftoffRegister(&raw mut used_regs, (*src).reg());
                }
            }
        }
        rt::local!(parallel_move, ParallelMove);
        ParallelMove::ctor(parallel_move, this);
        let _parallel_move = rt::guard(parallel_move);
        // The merge region is often empty, hence check for this before doing any
        // work (even though not needed for correctness).
        if arity != 0 {
            // Initialize the merge region. If this region moves, try to turn stack
            // slots into registers since we need to load the value anyways.
            let keep_merge_stack_slots: MergeKeepStackSlots =
                if target_height == LiftoffAssembler_CacheState::stack_height(&raw const (*this).cache_state_) {
                    kKeepStackSlots
                } else {
                    kTurnStackSlotsIntoRegisters
                };
            // Shift spill offsets down to keep slots contiguous. We place the merge
            // region right after the "stack prefix", if it exists.
            let merge_region_stack_offset: i32 = if discarded_source == source_begin {
                Self::StaticStackFrameSize()
            } else {
                (*discarded_source.offset(-1)).offset()
            };
            InitMergeRegion(
                ret,
                merge_source,
                merge_target,
                arity,
                keep_merge_stack_slots,
                kConstantsNotAllowed,
                allow_registers,
                kNoReuseRegisters,
                used_regs,
                merge_region_stack_offset,
                parallel_move,
            );
        }
        // Initialize the locals region. Here, stack slots stay stack slots (because
        // they do not move). Try to keep register in registers, but avoid duplicates.
        if effective_num_locals != 0 {
            InitMergeRegion(
                ret,
                locals_source,
                locals_target,
                effective_num_locals,
                kKeepStackSlots,
                kConstantsNotAllowed,
                kRegistersAllowed,
                kNoReuseRegisters,
                used_regs,
                0,
                parallel_move,
            );
        }
        // Consistency check: All the {used_regs} are really in use now.
        // Last, initialize the "stack prefix" region. Here, constants are allowed,
        // but registers which are already used for the merge region or locals must be
        // moved to other registers or spilled. If a register appears twice in the
        // source region, ensure to use the same register twice in the target region.
        if stack_depth != 0 {
            InitMergeRegion(
                ret,
                stack_prefix_source,
                stack_prefix_target,
                stack_depth,
                kKeepStackSlots,
                kConstantsAllowed,
                kRegistersAllowed,
                kReuseRegisters,
                used_regs,
                0,
                parallel_move,
            );
        }
    }
}

impl LiftoffAssembler_CacheState {
    pub unsafe fn Steal(this: *mut Self, source: *mut Self) {
        // Just use the move assignment operator.
        Self::wasm_op_assign_CacheState_ref_29966(this, source);
    }

    pub unsafe fn Split(this: *mut Self, source: *const Self) {
        // Call the private copy assignment operator.
        Self::wasm_op_assign_CacheState_ref_4e0b0(this, source);
    }
}

pub unsafe fn GetSafepointIndexForStackSlot(slot: LiftoffVarState) -> i32 {
    // index = 0 is for the stack slot at 'fp + kFixedFrameSizeAboveFp -
    // kSystemPointerSize', the location of the current stack slot is 'fp -
    // slot.offset()'. The index we need is therefore '(fp +
    // kFixedFrameSizeAboveFp - kSystemPointerSize) - (fp - slot.offset())' =
    // 'slot.offset() + kFixedFrameSizeAboveFp - kSystemPointerSize'.
    // Concretely, the index of the first stack slot is '4'.
    slot.offset().wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp).wrapping_sub(kSystemPointerSize)
        / kSystemPointerSize
}

impl LiftoffAssembler_CacheState {
    /// Generates two lists of locations that contain references. {slots}
    /// contains the indices of slots on the value stack that contain references.
    /// {spills} contains all registers that contain references. The
    /// {spill_location} defines where register values will be spilled for a
    /// function call within the out-of-line code. {kStackSlots} means that the
    /// values in the registers will be written back to their stack slots.
    /// {kTopOfStack} means that the registers will be spilled on the stack with
    /// a {push} instruction.
    pub unsafe fn GetTaggedSlotsForOOLCode(
        this: *mut Self,
        slots: *mut ZoneVector<i32>,
        spills: *mut LiftoffRegList,
        spill_location: LiftoffAssembler_CacheState_SpillLocation,
    ) {
        for slot in rt::each(
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::begin(&raw mut (*this).stack_state.base),
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::end(&raw mut (*this).stack_state.base),
        ) {
            if !is_reference((*slot).kind()) {
                continue;
            }
            if spill_location == liftoff_assembler_cache_state_spill_location::kTopOfStack && (*slot).is_reg() {
                // Registers get spilled just before the call to the runtime. In {spills}
                // we store which of the spilled registers contain references, so that we
                // can add the spill slots to the safepoint.
                LiftoffRegList::set_LiftoffRegister(spills, (*slot).reg());
                continue;
            }
            ZoneVector::<i32>::internal_push_back_T_ed28d(slots, &mut GetSafepointIndexForStackSlot(*slot));
        }
        if spill_location == liftoff_assembler_cache_state_spill_location::kTopOfStack
            && (*this).cached_instance_data.base.op_ne(no_reg.base)
        {
            LiftoffRegList::set_LiftoffRegister(spills, LiftoffRegister::new_Register((*this).cached_instance_data));
        }
    }

    pub unsafe fn DefineSafepoint(this: *mut Self, safepoint: *mut SafepointTableBuilder_Safepoint) {
        // Go in reversed order to set the higher bits first; this avoids cost for
        // growing the underlying bitvector.
        let range_1 = Reversed_970c(&raw mut (*this).stack_state);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<LiftoffVarState>(begin_1, end_1) {
            'next: {
                let slot = begin_1.__Cr_op_deref_const_71233() as *const LiftoffVarState;
                if is_reference((*slot).kind()) {
                    // TODO(v8:14422): References that are not on the stack now will get lost
                    // at the moment. Once v8:14422 is resolved, this `continue` should be
                    // revisited and potentially updated to a DCHECK.
                    if !(*slot).is_stack() {
                        break 'next;
                    }
                    SafepointTableBuilder_Safepoint::DefineTaggedStackSlot(
                        safepoint,
                        GetSafepointIndexForStackSlot(*slot),
                    );
                }
            }
            reverse_iterator::<*mut LiftoffVarState>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
    }

    pub unsafe fn DefineSafepointWithCalleeSavedRegisters(
        this: *mut Self,
        safepoint: *mut SafepointTableBuilder_Safepoint,
    ) {
        for slot in rt::each(
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::begin(&raw mut (*this).stack_state.base),
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::end(&raw mut (*this).stack_state.base),
        ) {
            if !is_reference((*slot).kind()) {
                continue;
            }
            if (*slot).is_stack() {
                SafepointTableBuilder_Safepoint::DefineTaggedStackSlot(safepoint, GetSafepointIndexForStackSlot(*slot));
            } else {
                SafepointTableBuilder_Safepoint::DefineTaggedRegister(safepoint, (*slot).reg().gp().base.code() as i32);
            }
        }
        if (*this).cached_instance_data.base.op_ne(no_reg.base) {
            SafepointTableBuilder_Safepoint::DefineTaggedRegister(
                safepoint,
                (*this).cached_instance_data.base.code() as i32,
            );
        }
    }
}

impl LiftoffAssembler {
    pub unsafe fn GetTotalFrameSlotCountForGC(this: *const Self) -> i32 {
        // The GC does not care about the actual number of spill slots, just about
        // the number of references that could be there in the spilling area. Note
        // that the offset of the first spill slot is kSystemPointerSize and not
        // '0'. Therefore we don't have to add '+1' here.
        (*this)
            .max_used_spill_offset_
            .wrapping_add(CommonFrameConstants::kFixedFrameSizeAboveFp)
            .wrapping_add((*this).ool_spill_space_size_)
            / kSystemPointerSize
    }

    pub unsafe fn OolSpillCount(this: *const Self) -> i32 { (*this).ool_spill_space_size_ / kSystemPointerSize }
}

pub unsafe fn DefaultLiftoffOptions() -> AssemblerOptions {
    AssemblerOptions {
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
        is_wasm: true,
    }
}

impl LiftoffAssembler {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, mut buffer: unique_ptr_AssemblerBuffer) {
        let _buffer = rt::guard(&raw mut buffer);
        MacroAssembler::ctor_variant_Zone_ptr_AccountingAllocator_ptr_Assemb(
            this as *mut MacroAssembler,
            variant_Zone_ptr_AccountingAllocator_ptr::__Cr_new_T_1199_190ad(zone),
            DefaultLiftoffOptions(),
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(false),
            unique_ptr_AssemblerBuffer::new(&raw mut buffer),
        );
        (*this).base.base.vptr = &raw const LiftoffAssembler_VTABLE.0.0.slots as *const rt::Table;
        (*this).num_locals_ = 0;
        LiftoffAssembler_CacheState::ctor(&raw mut (*this).cache_state_, zone);
        (*this).max_used_spill_offset_ = Self::StaticStackFrameSize();
        (*this).ool_spill_space_size_ = 0;
        (*this).max_pushed_argument_slots_ = 0;
        (*this).bailout_reason_ = kNoReason;
        (*this).bailout_detail_ = std::ptr::null::<i8>();
        MacroAssemblerBase::set_abort_hard(this as *mut MacroAssemblerBase, true); // Avoid calls to Abort.
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const LiftoffAssembler_VTABLE.0.0.slots as *const rt::Table;
        if (*this).num_locals_ > Self::kInlineLocalKinds {
            Free(*(*this).more_local_kinds_() as *mut rt::c_void);
        }
        MacroAssembler::dtor(this as *mut MacroAssembler);
    }

    /// Slow path called for the method above.
    #[inline(never)]
    pub unsafe fn LoadToRegister_Slow(
        this: *mut Self,
        slot: LiftoffVarState,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        let reg = Self::GetUnusedRegister_RegClass_LiftoffRegList(this, reg_class_for(slot.kind()), pinned);
        Self::LoadToFixedRegister(this, slot, reg);
        reg
    }

    pub unsafe fn LoadI64HalfIntoRegister(
        this: *mut Self,
        slot: LiftoffVarState,
        half: RegPairHalf,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        if slot.is_reg() {
            return if half == kLowWord { slot.reg().low() } else { slot.reg().high() };
        }
        let dst = Self::GetUnusedRegister_RegClass_LiftoffRegList(this, kGpReg, pinned);
        if slot.is_stack() {
            Self::FillI64Half(this, dst.gp(), slot.offset(), half);
            return dst;
        }
        let half_word = if half == kLowWord {
            WasmValue::to_i64(&LiftoffVarState::constant(&raw const slot))
        } else {
            WasmValue::to_i64(&LiftoffVarState::constant(&raw const slot)) >> 32
        } as i32;
        Self::LoadConstant(this, dst, {
            rt::local!(v_1, WasmValue);
            WasmValue::ctor_i32(v_1, half_word);
            *v_1
        });
        dst
    }

    /// Drop a specific value from the stack; this is an expensive operation which
    /// is currently only used for exceptions.
    /// Careful: this indexes "from the other end", i.e. offset=0 is the value at
    /// the bottom of the stack.
    pub unsafe fn DropExceptionValueAtOffset(this: *mut Self, offset: i32) {
        let dropped =
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::begin(&raw mut (*this).cache_state_.stack_state.base)
                .offset(offset as isize);
        if (*dropped).is_reg() {
            LiftoffAssembler_CacheState::dec_used(&raw mut (*this).cache_state_, (*dropped).reg());
        }
        // Compute the stack offset that the remaining slots are based on.
        let mut stack_offset: i32 =
            if offset == 0 { Self::StaticStackFrameSize() } else { (*dropped.offset(-1)).offset() };
        // Move remaining slots down.
        let mut slot = dropped;
        let end =
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::end(&raw mut (*this).cache_state_.stack_state.base).sub(1);
        while slot != end {
            *slot = *slot.add(1);
            stack_offset = Self::NextSpillOffset_i32((*slot).kind(), stack_offset);
            // Padding could cause some spill offsets to remain the same.
            if (*slot).offset() != stack_offset {
                if (*slot).is_stack() {
                    Self::MoveStackValue(this, stack_offset as u32, (*slot).offset() as u32, (*slot).kind());
                }
                LiftoffVarState::set_offset(slot, stack_offset);
            }
            slot = slot.add(1);
        }
        base_SmallVector_cb3a9::<LiftoffVarState, 16>::pop_back(&raw mut (*this).cache_state_.stack_state.base, 1);
    }

    /// Spill all loop inputs to the stack to free registers and to ensure that we
    /// can merge different values on the back-edge.
    pub unsafe fn SpillLoopArgs(this: *mut Self, num: i32) {
        let range_1 = base_VectorOf_T_usize_249_a1b3f::<LiftoffVarState>(
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::end(&raw mut (*this).cache_state_.stack_state.base)
                .offset((num as isize).wrapping_neg()),
            num as usize,
        );
        for slot in rt::each(range_1.begin(), range_1.end()) {
            Self::Spill(this, slot);
        }
    }

    pub unsafe fn PrepareForBranch(
        this: *mut Self,
        arity: u32,
        pinned: LiftoffRegList,
        ignore_locals: LiftoffAssembler_IgnoreLocals,
    ) {
        let stack_base =
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::data(&raw mut (*this).cache_state_.stack_state.base);
        let mut seen_regs = LiftoffRegList::new();
        let mut vectors: [base_Vector_02473<LiftoffVarState>; 2] = [
            base_VectorOf_T_usize_249_a1b3f::<LiftoffVarState>(
                stack_base
                    .add(base_SmallVector_cb3a9::<LiftoffVarState, 16>::size(
                        &raw const (*this).cache_state_.stack_state.base,
                    ))
                    .offset((arity as isize).wrapping_neg()),
                arity as usize,
            ),
            base_VectorOf_T_usize_249_a1b3f::<LiftoffVarState>(stack_base, Self::num_locals(this) as usize),
        ];
        let num_vectors = if ignore_locals { 1i32 } else { 2i32 } as usize;
        for i in 0..num_vectors {
            let range_1 = (&raw mut vectors as *mut base_Vector_02473<LiftoffVarState>).add(i);
            for slot in rt::each((*range_1).begin(), (*range_1).end()) {
                if (*slot).is_reg() {
                    // Registers used more than once can't be used for merges.
                    if !seen_regs.has_LiftoffRegister((*slot).reg()) {
                        LiftoffRegList::set_LiftoffRegister(&raw mut seen_regs, (*slot).reg());
                        continue;
                    }
                    let rc = reg_class_for((*slot).kind());
                    if LiftoffAssembler_CacheState::has_unused_register_RegClass(
                        &raw const (*this).cache_state_,
                        rc,
                        pinned,
                    ) {
                        let dst_reg =
                            LiftoffAssembler_CacheState::unused_register(&raw const (*this).cache_state_, rc, pinned);
                        Self::Move(this, dst_reg, (*slot).reg(), (*slot).kind());
                        LiftoffAssembler_CacheState::inc_used(&raw mut (*this).cache_state_, dst_reg);
                        LiftoffAssembler_CacheState::dec_used(&raw mut (*this).cache_state_, (*slot).reg());
                        LiftoffVarState::MakeRegister(slot, dst_reg);
                    } else {
                        Self::Spill_i32_LiftoffRegister_ValueKind(
                            this,
                            (*slot).offset(),
                            (*slot).reg(),
                            (*slot).kind(),
                        );
                        LiftoffAssembler_CacheState::dec_used(&raw mut (*this).cache_state_, (*slot).reg());
                        LiftoffVarState::MakeStack(slot);
                    }
                } else if (*slot).is_const() {
                    // Materialize constants.
                    let rc = reg_class_for((*slot).kind());
                    if LiftoffAssembler_CacheState::has_unused_register_RegClass(
                        &raw const (*this).cache_state_,
                        rc,
                        pinned,
                    ) {
                        let reg =
                            LiftoffAssembler_CacheState::unused_register(&raw const (*this).cache_state_, rc, pinned);
                        Self::LoadConstant(this, reg, LiftoffVarState::constant(slot));
                        LiftoffAssembler_CacheState::inc_used(&raw mut (*this).cache_state_, reg);
                        LiftoffVarState::MakeRegister(slot, reg);
                    } else {
                        Self::Spill_i32_WasmValue(this, (*slot).offset(), LiftoffVarState::constant(slot));
                        LiftoffVarState::MakeStack(slot);
                    }
                }
            }
        }
    }

    pub unsafe fn MergeFullStackWith(this: *mut Self, target: *mut LiftoffAssembler_CacheState) {
        // TODO(clemensb): Reuse the same ParallelMove object to save some
        // allocations.
        rt::local!(parallel_move, ParallelMove);
        ParallelMove::ctor(parallel_move, this);
        let _parallel_move = rt::guard(parallel_move);
        let mut i: u32 = 0;
        let e = LiftoffAssembler_CacheState::stack_height(&raw const (*this).cache_state_);
        while i < e {
            ParallelMove::Transfer(
                parallel_move,
                *base_SmallVector_cb3a9::<LiftoffVarState, 16>::op_index(
                    &raw mut (*target).stack_state.base,
                    i as usize,
                ),
                base_SmallVector_cb3a9::<LiftoffVarState, 16>::op_index(
                    &raw mut (*this).cache_state_.stack_state.base,
                    i as usize,
                ),
            );
            i += 1;
        }
        // Full stack merging is only done for forward jumps, so we can just clear the
        // cache registers at the target in case of mismatch.
        if (*this).cache_state_.cached_instance_data.base.op_ne((*target).cached_instance_data.base) {
            LiftoffAssembler_CacheState::ClearCachedInstanceRegister(target);
        }
        if (*this).cache_state_.cached_mem_index != (*target).cached_mem_index
            || (*this).cache_state_.cached_mem_start.base.op_ne((*target).cached_mem_start.base)
        {
            LiftoffAssembler_CacheState::ClearCachedMemStartRegister(target);
        }
    }

    pub unsafe fn MergeStackWith(
        this: *mut Self,
        target: *mut LiftoffAssembler_CacheState,
        arity: u32,
        jump_direction: LiftoffAssembler_JumpDirection,
    ) {
        // Before: ----------------|----- (discarded) ----|--- arity ---|
        //                         ^target_stack_height   ^stack_base   ^stack_height
        // After:  ----|-- arity --|
        //             ^           ^target_stack_height
        //             ^target_stack_base
        let stack_height = LiftoffAssembler_CacheState::stack_height(&raw const (*this).cache_state_);
        let target_stack_height = LiftoffAssembler_CacheState::stack_height(target);
        let stack_base = stack_height.wrapping_sub(arity);
        let target_stack_base = target_stack_height.wrapping_sub(arity);
        rt::local!(parallel_move, ParallelMove);
        ParallelMove::ctor(parallel_move, this);
        let _parallel_move = rt::guard(parallel_move);
        for i in 0..target_stack_base {
            ParallelMove::Transfer(
                parallel_move,
                *base_SmallVector_cb3a9::<LiftoffVarState, 16>::op_index(
                    &raw mut (*target).stack_state.base,
                    i as usize,
                ),
                base_SmallVector_cb3a9::<LiftoffVarState, 16>::op_index(
                    &raw mut (*this).cache_state_.stack_state.base,
                    i as usize,
                ),
            );
        }
        for i in 0..arity {
            ParallelMove::Transfer(
                parallel_move,
                *base_SmallVector_cb3a9::<LiftoffVarState, 16>::op_index(
                    &raw mut (*target).stack_state.base,
                    target_stack_base.wrapping_add(i) as usize,
                ),
                base_SmallVector_cb3a9::<LiftoffVarState, 16>::op_index(
                    &raw mut (*this).cache_state_.stack_state.base,
                    stack_base.wrapping_add(i) as usize,
                ),
            );
        }
        // Check whether the cached instance and/or memory start need to be moved to
        // another register. Register moves are executed as part of the
        // {ParallelMove}. Remember whether the register content has to be
        // reloaded after executing the stack parallel_move.
        let mut reload_instance_data = false;
        // If the instance cache registers match, or the destination has no instance
        // cache register, nothing needs to be done.
        if (*this).cache_state_.cached_instance_data.base.op_ne((*target).cached_instance_data.base)
            && (*target).cached_instance_data.base.op_ne(no_reg.base)
        {
            // On forward jumps, just reset the cached register in the target state.
            if jump_direction == Self::kForwardJump {
                LiftoffAssembler_CacheState::ClearCachedInstanceRegister(target);
            } else if (*this).cache_state_.cached_instance_data.base.op_ne(no_reg.base) {
                // If the source has the instance cached but in the wrong register,
                // execute a register move as part of the stack transfer.
                ParallelMove::MoveRegister(
                    parallel_move,
                    LiftoffRegister::new_Register((*target).cached_instance_data),
                    LiftoffRegister::new_Register((*this).cache_state_.cached_instance_data),
                    Self::kIntPtrKind,
                );
            } else {
                // Otherwise (the source state has no cached instance), we reload later.
                reload_instance_data = true;
            }
        }
        let mut reload_mem_start = false;
        // If the cached memory start registers match, or the destination has no cache
        // register, nothing needs to be done.
        if ((*this).cache_state_.cached_mem_start.base.op_ne((*target).cached_mem_start.base)
            || (*this).cache_state_.cached_mem_index != (*target).cached_mem_index)
            && (*target).cached_mem_start.base.op_ne(no_reg.base)
        {
            // On forward jumps, just reset the cached register in the target state.
            if jump_direction == Self::kForwardJump {
                LiftoffAssembler_CacheState::ClearCachedMemStartRegister(target);
            } else if (*this).cache_state_.cached_mem_index == (*target).cached_mem_index {
                // If the source has the content but in the wrong register, execute a
                // register move as part of the stack transfer.
                ParallelMove::MoveRegister(
                    parallel_move,
                    LiftoffRegister::new_Register((*target).cached_mem_start),
                    LiftoffRegister::new_Register((*this).cache_state_.cached_mem_start),
                    Self::kIntPtrKind,
                );
            } else {
                // Otherwise (the source state has no cached content), we reload later.
                reload_mem_start = true;
            }
        }
        // Now execute stack transfers and register moves/loads.
        ParallelMove::Execute(parallel_move);
        Self::RestoreCachedRegisters(
            this,
            (*target).cached_instance_data,
            reload_instance_data,
            (*target).cached_mem_start,
            reload_mem_start,
            (*target).cached_mem_index,
        );
    }

    pub unsafe fn Spill(this: *mut Self, slot: *mut LiftoffVarState) {
        match (*slot).loc() {
            LiftoffVarState::kStack => return,
            LiftoffVarState::kRegister => {
                Self::Spill_i32_LiftoffRegister_ValueKind(this, (*slot).offset(), (*slot).reg(), (*slot).kind());
                LiftoffAssembler_CacheState::dec_used(&raw mut (*this).cache_state_, (*slot).reg());
            }
            LiftoffVarState::kIntConst => {
                Self::Spill_i32_WasmValue(this, (*slot).offset(), LiftoffVarState::constant(slot));
            }
            _ => {}
        }
        LiftoffVarState::MakeStack(slot);
    }

    pub unsafe fn SpillLocals(this: *mut Self) {
        let range_1 = base_VectorOf_T_usize_249_a1b3f::<LiftoffVarState>(
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::data(&raw mut (*this).cache_state_.stack_state.base),
            (*this).num_locals_ as usize,
        );
        for local_slot in rt::each(range_1.begin(), range_1.end()) {
            Self::Spill(this, local_slot);
        }
    }

    pub unsafe fn SpillAllRegisters(this: *mut Self) {
        for slot in rt::each(
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::begin(&raw mut (*this).cache_state_.stack_state.base),
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::end(&raw mut (*this).cache_state_.stack_state.base),
        ) {
            if !(*slot).is_reg() {
                continue;
            }
            Self::Spill_i32_LiftoffRegister_ValueKind(this, (*slot).offset(), (*slot).reg(), (*slot).kind());
            LiftoffVarState::MakeStack(slot);
        }
        LiftoffAssembler_CacheState::ClearAllCacheRegisters(&raw mut (*this).cache_state_);
        LiftoffAssembler_CacheState::reset_used_registers(&raw mut (*this).cache_state_);
    }

    /// Clear any uses of {reg} in both the cache and in {possible_uses}.
    /// Any use in the stack is spilled. If any register in {possible_uses} matches
    /// {reg}, then the content of {reg} is moved to a new temporary register, and
    /// all matches in {possible_uses} are rewritten to that temporary register.
    pub unsafe fn ClearRegister(
        this: *mut Self,
        reg: Register,
        possible_uses: initializer_list<*mut Register>,
        pinned: *mut LiftoffRegList,
    ) {
        if reg.base.op_eq((*Self::cache_state(this)).cached_instance_data.base) {
            LiftoffAssembler_CacheState::ClearCachedInstanceRegister(Self::cache_state(this));
            return;
        } else if reg.base.op_eq((*Self::cache_state(this)).cached_mem_start.base) {
            LiftoffAssembler_CacheState::ClearCachedMemStartRegister(Self::cache_state(this));
            // The memory start may be among the {possible_uses}, e.g. for an atomic
            // compare exchange. Therefore it is necessary to iterate over the
            // {possible_uses} below, and we cannot return early.
        } else if LiftoffAssembler_CacheState::is_used(Self::cache_state(this), LiftoffRegister::new_Register(reg)) {
            Self::SpillRegister(this, LiftoffRegister::new_Register(reg));
        }
        let mut replacement = no_reg;
        for use_ in rt::values(possible_uses.begin(), possible_uses.end()) {
            if reg.base.op_ne((*use_).base) {
                continue;
            }
            if replacement.base.op_eq(no_reg.base) {
                replacement = LiftoffRegList::set(
                    pinned,
                    Self::GetUnusedRegister_RegClass_LiftoffRegList(this, kGpReg, *pinned).gp(),
                );
                Self::Move_Register(this, replacement, reg, Self::kIntPtrKind);
            }
            // We cannot leave this loop early. There may be multiple uses of {reg}.
            *use_ = replacement;
        }
    }
}

pub unsafe fn PrepareStackTransfers(
    sig: *const Signature<u8>,
    call_descriptor: *mut CallDescriptor,
    slots: *const LiftoffVarState,
    stack_slots: *mut LiftoffStackSlots,
    parallel_move: *mut ParallelMove,
    param_regs: *mut LiftoffRegList,
) {
    // Process parameters backwards, to reduce the amount of Slot sorting for
    // the most common case - a normal Wasm Call. Slots will be mostly unsorted
    // in the Builtin call case.
    let mut call_desc_input_idx = CallDescriptor::InputCount(call_descriptor) as u32;
    let num_params = Signature::<u8>::parameter_count(sig) as u32;
    let mut i = num_params;
    while i > 0 {
        let param = i - 1;
        let kind = Signature::<u8>::GetParam(sig, param as usize);
        let is_gp_pair = kNeedI64RegPair && kind == kI64;
        let num_lowered_params: i32 = if is_gp_pair { 2 } else { 1 };
        let slot = slots.offset(param as isize);
        // Process both halfs of a register pair separately, because they are passed
        // as separate parameters. One or both of them could end up on the stack.
        for lowered_idx in 0..num_lowered_params {
            let half: RegPairHalf = if is_gp_pair && lowered_idx == 0 { kHighWord } else { kLowWord };
            call_desc_input_idx = call_desc_input_idx.wrapping_sub(1);
            let loc = CallDescriptor::GetInputLocation(call_descriptor, call_desc_input_idx as usize);
            if loc.IsRegister() {
                let rc: RegClass = if is_gp_pair { kGpReg } else { reg_class_for(kind) };
                let reg_code = loc.AsRegister();
                let reg = LiftoffRegister::from_external_code(rc, kind, reg_code);
                LiftoffRegList::set_LiftoffRegister(param_regs, reg);
                if is_gp_pair {
                    ParallelMove::LoadI64HalfIntoRegister(parallel_move, reg, slot, half);
                } else {
                    ParallelMove::LoadIntoRegister(parallel_move, reg, *slot);
                }
            } else {
                let param_offset = loc.GetLocation().wrapping_neg().wrapping_sub(1);
                LiftoffStackSlots::Add(stack_slots, slot, (*slot).offset() as u32, half, param_offset);
            }
        }
        i -= 1;
    }
}

impl LiftoffAssembler {
    /// Load parameters into the right registers / stack slots for the call.
    pub unsafe fn PrepareBuiltinCall(
        this: *mut Self,
        sig: *const Signature<u8>,
        call_descriptor: *mut CallDescriptor,
        params: initializer_list<LiftoffVarState>,
    ) {
        rt::local!(stack_slots, LiftoffStackSlots);
        LiftoffStackSlots::ctor(stack_slots, this);
        let _stack_slots = rt::guard(stack_slots);
        rt::local!(parallel_move, ParallelMove);
        ParallelMove::ctor(parallel_move, this);
        let _parallel_move = rt::guard(parallel_move);
        let mut param_regs = LiftoffRegList::new();
        PrepareStackTransfers(sig, call_descriptor, params.begin(), stack_slots, parallel_move, &raw mut param_regs);
        Self::SpillAllRegisters(this);
        let param_slots = CallDescriptor::ParameterSlotCount(call_descriptor) as i32;
        if param_slots > 0 {
            Self::RecordPushedCallArgs(this, AddArgumentPaddingSlots(param_slots));
            LiftoffStackSlots::Construct(stack_slots, param_slots);
        }
        // Execute the stack transfers before filling the instance register.
        ParallelMove::Execute(parallel_move);
        // Reset register use counters.
        LiftoffAssembler_CacheState::reset_used_registers(&raw mut (*this).cache_state_);
    }

    /// Load parameters into the right registers / stack slots for the call.
    /// Move {*target} into another register if needed and update {*target} to that
    /// register, or {no_reg} if target was spilled to the stack.
    pub unsafe fn PrepareCall(
        this: *mut Self,
        sig: *const Signature<u8>,
        call_descriptor: *mut CallDescriptor,
        target: *mut Register,
        mut target_instance_data: Register,
    ) {
        let num_params = Signature::<u8>::parameter_count(sig) as u32;
        rt::local!(stack_slots, LiftoffStackSlots);
        LiftoffStackSlots::ctor(stack_slots, this);
        let _stack_slots = rt::guard(stack_slots);
        rt::local!(parallel_move, ParallelMove);
        ParallelMove::ctor(parallel_move, this);
        let _parallel_move = rt::guard(parallel_move);
        let mut param_regs = LiftoffRegList::new();
        // Move the target instance (if supplied) into the correct instance register.
        let instance_reg = (*kGpParamRegisters.p())[0];
        // Check that the call descriptor agrees. Input 0 is the call target, 1 is the
        // instance.
        LiftoffRegList::set(&raw mut param_regs, instance_reg);
        if target_instance_data.base.op_eq(no_reg.base) {
            target_instance_data = (*this).cache_state_.cached_instance_data;
        }
        if target_instance_data.base.op_ne(no_reg.base) && target_instance_data.base.op_ne(instance_reg.base) {
            ParallelMove::MoveRegister(
                parallel_move,
                LiftoffRegister::new_Register(instance_reg),
                LiftoffRegister::new_Register(target_instance_data),
                Self::kIntPtrKind,
            );
        }
        let param_slots = CallDescriptor::ParameterSlotCount(call_descriptor) as i32;
        if num_params != 0 {
            let param_base =
                LiftoffAssembler_CacheState::stack_height(&raw const (*this).cache_state_).wrapping_sub(num_params);
            PrepareStackTransfers(
                sig,
                call_descriptor,
                base_SmallVector_cb3a9::<LiftoffVarState, 16>::op_index(
                    &raw mut (*this).cache_state_.stack_state.base,
                    param_base as usize,
                ),
                stack_slots,
                parallel_move,
                &raw mut param_regs,
            );
        }
        // If the target register overlaps with a parameter register, then move the
        // target to another free register.
        if !target.is_null() && param_regs.has_LiftoffRegister(LiftoffRegister::new_Register(*target)) {
            // Find another free register. Since all platforms have more cache regs
            // than param regs, this will always succeed.
            let free_regs = kGpCacheRegList.MaskOut(param_regs);
            let new_target = free_regs.GetFirstRegSet();
            const { assert!(size_of::<WasmCodePointer>() == kUInt32Size as usize) };
            ParallelMove::MoveRegister(parallel_move, new_target, LiftoffRegister::new_Register(*target), kI32);
            *target = new_target.gp();
        }
        // After figuring out all register and stack moves, drop the parameter slots
        // from the stack.
        Self::DropValues(this, num_params as i32);
        // Spill all remaining cache slots.
        LiftoffAssembler_CacheState::ClearAllCacheRegisters(&raw mut (*this).cache_state_);
        // Iterate backwards, spilling register slots until all registers are free.
        if !(*this).cache_state_.used_registers.is_empty() {
            let mut slot =
                base_SmallVector_cb3a9::<LiftoffVarState, 16>::end(&raw mut (*this).cache_state_.stack_state.base)
                    .sub(1);
            'outer: loop {
                'next: {
                    if !(*slot).is_reg() {
                        break 'next;
                    }
                    Self::Spill_i32_LiftoffRegister_ValueKind(this, (*slot).offset(), (*slot).reg(), (*slot).kind());
                    LiftoffAssembler_CacheState::dec_used(&raw mut (*this).cache_state_, (*slot).reg());
                    LiftoffVarState::MakeStack(slot);
                    if (*this).cache_state_.used_registers.is_empty() {
                        break 'outer;
                    }
                }
                slot = slot.sub(1);
            }
        }
        // All slots are either spilled on the stack, or hold constants now.
        if param_slots > 0 {
            Self::RecordPushedCallArgs(this, param_slots);
            LiftoffStackSlots::Construct(stack_slots, param_slots);
        }
        // Execute the stack transfers before filling the instance register.
        ParallelMove::Execute(parallel_move);
        // Reload the instance from the stack if we do not have it in a register.
        if target_instance_data.base.op_eq(no_reg.base) {
            Self::LoadInstanceDataFromFrame(this, instance_reg);
        }
    }
}

#[inline]
pub unsafe fn AllReturnRegs() -> LiftoffRegList {
    let mut result = LiftoffRegList::new();
    for r in rt::values_in(kGpReturnRegisters.p()) {
        LiftoffRegList::set(&raw mut result, r);
    }
    for r in rt::values_in(kFpReturnRegisters.p()) {
        LiftoffRegList::set_XMMRegister(&raw mut result, r);
    }
    for r in
        rt::values((*kSimd128ReturnRegisters.p()).begin_const().__i_, (*kSimd128ReturnRegisters.p()).end_const().__i_)
    {
        LiftoffRegList::set_XMMRegister(&raw mut result, r);
    }
    result
}

impl LiftoffAssembler {
    /// Process return values of the call.
    pub unsafe fn FinishCall(this: *mut Self, sig: *const Signature<u8>, call_descriptor: *mut CallDescriptor) {
        let mut call_desc_return_idx: i32 = 0;
        let range_1 = Signature::<u8>::returns(sig);
        for return_kind in rt::values(range_1.begin(), range_1.end()) {
            let needs_gp_pair = needs_gp_reg_pair(return_kind);
            let num_lowered_params: i32 = 1 + needs_gp_pair as i32;
            let lowered_kind: ValueKind = if needs_gp_pair { kI32 } else { return_kind };
            let rc = reg_class_for(lowered_kind);
            // Initialize to anything, will be set in the loop and used afterwards.
            let mut reg_pair: [LiftoffRegister; 2] =
                [kGpCacheRegList.GetFirstRegSet(), kGpCacheRegList.GetFirstRegSet()];
            // Make sure not to clobber results in registers (which might not be the
            // first values to be processed) prematurely.
            let mut pinned = AllReturnRegs();
            for pair_idx in 0..num_lowered_params {
                let loc = CallDescriptor::GetReturnLocation(call_descriptor, call_desc_return_idx as usize);
                call_desc_return_idx = call_desc_return_idx.wrapping_add(1);
                if loc.IsRegister() {
                    *(&raw mut reg_pair as *mut LiftoffRegister).offset(pair_idx as isize) =
                        LiftoffRegister::from_external_code(rc, lowered_kind, loc.AsRegister());
                    // See explanation in `LiftoffCompiler::ParameterProcessor`.
                    if return_kind == kI32 {
                        Self::clear_i32_upper_half(this, reg_pair[0].gp());
                    }
                } else {
                    *(&raw mut reg_pair as *mut LiftoffRegister).offset(pair_idx as isize) =
                        Self::GetUnusedRegister_RegClass_LiftoffRegList(this, rc, pinned);
                    // Get slot offset relative to the stack pointer.
                    let offset = CallDescriptor::GetOffsetToReturns(call_descriptor);
                    let return_slot = loc.GetLocation().wrapping_neg().wrapping_sub(offset).wrapping_sub(1);
                    Self::LoadReturnStackSlot(
                        this,
                        *(&raw mut reg_pair as *mut LiftoffRegister).offset(pair_idx as isize),
                        return_slot.wrapping_mul(kSystemPointerSize),
                        lowered_kind,
                    );
                }
                if pair_idx == 0 {
                    LiftoffRegList::set_LiftoffRegister(&raw mut pinned, reg_pair[0]);
                }
            }
            if num_lowered_params == 1 {
                // For sandbox hardening, treat tagged return values from Wasm calls as
                // compressed values and re-apply the pointer compression cage base.
                if is_reference(return_kind) && CallDescriptor::IsAnyWasmFunctionCall(call_descriptor) {
                    MacroAssembler::DecompressTagged_Register(
                        this as *mut MacroAssembler,
                        reg_pair[0].gp(),
                        reg_pair[0].gp(),
                    );
                }
                Self::PushRegister(this, return_kind, reg_pair[0]);
            } else {
                Self::PushRegister(this, return_kind, LiftoffRegister::ForPair(reg_pair[0].gp(), reg_pair[1].gp()));
            }
        }
        let return_slots = CallDescriptor::ReturnSlotCount(call_descriptor) as i32;
        Self::RecordUsedSpillOffset(
            this,
            Self::TopSpillOffset(this).wrapping_add(return_slots.wrapping_mul(kSystemPointerSize)),
        );
    }

    /// Move {src} into {dst}. {src} and {dst} must be different.
    pub unsafe fn Move(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, kind: ValueKind) {
        if kNeedI64RegPair && dst.is_gp_pair() {
            // Use the {ParallelMove} to move pairs, as the registers in the
            // pairs might overlap.
            {
                rt::temp!(t_1, ParallelMove);
                ParallelMove::ctor(t_1.p(), this);
                ParallelMove::MoveRegister(t_1.live(), dst, src, kind);
            }
        } else if kNeedS128RegPair && dst.is_fp_pair() {
            // Calling low_fp is fine, Move will automatically check the kind and
            // convert this FP to its SIMD register, and use a SIMD move.
            Self::Move_XMMRegister(this, dst.low_fp(), src.low_fp(), kind);
        } else if dst.is_gp() {
            Self::Move_Register(this, dst.gp(), src.gp(), kind);
        } else if kHasIndependentSimd128Regs && dst.is_simd128() {
            Self::Move_XMMRegister(this, dst.simd128(), src.simd128(), kind);
        } else {
            Self::Move_XMMRegister(this, dst.fp(), src.fp(), kind);
        }
    }

    pub unsafe fn ParallelRegisterMove(
        this: *mut Self,
        tuples: base_Vector_d161b<LiftoffAssembler_ParallelRegisterMoveTuple>,
    ) {
        rt::local!(parallel_move, ParallelMove);
        ParallelMove::ctor(parallel_move, this);
        let _parallel_move = rt::guard(parallel_move);
        for tuple in rt::values(tuples.begin(), tuples.end()) {
            if tuple.dst.op_eq(tuple.src) {
                continue;
            }
            ParallelMove::MoveRegister(parallel_move, tuple.dst, tuple.src, tuple.kind);
        }
    }

    /// Move the top stack values into the expected return locations specified by
    /// the given call descriptor.
    pub unsafe fn MoveToReturnLocations(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        descriptor: *mut CallDescriptor,
    ) {
        if Signature::<ValueType>::return_count(sig) > 1 {
            Self::MoveToReturnLocationsMultiReturn(this, sig, descriptor);
            return;
        }
        let return_kind = Signature::<ValueType>::GetReturn(sig, 0).base.kind();
        // Defaults to a gp reg, will be set below if return kind is not gp.
        let mut return_reg = LiftoffRegister::new_Register((*kGpReturnRegisters.p())[0]);
        if needs_gp_reg_pair(return_kind) {
            return_reg = LiftoffRegister::ForPair((*kGpReturnRegisters.p())[0], (*kGpReturnRegisters.p())[1]);
        } else if needs_fp_reg_pair(return_kind) {
            return_reg = LiftoffRegister::ForFpPair((*kFpReturnRegisters.p())[0]);
        } else if reg_class_for(return_kind) == kFpReg {
            return_reg = LiftoffRegister::new_XMMRegister((*kFpReturnRegisters.p())[0]);
        } else if reg_class_for(return_kind) == kSimd128Reg {
            return_reg = LiftoffRegister::new_XMMRegister(*(*kSimd128ReturnRegisters.p()).op_index_const(0));
        }
        let slot = base_SmallVector_cb3a9::<LiftoffVarState, 16>::back(&raw mut (*this).cache_state_.stack_state.base);
        if (*slot).is_reg() {
            if !(*slot).reg().op_eq(return_reg) {
                Self::Move(this, return_reg, (*slot).reg(), (*slot).kind());
            }
        } else {
            Self::LoadToFixedRegister(
                this,
                *base_SmallVector_cb3a9::<LiftoffVarState, 16>::back(&raw mut (*this).cache_state_.stack_state.base),
                return_reg,
            );
        }
    }

    /// Slow path for multi-return, called from {MoveToReturnLocations}.
    #[inline(never)]
    pub unsafe fn MoveToReturnLocationsMultiReturn(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        descriptor: *mut CallDescriptor,
    ) {
        rt::local!(parallel_move, ParallelMove);
        ParallelMove::ctor(parallel_move, this);
        let _parallel_move = rt::guard(parallel_move);
        // We sometimes allocate a register to perform stack-to-stack moves, which can
        // cause a spill in the cache state. Conservatively save and restore the
        // original state in case it is needed after the current instruction
        // (conditional branch).
        rt::local!(saved_state, SaveAndUnfreezeCacheState);
        SaveAndUnfreezeCacheState::ctor(saved_state, &raw mut (*this).cache_state_, Self::zone(this));
        let _saved_state = rt::guard(saved_state);
        let mut call_desc_return_idx: i32 = 0;
        let slots = base_SmallVector_cb3a9::<LiftoffVarState, 16>::end(&raw mut (*this).cache_state_.stack_state.base)
            .offset((Signature::<ValueType>::return_count(sig) as isize).wrapping_neg());
        let pinned = LiftoffRegList::new();
        // Fill return frame slots first to ensure that all potential spills happen
        // before we prepare the stack transfers.
        let mut i: usize = 0;
        while i < Signature::<ValueType>::return_count(sig) {
            let return_kind = Signature::<ValueType>::GetReturn(sig, i).base.kind();
            let needs_gp_pair = needs_gp_reg_pair(return_kind);
            let num_lowered_params: i32 = 1 + needs_gp_pair as i32;
            for pair_idx in 0..num_lowered_params {
                let loc = CallDescriptor::GetReturnLocation(descriptor, call_desc_return_idx as usize);
                call_desc_return_idx = call_desc_return_idx.wrapping_add(1);
                if loc.IsCallerFrameSlot() {
                    let half: RegPairHalf = if pair_idx == 0 { kLowWord } else { kHighWord };
                    let slot = slots.add(i);
                    let reg: LiftoffRegister = if needs_gp_pair {
                        Self::LoadI64HalfIntoRegister(this, *slot, half, pinned)
                    } else {
                        Self::LoadToRegister(this, *slot, pinned)
                    };
                    let lowered_kind: ValueKind = if needs_gp_pair { kI32 } else { return_kind };
                    Self::StoreCallerFrameSlot(this, reg, loc.AsCallerFrameSlot().wrapping_neg() as u32, lowered_kind);
                }
            }
            i += 1;
        }
        // Prepare and execute stack transfers.
        call_desc_return_idx = 0;
        let mut i: usize = 0;
        while i < Signature::<ValueType>::return_count(sig) {
            let return_kind = Signature::<ValueType>::GetReturn(sig, i).base.kind();
            let needs_gp_pair = needs_gp_reg_pair(return_kind);
            let num_lowered_params: i32 = 1 + needs_gp_pair as i32;
            for pair_idx in 0..num_lowered_params {
                let half: RegPairHalf = if pair_idx == 0 { kLowWord } else { kHighWord };
                let loc = CallDescriptor::GetReturnLocation(descriptor, call_desc_return_idx as usize);
                call_desc_return_idx = call_desc_return_idx.wrapping_add(1);
                if loc.IsRegister() {
                    let reg_code = loc.AsRegister();
                    let lowered_kind: ValueKind = if needs_gp_pair { kI32 } else { return_kind };
                    let rc = reg_class_for(lowered_kind);
                    let reg = LiftoffRegister::from_external_code(rc, return_kind, reg_code);
                    let slot = slots.add(i);
                    if needs_gp_pair {
                        ParallelMove::LoadI64HalfIntoRegister(parallel_move, reg, slot, half);
                    } else {
                        ParallelMove::LoadIntoRegister(parallel_move, reg, *slot);
                    }
                }
            }
            i += 1;
        }
    }

    /// Spill one of the candidate registers.
    #[inline(never)]
    pub unsafe fn SpillOneRegister(this: *mut Self, candidates: LiftoffRegList) -> LiftoffRegister {
        // Before spilling a regular stack slot, try to drop a "volatile" register
        // (used for caching the memory start or the instance itself). Those can be
        // reloaded without requiring a spill here.
        if LiftoffAssembler_CacheState::has_volatile_register(&raw mut (*this).cache_state_, candidates) {
            return LiftoffAssembler_CacheState::take_volatile_register(&raw mut (*this).cache_state_, candidates);
        }
        let spilled_reg = LiftoffAssembler_CacheState::GetNextSpillReg(&raw mut (*this).cache_state_, candidates);
        Self::SpillRegister(this, spilled_reg);
        spilled_reg
    }

    /// Spill one or two fp registers to get a pair of adjacent fp registers.
    pub unsafe fn SpillAdjacentFpRegisters(this: *mut Self, mut pinned: LiftoffRegList) -> LiftoffRegister {
        // We end up in this call only when:
        // [1] kNeedS128RegPair, and
        // [2] there are no pair of adjacent FP registers that are free
        rt::check!(kNeedS128RegPair, V8_Fatal, c"kNeedS128RegPair");
        // Special logic, if the top fp register is even, we might hit a case of an
        // invalid register in case 2.
        let last_fp = kFpCacheRegList.GetLastRegSet();
        if last_fp.fp().base.code() as i32 % 2 == 0 {
            LiftoffRegList::set_LiftoffRegister(&raw mut pinned, last_fp);
        }
        // If half of an adjacent pair is pinned, consider the whole pair pinned.
        // Otherwise the code below would potentially spill the pinned register
        // (after first spilling the unpinned half of the pair).
        pinned = pinned.SpreadSetBitsToAdjacentFpRegs();
        // We can try to optimize the spilling here:
        // 1. Try to get a free fp register, either:
        //  a. This register is already free, or
        //  b. it had to be spilled.
        // 2. If 1a, the adjacent register is used (invariant [2]), spill it.
        // 3. If 1b, check the adjacent register:
        //  a. If free, done!
        //  b. If used, spill it.
        // We spill one register in 2 and 3a, and two registers in 3b.

        let first_reg = Self::GetUnusedRegister_RegClass_LiftoffRegList(this, kFpReg, pinned);
        let mut low_reg = first_reg;
        let second_reg: LiftoffRegister;
        if first_reg.fp().base.code() as i32 % 2 == 0 {
            second_reg = LiftoffRegister::from_liftoff_code(first_reg.liftoff_code().wrapping_add(1));
        } else {
            second_reg = LiftoffRegister::from_liftoff_code(first_reg.liftoff_code().wrapping_sub(1));
            low_reg = second_reg;
        }
        if LiftoffAssembler_CacheState::is_used(&raw const (*this).cache_state_, second_reg) {
            Self::SpillRegister(this, second_reg);
        }
        low_reg
    }

    #[inline(never)]
    pub unsafe fn SpillRegister(this: *mut Self, reg: LiftoffRegister) {
        if reg.is_gp() && (*this).cache_state_.cached_instance_data.base.op_eq(reg.gp().base) {
            LiftoffAssembler_CacheState::ClearCachedInstanceRegister(&raw mut (*this).cache_state_);
            return;
        }
        if reg.is_gp() && (*this).cache_state_.cached_mem_start.base.op_eq(reg.gp().base) {
            LiftoffAssembler_CacheState::ClearCachedMemStartRegister(&raw mut (*this).cache_state_);
            return;
        }
        let mut remaining_uses =
            LiftoffAssembler_CacheState::get_use_count(&raw const (*this).cache_state_, reg) as i32;
        let mut idx = LiftoffAssembler_CacheState::stack_height(&raw const (*this).cache_state_).wrapping_sub(1);
        'outer: loop {
            'next: {
                let slot = base_SmallVector_cb3a9::<LiftoffVarState, 16>::op_index(
                    &raw mut (*this).cache_state_.stack_state.base,
                    idx as usize,
                );
                if !(*slot).is_reg() || !LiftoffRegister::overlaps(&(*slot).reg(), reg) {
                    break 'next;
                }
                if (*slot).reg().is_pair() {
                    // Make sure to decrement *both* registers in a pair, because the
                    // {clear_used} call below only clears one of them.
                    LiftoffAssembler_CacheState::dec_used(&raw mut (*this).cache_state_, (*slot).reg().low());
                    LiftoffAssembler_CacheState::dec_used(&raw mut (*this).cache_state_, (*slot).reg().high());
                    LiftoffRegList::set_LiftoffRegister(
                        &raw mut (*this).cache_state_.last_spilled_regs,
                        (*slot).reg().low(),
                    );
                    LiftoffRegList::set_LiftoffRegister(
                        &raw mut (*this).cache_state_.last_spilled_regs,
                        (*slot).reg().high(),
                    );
                }
                Self::Spill_i32_LiftoffRegister_ValueKind(this, (*slot).offset(), (*slot).reg(), (*slot).kind());
                LiftoffVarState::MakeStack(slot);
                remaining_uses = remaining_uses.wrapping_sub(1);
                if remaining_uses == 0 {
                    break 'outer;
                }
            }
            idx = idx.wrapping_sub(1);
        }
        LiftoffAssembler_CacheState::clear_used(&raw mut (*this).cache_state_, reg);
        LiftoffRegList::set_LiftoffRegister(&raw mut (*this).cache_state_.last_spilled_regs, reg);
    }

    pub unsafe fn set_num_locals(this: *mut Self, num_locals: u32) {
        (*this).num_locals_ = num_locals;
        if num_locals > Self::kInlineLocalKinds {
            *(*this).more_local_kinds_() = Malloc(num_locals as usize * size_of::<ValueKind>()) as *mut ValueKind;
        }
    }
}

pub unsafe fn op_shl(os: *mut ostream, slot: LiftoffVarState) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, name(slot.kind())), c":".as_ptr());
    match slot.loc() {
        LiftoffVarState::kStack => {
            return ostream::__Cr_op_shl_fn_912af(
                ostream::op_shl_i32(
                    ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(os, c"s0x".as_ptr()), Some(hex)),
                    slot.offset(),
                ),
                Some(dec),
            );
        }
        LiftoffVarState::kRegister => return op_shl_LiftoffRegister(os, slot.reg()),
        LiftoffVarState::kIntConst => {
            return ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"c".as_ptr()), slot.i32_const());
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn Negate(cond: Condition) -> Condition {
    match cond {
        kEqual => kNotEqual,
        kNotEqual => kEqual,
        kLessThan => kGreaterThanEqual,
        kLessThanEqual => kGreaterThan,
        kGreaterThanEqual => kLessThan,
        kGreaterThan => kLessThanEqual,
        kUnsignedLessThan => kUnsignedGreaterThanEqual,
        kUnsignedLessThanEqual => kUnsignedGreaterThan,
        kUnsignedGreaterThanEqual => kUnsignedLessThan,
        kUnsignedGreaterThan => kUnsignedLessThanEqual,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

#[inline]
pub unsafe fn Flip(cond: Condition) -> Condition {
    match cond {
        kEqual => kEqual,
        kNotEqual => kNotEqual,
        kLessThan => kGreaterThan,
        kLessThanEqual => kGreaterThanEqual,
        kGreaterThanEqual => kLessThanEqual,
        kGreaterThan => kLessThan,
        kUnsignedLessThan => kUnsignedGreaterThan,
        kUnsignedLessThanEqual => kUnsignedGreaterThanEqual,
        kUnsignedGreaterThanEqual => kUnsignedLessThanEqual,
        kUnsignedGreaterThan => kUnsignedLessThan,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreezeCacheState {
    pub _empty: u8,
}

impl FreezeCacheState {
    #[inline]
    pub unsafe fn new(assm: *mut LiftoffAssembler) -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffAssembler {
    pub base: Assembler,
    pub isolate_: *mut Isolate,
    /// This handle will be patched with the code object on installation.
    pub code_object_: Handle<HeapObject>,
    /// Whether kRootRegister has been initialized.
    pub root_array_available_: bool,
    /// Emit a C call to abort instead of a runtime call.
    pub hard_abort_: bool,
    pub has_frame_: bool,
    /// The sandboxing mode of the generated code.
    ///
    /// By default, we assume that the generated code runs sandboxed (e.g. when
    /// generating JS- or Wasm code at runtime) but we will update this for
    /// example when generating code for an unsandboxed builtin.
    pub sandboxing_mode_: CodeSandboxingMode,
    /// May be set while generating builtins.
    pub maybe_builtin_: Builtin,
    pub comment_depth_: i32,
    pub num_locals_: u32,
    pub local_kinds_: [ValueKind; LiftoffAssembler::kInlineLocalKinds as usize],
    pub cache_state_: LiftoffAssembler_CacheState,
    /// The maximum spill offset for slots in the value stack.
    pub max_used_spill_offset_: i32,
    /// The amount of memory needed for register spills in OOL code.
    pub ool_spill_space_size_: i32,
    /// The maximum number of stack slots used for pushed call arguments.
    pub max_pushed_argument_slots_: i32,
    pub bailout_reason_: LiftoffBailoutReason,
    pub bailout_detail_: *const i8,
}

impl LiftoffAssembler {
    #[inline(always)]
    pub unsafe fn more_local_kinds_(&self) -> *mut *mut ValueKind {
        &raw const self.local_kinds_ as *mut *mut ValueKind
    }
}
const _: () = assert!(!kNeedI64RegPair);
const _: () = assert!(size_of::<ValueKind>() == 1, "Reconsider this inlining if ValueKind gets bigger");

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffAssembler_vtable {
    pub destroy: unsafe fn(*mut LiftoffAssembler),
    pub delete: unsafe fn(*mut LiftoffAssembler),
    pub AbortedCodeGeneration: unsafe fn(*mut LiftoffAssembler),
    pub PatchInHeapNumberRequest: unsafe fn(*mut LiftoffAssembler, usize, usize),
    pub LoadFromConstantsTable: unsafe fn(*mut LiftoffAssembler, u8, i32),
    pub LoadRootRegisterOffset: unsafe fn(*mut LiftoffAssembler, u8, isize),
    pub LoadRootRelative: unsafe fn(*mut LiftoffAssembler, u8, i32),
    pub StoreRootRelative: unsafe fn(*mut LiftoffAssembler, i32, u8),
    pub LoadRoot: unsafe fn(*mut LiftoffAssembler, u8, RootIndex),
}

impl rt::Destroy for LiftoffAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiftoffAssembler) { LiftoffAssembler::dtor(this) }
}

pub static LiftoffAssembler_VTABLE: rt::Const<(rt::VTable<LiftoffAssembler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffAssembler_vtable {
        destroy: LiftoffAssembler::dtor,
        delete: |p0| unsafe {
            LiftoffAssembler::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        AbortedCodeGeneration: |p0| unsafe { AssemblerBase::AbortedCodeGeneration(p0 as *mut AssemblerBase) },
        PatchInHeapNumberRequest: |p0, p1, p2| unsafe {
            Assembler::PatchInHeapNumberRequest(p0 as *mut Assembler, p1, rt::same_bytes(p2))
        },
        LoadFromConstantsTable: |p0, p1, p2| unsafe {
            MacroAssembler::LoadFromConstantsTable(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2)
        },
        LoadRootRegisterOffset: |p0, p1, p2| unsafe {
            MacroAssembler::LoadRootRegisterOffset(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2)
        },
        LoadRootRelative: |p0, p1, p2| unsafe {
            MacroAssembler::LoadRootRelative(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2)
        },
        StoreRootRelative: |p0, p1, p2| unsafe {
            MacroAssembler::StoreRootRelative(p0 as *mut MacroAssembler, p1, rt::same_bytes(p2))
        },
        LoadRoot: |p0, p1, p2| unsafe { MacroAssembler::LoadRoot(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2) },
    },
},));

impl LiftoffAssembler {
    /// Each slot in our stack frame currently has exactly 8 bytes.
    pub const kStackSlotSize: i32 = 8;

    pub const kIntPtrKind: ValueKind = if kSystemPointerSize == kInt32Size { kI32 } else { kI64 };

    /// A tagged value known to be a Smi can be treated like a ptr-sized int.
    pub const kSmiKind: ValueKind = if kTaggedSize == kInt32Size { kI32 } else { kI64 };

    /// Whether {StoreConst} is supported for the given store type and constant
    /// value.
    #[inline]
    pub unsafe fn CanStoreConst(type_: StoreType, value: i32) -> bool {
        if type_.value() == StoreType::kF32StoreF16 {
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffAssembler_CacheState {
    /// TODO(jkummerow): Wrap all accesses to {stack_state} in accessors that
    /// check {frozen}.
    pub stack_state: SmallZoneVector<LiftoffVarState, 16>,
    pub used_registers: LiftoffRegList,
    pub register_use_count: [u32; kAfterMaxLiftoffRegCode as usize],
    pub last_spilled_regs: LiftoffRegList,
    pub cached_instance_data: Register,
    /// The index of the cached memory start, or {kNoCachedMemIndex} if none is
    /// cached ({cached_mem_start} will be {no_reg} in that case).
    pub cached_mem_index: i32,
    pub cached_mem_start: Register,
}

impl LiftoffAssembler_CacheState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        SmallZoneVector::<LiftoffVarState, 16>::ctor::<{ base_kInlineSize_d7631 }>(&raw mut (*this).stack_state, zone);
        (*this).used_registers = LiftoffRegList::new();
        (*this).register_use_count = [0; kAfterMaxLiftoffRegCode as usize];
        (*this).last_spilled_regs = LiftoffRegList::new();
        (*this).cached_instance_data = no_reg;
        (*this).cached_mem_index = Self::kNoCachedMemIndex;
        (*this).cached_mem_start = no_reg;
    }

    /// Allow move construction and move assignment.
    #[inline]
    pub unsafe fn ctor_CacheState_ref(this: *mut Self, p1: *mut Self) {
        SmallZoneVector::<LiftoffVarState, 16>::ctor_SmallZoneVector_LiftoffVarState_16_ref(
            &raw mut (*this).stack_state,
            &raw mut (*p1).stack_state,
        );
        (*this).used_registers = (*p1).used_registers;
        (*this).register_use_count = (*p1).register_use_count;
        (*this).last_spilled_regs = (*p1).last_spilled_regs;
        (*this).cached_instance_data = (*p1).cached_instance_data;
        (*this).cached_mem_index = (*p1).cached_mem_index;
        (*this).cached_mem_start = (*p1).cached_mem_start;
    }

    #[inline]
    pub unsafe fn wasm_op_assign_CacheState_ref_29966(this: *mut Self, p1: *mut Self) -> *mut Self {
        SmallZoneVector::<LiftoffVarState, 16>::internal_op_assign_SmallZoneVector_LiftoffVarState_16_ref_09199(
            &raw mut (*this).stack_state,
            &raw mut (*p1).stack_state,
        );
        (*this).used_registers = (*p1).used_registers;
        (*this).register_use_count = (*p1).register_use_count;
        (*this).last_spilled_regs = (*p1).last_spilled_regs;
        (*this).cached_instance_data = (*p1).cached_instance_data;
        (*this).cached_mem_index = (*p1).cached_mem_index;
        (*this).cached_mem_start = (*p1).cached_mem_start;
        this
    }
}

pub type LiftoffAssembler_CacheState_SpillLocation = i32;
pub mod liftoff_assembler_cache_state_spill_location {
    pub const kTopOfStack: i32 = 0;
    pub const kStackSlots: i32 = 1;
}

impl LiftoffAssembler_CacheState {
    pub const kNoCachedMemIndex: i32 = -1;

    #[inline]
    pub unsafe fn has_unused_register_RegClass(this: *const Self, rc: RegClass, pinned: LiftoffRegList) -> bool {
        if kNeedI64RegPair && rc == kGpRegPair {
            let available_regs = kGpCacheRegList.MaskOut((*this).used_registers).MaskOut(pinned);
            return available_regs.GetNumRegsSet() >= 2;
        } else if kNeedS128RegPair && rc == kFpRegPair {
            let available_regs = kFpCacheRegList.MaskOut((*this).used_registers).MaskOut(pinned);
            return available_regs.HasAdjacentFpRegsSet();
        }
        let candidates = GetCacheRegList(rc);
        Self::has_unused_register(this, candidates.MaskOut(pinned))
    }

    #[inline]
    pub unsafe fn has_unused_register(this: *const Self, candidates: LiftoffRegList) -> bool {
        let available_regs = candidates.MaskOut((*this).used_registers);
        !available_regs.is_empty()
    }

    #[inline]
    pub unsafe fn unused_register(this: *const Self, rc: RegClass, mut pinned: LiftoffRegList) -> LiftoffRegister {
        if kNeedI64RegPair && rc == kGpRegPair {
            let low =
                LiftoffRegList::set_LiftoffRegister(&raw mut pinned, Self::unused_register(this, kGpReg, pinned)).gp();
            let high = Self::unused_register(this, kGpReg, pinned).gp();
            return LiftoffRegister::ForPair(low, high);
        } else if kNeedS128RegPair && rc == kFpRegPair {
            let available_regs = kFpCacheRegList.MaskOut((*this).used_registers).MaskOut(pinned);
            let low = available_regs.GetAdjacentFpRegsSet().GetFirstRegSet().fp();
            return LiftoffRegister::ForFpPair(low);
        }
        let candidates = GetCacheRegList(rc);
        Self::unused_register_LiftoffRegList(this, candidates, pinned)
    }

    #[inline]
    pub unsafe fn unused_register_LiftoffRegList(
        this: *const Self,
        candidates: LiftoffRegList,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        let available_regs = candidates.MaskOut((*this).used_registers).MaskOut(pinned);
        available_regs.GetFirstRegSet()
    }

    /// Volatile registers are registers which are used for caching values that
    /// can easily be reloaded. Those are returned first if we run out of free
    /// registers.
    #[inline]
    pub unsafe fn has_volatile_register(this: *mut Self, candidates: LiftoffRegList) -> bool {
        ((*this).cached_instance_data.base.op_ne(no_reg.base) && candidates.has((*this).cached_instance_data))
            || ((*this).cached_mem_start.base.op_ne(no_reg.base) && candidates.has((*this).cached_mem_start))
    }

    #[inline]
    pub unsafe fn take_volatile_register(this: *mut Self, candidates: LiftoffRegList) -> LiftoffRegister {
        let reg: Register;
        if (*this).cached_instance_data.base.op_ne(no_reg.base) && candidates.has((*this).cached_instance_data) {
            reg = (*this).cached_instance_data;
            (*this).cached_instance_data = no_reg;
        } else {
            reg = (*this).cached_mem_start;
            (*this).cached_mem_start = no_reg;
            (*this).cached_mem_index = Self::kNoCachedMemIndex;
        }
        let ret_ = LiftoffRegister::new_Register(reg);
        *(&raw mut (*this).register_use_count as *mut u32).offset(ret_.liftoff_code() as isize) = 0;
        LiftoffRegList::clear_LiftoffRegister(&raw mut (*this).used_registers, ret_);
        ret_
    }

    #[inline]
    pub unsafe fn SetCacheRegister(this: *mut Self, cache: *mut Register, reg: Register) {
        *cache = reg;
        let liftoff_code = LiftoffRegister::new_Register(reg).liftoff_code();
        *(&raw mut (*this).register_use_count as *mut u32).offset(liftoff_code as isize) = 1;
        LiftoffRegList::set(&raw mut (*this).used_registers, reg);
    }

    #[inline]
    pub unsafe fn SetInstanceCacheRegister(this: *mut Self, reg: Register) {
        Self::SetCacheRegister(this, &raw mut (*this).cached_instance_data, reg);
    }

    #[inline]
    pub unsafe fn SetMemStartCacheRegister(this: *mut Self, reg: Register, memory_index: i32) {
        Self::SetCacheRegister(this, &raw mut (*this).cached_mem_start, reg);
        (*this).cached_mem_index = memory_index;
    }

    #[inline]
    pub unsafe fn TrySetCachedInstanceRegister(this: *mut Self, pinned: LiftoffRegList) -> Register {
        let available_regs = kGpCacheRegList.MaskOut(pinned).MaskOut((*this).used_registers);
        if available_regs.is_empty() {
            return no_reg;
        }
        // Prefer the {kWasmImplicitArgRegister}, because that's where the
        // instance data initially is, and where it needs to be for calls.
        let new_cache_reg: Register = if available_regs.has(kWasmImplicitArgRegister) {
            kWasmImplicitArgRegister
        } else {
            available_regs.GetFirstRegSet().gp()
        };
        Self::SetInstanceCacheRegister(this, new_cache_reg);
        new_cache_reg
    }

    #[inline(always)]
    pub unsafe fn ClearCacheRegister(this: *mut Self, cache: *mut Register) {
        if (*cache).base.op_eq(no_reg.base) {
            return;
        }
        let liftoff_code = LiftoffRegister::new_Register(*cache).liftoff_code();
        *(&raw mut (*this).register_use_count as *mut u32).offset(liftoff_code as isize) = 0;
        LiftoffRegList::clear(&raw mut (*this).used_registers, *cache);
        *cache = no_reg;
    }

    #[inline]
    pub unsafe fn ClearCachedInstanceRegister(this: *mut Self) {
        Self::ClearCacheRegister(this, &raw mut (*this).cached_instance_data);
    }

    #[inline]
    pub unsafe fn ClearCachedMemStartRegister(this: *mut Self) {
        if (*this).cached_mem_index == Self::kNoCachedMemIndex {
            return;
        }
        (*this).cached_mem_index = Self::kNoCachedMemIndex;
        Self::ClearCacheRegister(this, &raw mut (*this).cached_mem_start);
    }

    #[inline]
    pub unsafe fn ClearAllCacheRegisters(this: *mut Self) {
        Self::ClearCachedInstanceRegister(this);
        Self::ClearCachedMemStartRegister(this);
    }

    #[inline]
    pub unsafe fn inc_used(this: *mut Self, reg: LiftoffRegister) {
        if reg.is_pair() {
            Self::inc_used(this, reg.low());
            Self::inc_used(this, reg.high());
            return;
        }
        LiftoffRegList::set_LiftoffRegister(&raw mut (*this).used_registers, reg);
        let p_1 = (&raw mut (*this).register_use_count as *mut u32).offset(reg.liftoff_code() as isize);
        *p_1 = (*p_1).wrapping_add(1);
    }

    /// Returns whether this was the last use.
    #[inline]
    pub unsafe fn dec_used(this: *mut Self, reg: LiftoffRegister) {
        // Note that we do not DCHECK(!frozen) here due to a special case: When
        // performign a call_indirect, we first create an OOL trap label (which
        // freezes the state to make sure that the safe point table remains valid)
        // and then we drop values (which doesn't invalidate safe point table, so
        // it is actually fine to do it.)
        if reg.is_pair() {
            Self::dec_used(this, reg.low());
            Self::dec_used(this, reg.high());
            return;
        }
        let code = reg.liftoff_code();
        let p_1 = (&raw mut (*this).register_use_count as *mut u32).offset(code as isize);
        *p_1 = (*p_1).wrapping_sub(1);
        if *p_1 == 0 {
            LiftoffRegList::clear_LiftoffRegister(&raw mut (*this).used_registers, reg);
        }
    }

    #[inline]
    pub unsafe fn is_used(this: *const Self, reg: LiftoffRegister) -> bool {
        if reg.is_pair() {
            return Self::is_used(this, reg.low()) || Self::is_used(this, reg.high());
        }
        let used = (*this).used_registers.has_LiftoffRegister(reg);
        used
    }

    #[inline]
    pub unsafe fn get_use_count(this: *const Self, mut reg: LiftoffRegister) -> u32 {
        if reg.is_pair() {
            reg = reg.low();
        }
        *(&raw const (*this).register_use_count as *const u32).offset(reg.liftoff_code() as isize)
    }

    #[inline]
    pub unsafe fn clear_used(this: *mut Self, reg: LiftoffRegister) {
        if reg.is_pair() {
            Self::clear_used(this, reg.low());
            Self::clear_used(this, reg.high());
            return;
        }
        *(&raw mut (*this).register_use_count as *mut u32).offset(reg.liftoff_code() as isize) = 0;
        LiftoffRegList::clear_LiftoffRegister(&raw mut (*this).used_registers, reg);
    }

    #[inline]
    pub unsafe fn is_free(this: *const Self, reg: LiftoffRegister) -> bool { !Self::is_used(this, reg) }

    #[inline]
    pub unsafe fn reset_used_registers(this: *mut Self) {
        (*this).used_registers = LiftoffRegList::new();
        rt::memset_inline(
            &raw mut (*this).register_use_count as *mut rt::c_void,
            0i32,
            size_of::<[u32; kAfterMaxLiftoffRegCode as usize]>(),
        );
    }

    #[inline]
    pub unsafe fn GetNextSpillReg(this: *mut Self, candidates: LiftoffRegList) -> LiftoffRegister {
        // This method should only be called if none of the candidates is free.
        let mut unspilled = candidates.MaskOut((*this).last_spilled_regs);
        if unspilled.is_empty() {
            unspilled = candidates;
            (*this).last_spilled_regs = LiftoffRegList::new();
        }
        let reg = unspilled.GetFirstRegSet();
        reg
    }

    #[inline]
    pub unsafe fn stack_height(this: *const Self) -> u32 {
        base_SmallVector_cb3a9::<LiftoffVarState, 16>::size(&raw const (*this).stack_state.base) as u32
    }

    /// Make the copy assignment operator private (to be used from {Split()}).
    #[inline]
    pub unsafe fn wasm_op_assign_CacheState_ref_4e0b0(this: *mut Self, p1: *const Self) -> *mut Self {
        SmallZoneVector::<LiftoffVarState, 16>::internal_op_assign_SmallZoneVector_LiftoffVarState_16_ref_1490c(
            &raw mut (*this).stack_state,
            &raw const (*p1).stack_state,
        );
        (*this).used_registers = (*p1).used_registers;
        (*this).register_use_count = (*p1).register_use_count;
        (*this).last_spilled_regs = (*p1).last_spilled_regs;
        (*this).cached_instance_data = (*p1).cached_instance_data;
        (*this).cached_mem_index = (*p1).cached_mem_index;
        (*this).cached_mem_start = (*p1).cached_mem_start;
        this
    }
}

impl LiftoffAssembler {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone {
        base_SmallVector_cb3a9::<LiftoffVarState, 16>::get_allocator(&raw const (*this).cache_state_.stack_state.base)
            .zone()
    }

    /// Load a cache slot to a free register.
    #[inline(always)]
    pub unsafe fn LoadToRegister(this: *mut Self, slot: LiftoffVarState, pinned: LiftoffRegList) -> LiftoffRegister {
        if slot.is_reg() {
            return slot.reg();
        }
        Self::LoadToRegister_Slow(this, slot, pinned)
    }

    /// Load a cache slot to a register that has no other uses, so it can be
    /// modified.
    #[inline]
    pub unsafe fn LoadToModifiableRegister(
        this: *mut Self,
        slot: LiftoffVarState,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        let reg = Self::LoadToRegister(this, slot, pinned);
        // TODO(jkummerow): The following line is overly optimistic, as long as
        // we don't pop the VarState, the register will never be considered free.
        if LiftoffAssembler_CacheState::is_free(Self::cache_state(this), reg) && !pinned.has_LiftoffRegister(reg) {
            return reg;
        }
        let new_reg = Self::GetUnusedRegister_RegClass_LiftoffRegList(this, reg.reg_class(), pinned);
        // {new_reg} could be equal to {reg}, but it's unused by the stack now.
        // Also, {reg} still holds the previous value, even if it was spilled.
        if !new_reg.op_eq(reg) {
            Self::Move(this, new_reg, reg, slot.kind());
        }
        new_reg
    }

    /// Pop a VarState from the stack, updating the register use count accordingly.
    #[inline(always)]
    pub unsafe fn PopVarState(this: *mut Self) -> LiftoffVarState {
        let slot = *base_SmallVector_cb3a9::<LiftoffVarState, 16>::back(&raw mut (*this).cache_state_.stack_state.base);
        base_SmallVector_cb3a9::<LiftoffVarState, 16>::pop_back(&raw mut (*this).cache_state_.stack_state.base, 1);
        if slot.is_reg() {
            LiftoffAssembler_CacheState::dec_used(&raw mut (*this).cache_state_, slot.reg());
        }
        slot
    }

    #[inline(always)]
    pub unsafe fn PopToRegister(this: *mut Self, pinned: LiftoffRegList) -> LiftoffRegister {
        let slot = Self::PopVarState(this);
        Self::LoadToRegister(this, slot, pinned)
    }

    /// Use this to pop a value into a register that has no other uses, so it
    /// can be modified.
    #[inline]
    pub unsafe fn PopToModifiableRegister(this: *mut Self, pinned: LiftoffRegList) -> LiftoffRegister {
        let kind =
            (*base_SmallVector_cb3a9::<LiftoffVarState, 16>::back(&raw mut (*this).cache_state_.stack_state.base))
                .kind();
        let reg = Self::PopToRegister(this, pinned);
        if LiftoffAssembler_CacheState::is_free(Self::cache_state(this), reg) && !pinned.has_LiftoffRegister(reg) {
            return reg;
        }
        let new_reg = Self::GetUnusedRegister_RegClass_LiftoffRegList(this, reg.reg_class(), pinned);
        // {new_reg} could be equal to {reg}, but it's unused by the stack now.
        // Also, {reg} still holds the previous value, even if it was spilled.
        if !new_reg.op_eq(reg) {
            Self::Move(this, new_reg, reg, kind);
        }
        new_reg
    }

    /// Returns the register which holds the value of stack slot {index}. If the
    /// value is not stored in a register yet, a register is allocated for it. The
    /// register is then assigned to the stack slot. The value stack height is not
    /// modified. The top of the stack is index 0, i.e. {PopToRegister()} and
    /// {PeekToRegister(0)} should result in the same register.
    /// When the value is finally popped, the use counter of its register has to be
    /// decremented. This can be done by popping the value with {DropValues}.
    #[inline]
    pub unsafe fn PeekToRegister(this: *mut Self, index: i32, pinned: LiftoffRegList) -> LiftoffRegister {
        let slot = base_SmallVector_cb3a9::<LiftoffVarState, 16>::end(&raw mut (*this).cache_state_.stack_state.base)
            .offset((-1 - index) as isize);
        if (*slot).is_reg() {
            return (*slot).reg();
        }
        let reg = Self::LoadToRegister(this, *slot, pinned);
        LiftoffAssembler_CacheState::inc_used(&raw mut (*this).cache_state_, reg);
        LiftoffVarState::MakeRegister(slot, reg);
        reg
    }

    #[inline]
    pub unsafe fn DropValues(this: *mut Self, count: i32) {
        let range_1 = base_VectorOf_T_usize_249_a1b3f::<LiftoffVarState>(
            base_SmallVector_cb3a9::<LiftoffVarState, 16>::end(&raw mut (*this).cache_state_.stack_state.base)
                .offset((count as isize).wrapping_neg()),
            count as usize,
        );
        for slot in rt::each(range_1.begin(), range_1.end()) {
            if (*slot).is_reg() {
                LiftoffAssembler_CacheState::dec_used(&raw mut (*this).cache_state_, (*slot).reg());
            }
        }
        base_SmallVector_cb3a9::<LiftoffVarState, 16>::pop_back(
            &raw mut (*this).cache_state_.stack_state.base,
            count as usize,
        );
    }

    /// Get an unused register for class {rc}, reusing one of {try_first} if
    /// possible. May return a register from {pinned}.
    #[inline]
    pub unsafe fn GetUnusedRegister_RegClass_initializer_list_LiftoffRegister_Lifto(
        this: *mut Self,
        rc: RegClass,
        try_first: initializer_list<LiftoffRegister>,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        for reg in rt::values(try_first.begin(), try_first.end()) {
            if LiftoffAssembler_CacheState::is_free(&raw const (*this).cache_state_, reg) {
                return reg;
            }
        }
        Self::GetUnusedRegister_RegClass_LiftoffRegList(this, rc, pinned)
    }

    /// Get an unused register for class {rc}, excluding registers from {pinned},
    /// potentially spilling to free one.
    #[inline]
    pub unsafe fn GetUnusedRegister_RegClass_LiftoffRegList(
        this: *mut Self,
        rc: RegClass,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        if kNeedI64RegPair && rc == kGpRegPair {
            let mut candidates = kGpCacheRegList.MaskOut(pinned);
            let low =
                LiftoffRegList::clear_LiftoffRegister(&raw mut candidates, Self::GetUnusedRegister(this, candidates))
                    .gp();
            let high = Self::GetUnusedRegister(this, candidates).gp();
            return LiftoffRegister::ForPair(low, high);
        } else if kNeedS128RegPair && rc == kFpRegPair {
            // kFpRegPair specific logic here because we need adjacent registers, not
            // just any two registers (like kGpRegPair).
            if LiftoffAssembler_CacheState::has_unused_register_RegClass(&raw const (*this).cache_state_, rc, pinned) {
                return LiftoffAssembler_CacheState::unused_register(&raw const (*this).cache_state_, rc, pinned);
            }
            let low_fp = Self::SpillAdjacentFpRegisters(this, pinned).fp();
            return LiftoffRegister::ForFpPair(low_fp);
        }
        let mut candidates = GetCacheRegList(rc).MaskOut(pinned);
        Self::GetUnusedRegister(this, candidates)
    }

    /// Get an unused register of {candidates}, potentially spilling to free one.
    #[inline]
    pub unsafe fn GetUnusedRegister(this: *mut Self, candidates: LiftoffRegList) -> LiftoffRegister {
        if LiftoffAssembler_CacheState::has_unused_register(&raw const (*this).cache_state_, candidates) {
            return LiftoffAssembler_CacheState::unused_register_LiftoffRegList(
                &raw const (*this).cache_state_,
                candidates,
                LiftoffRegList::new(),
            );
        }
        Self::SpillOneRegister(this, candidates)
    }
}

/// Performs operations on the top {arity} value stack entries and optionally
/// on locals that would (very likely) have to be done by branches. Doing this
/// up front avoids making each subsequent (conditional) branch repeat this
/// work.
/// Locals can be ignored when branching to the end of the function to the
/// implicit return.
pub type LiftoffAssembler_IgnoreLocals = bool;
impl LiftoffAssembler {
    pub const kIncludeLocals: LiftoffAssembler_IgnoreLocals = false;
    pub const kIgnoreLocals: LiftoffAssembler_IgnoreLocals = true;
}

pub type LiftoffAssembler_JumpDirection = u32;
impl LiftoffAssembler {
    pub const kForwardJump: LiftoffAssembler_JumpDirection = 0;
    pub const kBackwardJump: LiftoffAssembler_JumpDirection = 1;

    /// Spills all passed registers.
    #[inline]
    pub unsafe fn SpillRegisters_Register_Register(this: *mut Self, regs: Register, regs_2: Register) {
        {
            let mut t_1 = rt::room!([LiftoffRegister; 2]);
            *(&raw mut t_1 as *mut LiftoffRegister) = LiftoffRegister::new_Register(regs);
            *(&raw mut t_1 as *mut LiftoffRegister).add(1) = LiftoffRegister::new_Register(regs_2);
            let range_1 =
                initializer_list::<LiftoffRegister> { __begin_: &raw mut t_1 as *const LiftoffRegister, __size_: 2 };
            for r in rt::values(range_1.begin(), range_1.end()) {
                if LiftoffAssembler_CacheState::is_free(&raw const (*this).cache_state_, r) {
                    continue;
                }
                Self::SpillRegister(this, r);
            }
        }
    }

    /// Call this method whenever spilling something, such that the number of used
    /// spill slot can be tracked and the stack frame will be allocated big enough.
    #[inline]
    pub unsafe fn RecordUsedSpillOffset(this: *mut Self, offset: i32) {
        if offset >= (*this).max_used_spill_offset_ {
            (*this).max_used_spill_offset_ = offset;
        }
    }

    #[inline]
    pub unsafe fn RecordOolSpillSpaceSize(this: *mut Self, size: i32) {
        if size > (*this).ool_spill_space_size_ {
            (*this).ool_spill_space_size_ = size;
        }
    }

    #[inline]
    pub unsafe fn RecordPushedCallArgs(this: *mut Self, slots: i32) {
        if slots > (*this).max_pushed_argument_slots_ {
            (*this).max_pushed_argument_slots_ = slots;
        }
    }
}

/// Parallel register move: For a list of tuples <dst, src, kind>, move the
/// {src} register of kind {kind} into {dst}. If {src} equals {dst}, ignore
/// that tuple.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffAssembler_ParallelRegisterMoveTuple {
    pub dst: LiftoffRegister,
    pub src: LiftoffRegister,
    pub kind: ValueKind,
}

pub type LiftoffAssembler_Endianness = u32;
impl LiftoffAssembler {
    pub const kNative: LiftoffAssembler_Endianness = 0;
    pub const kLittle: LiftoffAssembler_Endianness = 1;

    pub unsafe fn AtomicAdd_plain(
        p0: *mut Self,
        p1: u8,
        p2: u8,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
        p7: *mut u32,
        p8: bool,
        p9: LiftoffAssembler_Endianness,
    ) {
        Self::AtomicAdd(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            p7,
            p8,
            p9,
        )
    }

    pub unsafe fn AtomicSub_plain(
        p0: *mut Self,
        p1: u8,
        p2: u8,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
        p7: *mut u32,
        p8: bool,
        p9: LiftoffAssembler_Endianness,
    ) {
        Self::AtomicSub(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            p7,
            p8,
            p9,
        )
    }

    pub unsafe fn AtomicAnd_plain(
        p0: *mut Self,
        p1: u8,
        p2: u8,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
        p7: *mut u32,
        p8: bool,
        p9: LiftoffAssembler_Endianness,
    ) {
        Self::AtomicAnd(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            p7,
            p8,
            p9,
        )
    }

    pub unsafe fn AtomicOr_plain(
        p0: *mut Self,
        p1: u8,
        p2: u8,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
        p7: *mut u32,
        p8: bool,
        p9: LiftoffAssembler_Endianness,
    ) {
        Self::AtomicOr(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            p7,
            p8,
            p9,
        )
    }

    pub unsafe fn AtomicXor_plain(
        p0: *mut Self,
        p1: u8,
        p2: u8,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
        p7: *mut u32,
        p8: bool,
        p9: LiftoffAssembler_Endianness,
    ) {
        Self::AtomicXor(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            p7,
            p8,
            p9,
        )
    }

    pub unsafe fn AtomicExchange_plain(
        p0: *mut Self,
        p1: u8,
        p2: u8,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
        p7: *mut u32,
        p8: bool,
        p9: LiftoffAssembler_Endianness,
    ) {
        Self::AtomicExchange(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            p7,
            p8,
            p9,
        )
    }

    pub unsafe fn emit_i32_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32_add(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_addi_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i32_addi(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32_sub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_subi_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i32_subi(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32_mul(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_and_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32_and(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_andi_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i32_andi(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_or_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32_or(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_ori_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i32_ori(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_xor_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32_xor(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_xori_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i32_xori(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_shl_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32_shl(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_shli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i32_shli(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_sar_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32_sar(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_sari_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i32_sari(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_shr_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32_shr(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_shri_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i32_shri(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_clz_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32_clz(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32_ctz_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32_ctz(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64_add(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_addi_plain(p0: *mut Self, p1: u8, p2: u8, p3: isize) {
        Self::emit_i64_addi(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64_sub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64_mul(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_and_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64_and(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_andi_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i64_andi(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_or_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64_or(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_ori_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i64_ori(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_xor_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64_xor(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_xori_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i64_xori(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_shl_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64_shl(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_shli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i64_shli(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_sar_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64_sar(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_sari_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i64_sari(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_shr_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64_shr(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_shri_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i64_shri(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_rol_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64_rol(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_roli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i64_roli(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_ror_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64_ror(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_rori_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i64_rori(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_clz_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64_clz(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_ctz_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64_ctz(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32_add(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32_sub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32_mul(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_div_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32_div(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32_min(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32_max(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_copysign_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32_copysign(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f32_abs(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f32_neg(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_ceil_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f32_ceil(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_floor_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f32_floor(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_trunc_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f32_trunc(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_nearest_int_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f32_nearest_int(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_sqrt_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f32_sqrt(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64_add(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64_sub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64_mul(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_div_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64_div(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64_min(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64_max(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_copysign_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64_copysign(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f64_abs(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f64_neg(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_ceil_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f64_ceil(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_floor_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f64_floor(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_trunc_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f64_trunc(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_nearest_int_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f64_nearest_int(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_sqrt_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f64_sqrt(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32_signextend_i8_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32_signextend_i8(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32_signextend_i16_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32_signextend_i16(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_signextend_i8_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64_signextend_i8(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_signextend_i16_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64_signextend_i16(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_signextend_i32_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64_signextend_i32(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32_eqz_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32_eqz(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32_set_cond_plain(p0: *mut Self, p1: Condition, p2: u8, p3: u8, p4: u8) {
        Self::emit_i32_set_cond(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_i64_eqz_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64_eqz(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_set_cond_plain(p0: *mut Self, p1: Condition, p2: u8, p3: u8, p4: u8) {
        Self::emit_i64_set_cond(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f32_set_cond_plain(p0: *mut Self, p1: Condition, p2: u8, p3: u8, p4: u8) {
        Self::emit_f32_set_cond(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f64_set_cond_plain(p0: *mut Self, p1: Condition, p2: u8, p3: u8, p4: u8) {
        Self::emit_f64_set_cond(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }
}

pub type LiftoffAssembler_SmiCheckMode = u32;
impl LiftoffAssembler {
    pub const kJumpOnSmi: LiftoffAssembler_SmiCheckMode = 0;
    pub const kJumpOnNotSmi: LiftoffAssembler_SmiCheckMode = 1;

    pub unsafe fn emit_i32x4_relaxed_trunc_f32x4_s_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_relaxed_trunc_f32x4_s(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_relaxed_trunc_f32x4_u_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_relaxed_trunc_f32x4_u(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_relaxed_trunc_f64x2_s_zero_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_relaxed_trunc_f64x2_s_zero(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_relaxed_trunc_f64x2_u_zero_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_relaxed_trunc_f64x2_u_zero(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_s128_relaxed_laneselect_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8, p5: i32) {
        Self::emit_s128_relaxed_laneselect(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
            p5,
        )
    }

    pub unsafe fn emit_i8x16_popcnt_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i8x16_popcnt(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i8x16_splat_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i8x16_splat(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_splat_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i16x8_splat(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_splat_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_splat(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_splat_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64x2_splat(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_splat_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f32x4_splat(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_splat_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f64x2_splat(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i8x16_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_eq(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_ne(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_gt_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_gt_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_gt_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_gt_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_ge_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_ge_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_ge_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_ge_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_eq(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_ne(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_gt_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_gt_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_gt_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_gt_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_ge_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_ge_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_ge_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_ge_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_eq(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_ne(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_gt_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_gt_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_gt_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_gt_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_ge_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_ge_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_ge_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_ge_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_eq(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_ne(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_gt_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_gt_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_ge_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_ge_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        Self::emit_f16x8_eq(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        Self::emit_f16x8_ne(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_lt_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        Self::emit_f16x8_lt(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_le_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        Self::emit_f16x8_le(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_eq(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_ne(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_lt_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_lt(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_le_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_le(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_eq(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_ne(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_lt_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_lt(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_le_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_le(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_s128_not_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_s128_not(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_s128_and_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_s128_and(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_s128_or_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_s128_or(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_s128_xor_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_s128_xor(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_s128_select_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::emit_s128_select(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_i8x16_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i8x16_neg(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_v128_anytrue_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_v128_anytrue(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i8x16_alltrue_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i8x16_alltrue(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i8x16_bitmask_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i8x16_bitmask(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i8x16_shl_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_shl(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_shli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i8x16_shli(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i8x16_shr_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_shr_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_shri_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i8x16_shri_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i8x16_shr_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_shr_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_shri_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i8x16_shri_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i8x16_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_add(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_add_sat_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_add_sat_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_add_sat_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_add_sat_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_sub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_sub_sat_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_sub_sat_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_sub_sat_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_sub_sat_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_min_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_min_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_min_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_min_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_max_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_max_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_max_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_max_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i16x8_neg(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_alltrue_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i16x8_alltrue(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_bitmask_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i16x8_bitmask(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_shl_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_shl(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_shli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i16x8_shli(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i16x8_shr_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_shr_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_shri_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i16x8_shri_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i16x8_shr_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_shr_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_shri_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i16x8_shri_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i16x8_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_add(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_add_sat_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_add_sat_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_add_sat_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_add_sat_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_sub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_sub_sat_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_sub_sat_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_sub_sat_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_sub_sat_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_mul(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_min_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_min_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_min_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_min_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_max_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_max_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_max_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_max_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_extadd_pairwise_i8x16_s_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i16x8_extadd_pairwise_i8x16_s(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_extadd_pairwise_i8x16_u_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i16x8_extadd_pairwise_i8x16_u(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_extmul_low_i8x16_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_extmul_low_i8x16_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_extmul_low_i8x16_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_extmul_low_i8x16_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_extmul_high_i8x16_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_extmul_high_i8x16_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_extmul_high_i8x16_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_extmul_high_i8x16_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_q15mulr_sat_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_q15mulr_sat_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_relaxed_q15mulr_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_relaxed_q15mulr_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_dot_i8x16_i7x16_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_dot_i8x16_i7x16_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_neg(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_alltrue_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_alltrue(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_bitmask_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_bitmask(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_shl_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_shl(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_shli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i32x4_shli(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32x4_shr_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_shr_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_shri_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i32x4_shri_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32x4_shr_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_shr_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_shri_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i32x4_shri_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32x4_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_add(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_sub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_mul(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_min_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_min_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_min_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_min_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_max_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_max_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_max_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_max_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_dot_i16x8_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_dot_i16x8_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_extadd_pairwise_i16x8_s_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_extadd_pairwise_i16x8_s(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_extadd_pairwise_i16x8_u_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_extadd_pairwise_i16x8_u(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_extmul_low_i16x8_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_extmul_low_i16x8_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_extmul_low_i16x8_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_extmul_low_i16x8_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_extmul_high_i16x8_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_extmul_high_i16x8_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_extmul_high_i16x8_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i32x4_extmul_high_i16x8_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64x2_neg(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_alltrue_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64x2_alltrue(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_shl_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_shl(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_shli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i64x2_shli(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64x2_shr_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_shr_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_shri_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i64x2_shri_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64x2_shr_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_shr_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_shri_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        Self::emit_i64x2_shri_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64x2_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_add(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_sub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_mul(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_extmul_low_i32x4_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_extmul_low_i32x4_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_extmul_low_i32x4_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_extmul_low_i32x4_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_extmul_high_i32x4_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_extmul_high_i32x4_s(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_extmul_high_i32x4_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i64x2_extmul_high_i32x4_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_bitmask_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64x2_bitmask(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_sconvert_i32x4_low_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64x2_sconvert_i32x4_low(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_sconvert_i32x4_high_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64x2_sconvert_i32x4_high(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_uconvert_i32x4_low_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64x2_uconvert_i32x4_low(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_uconvert_i32x4_high_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64x2_uconvert_i32x4_high(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_abs_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f16x8_abs(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_neg_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f16x8_neg(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_sqrt_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f16x8_sqrt(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_ceil_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f16x8_ceil(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_floor_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f16x8_floor(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_trunc_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f16x8_trunc(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_nearest_int_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f16x8_nearest_int(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        Self::emit_f16x8_add(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        Self::emit_f16x8_sub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        Self::emit_f16x8_mul(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_div_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        Self::emit_f16x8_div(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        Self::emit_f16x8_min(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        Self::emit_f16x8_max(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_pmin_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        Self::emit_f16x8_pmin(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_pmax_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        Self::emit_f16x8_pmax(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f32x4_abs(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f32x4_neg(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_sqrt_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f32x4_sqrt(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_ceil_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f32x4_ceil(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_floor_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f32x4_floor(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_trunc_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f32x4_trunc(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_nearest_int_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f32x4_nearest_int(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_add(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_sub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_mul(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_div_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_div(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_min(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_max(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_pmin_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_pmin(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_pmax_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_pmax(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_relaxed_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_relaxed_min(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_relaxed_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f32x4_relaxed_max(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f64x2_abs(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f64x2_neg(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_sqrt_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f64x2_sqrt(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_ceil_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f64x2_ceil(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_floor_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f64x2_floor(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_trunc_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f64x2_trunc(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_nearest_int_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f64x2_nearest_int(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_add(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_sub(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_mul(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_div_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_div(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_min(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_max(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_pmin_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_pmin(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_pmax_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_pmax(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_relaxed_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_relaxed_min(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_relaxed_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_f64x2_relaxed_max(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_convert_low_i32x4_s_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f64x2_convert_low_i32x4_s(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_convert_low_i32x4_u_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f64x2_convert_low_i32x4_u(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_trunc_sat_f64x2_s_zero_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_trunc_sat_f64x2_s_zero(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_trunc_sat_f64x2_u_zero_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_trunc_sat_f64x2_u_zero(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_demote_f64x2_zero_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f32x4_demote_f64x2_zero(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_promote_low_f32x4_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f64x2_promote_low_f32x4(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_sconvert_f32x4_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_sconvert_f32x4(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_uconvert_f32x4_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_uconvert_f32x4(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_sconvert_i32x4_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f32x4_sconvert_i32x4(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_uconvert_i32x4_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_f32x4_uconvert_i32x4(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_demote_f32x4_zero_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f16x8_demote_f32x4_zero(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_demote_f64x2_zero_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f16x8_demote_f64x2_zero(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_promote_low_f16x8_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f32x4_promote_low_f16x8(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_sconvert_f16x8_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_i16x8_sconvert_f16x8(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_uconvert_f16x8_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_i16x8_uconvert_f16x8(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_sconvert_i16x8_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f16x8_sconvert_i16x8(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_uconvert_i16x8_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        Self::emit_f16x8_uconvert_i16x8(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i8x16_sconvert_i16x8_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_sconvert_i16x8(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_uconvert_i16x8_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_uconvert_i16x8(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_sconvert_i32x4_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_sconvert_i32x4(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_uconvert_i32x4_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_uconvert_i32x4(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_sconvert_i8x16_low_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i16x8_sconvert_i8x16_low(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_sconvert_i8x16_high_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i16x8_sconvert_i8x16_high(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_uconvert_i8x16_low_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i16x8_uconvert_i8x16_low(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_uconvert_i8x16_high_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i16x8_uconvert_i8x16_high(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_sconvert_i16x8_low_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_sconvert_i16x8_low(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_sconvert_i16x8_high_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_sconvert_i16x8_high(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_uconvert_i16x8_low_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_uconvert_i16x8_low(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_uconvert_i16x8_high_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_uconvert_i16x8_high(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_s128_and_not_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_s128_and_not(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_rounding_average_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i8x16_rounding_average_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_rounding_average_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        Self::emit_i16x8_rounding_average_u(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i8x16_abs(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i16x8_abs(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i32x4_abs(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64x2_abs(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_qfma_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) -> bool {
        Self::emit_f16x8_qfma(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f16x8_qfms_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) -> bool {
        Self::emit_f16x8_qfms(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f32x4_qfma_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::emit_f32x4_qfma(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f32x4_qfms_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::emit_f32x4_qfms(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f64x2_qfma_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::emit_f64x2_qfma(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f64x2_qfms_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        Self::emit_f64x2_qfms(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    //
    // End of platform-specific part. //
    //

    #[inline]
    pub unsafe fn num_locals(this: *const Self) -> u32 { (*this).num_locals_ }

    #[inline]
    pub unsafe fn GetTotalFrameSize(this: *const Self) -> i32 { (*this).max_used_spill_offset_ }

    #[inline]
    pub unsafe fn local_kind(this: *mut Self, index: u32) -> ValueKind {
        let locals: *mut ValueKind = if (*this).num_locals_ <= Self::kInlineLocalKinds {
            &raw mut (*this).local_kinds_ as *mut ValueKind
        } else {
            *(*this).more_local_kinds_()
        };
        *locals.offset(index as isize)
    }

    #[inline]
    pub unsafe fn set_local_kind(this: *mut Self, index: u32, kind: ValueKind) {
        let locals: *mut ValueKind = if (*this).num_locals_ <= Self::kInlineLocalKinds {
            &raw mut (*this).local_kinds_ as *mut ValueKind
        } else {
            *(*this).more_local_kinds_()
        };
        *locals.offset(index as isize) = kind;
    }

    #[inline]
    pub unsafe fn cache_state(this: *mut Self) -> *mut LiftoffAssembler_CacheState { &raw mut (*this).cache_state_ }

    #[inline]
    pub unsafe fn cache_state_const(this: *const Self) -> *const LiftoffAssembler_CacheState {
        &raw const (*this).cache_state_
    }

    #[inline]
    pub unsafe fn did_bailout(this: *mut Self) -> bool { (*this).bailout_reason_ != kNoReason }

    #[inline]
    pub unsafe fn bailout_reason(this: *const Self) -> LiftoffBailoutReason { (*this).bailout_reason_ }

    #[inline]
    pub unsafe fn bailout_detail(this: *const Self) -> *const i8 { (*this).bailout_detail_ }

    pub const kInlineLocalKinds: u32 = 16;
}

/// This is subtle. In situations where control flow in the compiled function
/// does not return, it is safe to modify a frozen cache state, so long as it
/// is restored to its previous state afterwards.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveAndUnfreezeCacheState {
    pub original_: *mut LiftoffAssembler_CacheState,
    pub saved_state_: LiftoffAssembler_CacheState,
}

impl rt::Destroy for SaveAndUnfreezeCacheState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveAndUnfreezeCacheState) { SaveAndUnfreezeCacheState::dtor(this) }
}

impl SaveAndUnfreezeCacheState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, original: *mut LiftoffAssembler_CacheState, zone: *mut Zone) {
        (*this).original_ = original;
        LiftoffAssembler_CacheState::ctor(&raw mut (*this).saved_state_, zone);
        LiftoffAssembler_CacheState::Split(&raw mut (*this).saved_state_, original);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LiftoffAssembler_CacheState::Steal((*this).original_, &raw mut (*this).saved_state_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffStackSlots {
    pub slots_: base_SmallVector_fb147<LiftoffStackSlots_Slot, 8>,
    pub asm_: *mut LiftoffAssembler,
}

impl rt::Destroy for LiftoffStackSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiftoffStackSlots) { LiftoffStackSlots::dtor(this) }
}

impl LiftoffStackSlots {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<LiftoffStackSlots_Slot, 8>>::base_dtor_3888b(&raw mut (*this).slots_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, wasm_asm: *mut LiftoffAssembler) {
        <base_SmallVector_fb147<LiftoffStackSlots_Slot, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).slots_,
        );
        (*this).asm_ = wasm_asm;
    }

    #[inline]
    pub unsafe fn Add(
        this: *mut Self,
        src: *const LiftoffVarState,
        mut src_offset: u32,
        mut half: RegPairHalf,
        mut dst_slot: i32,
    ) {
        <base_SmallVector_fb147<LiftoffStackSlots_Slot, 8>>::emplace_back_0448(
            &raw mut (*this).slots_,
            src,
            &raw mut src_offset,
            &raw mut half,
            &raw mut dst_slot,
        );
    }

    #[inline]
    pub unsafe fn SortInPushOrder(this: *mut Self) {
        sort_Slot_ptr_Lambda(
            <base_SmallVector_fb147<LiftoffStackSlots_Slot, 8>>::begin(&raw mut (*this).slots_),
            <base_SmallVector_fb147<LiftoffStackSlots_Slot, 8>>::end(&raw mut (*this).slots_),
            LiftoffStackSlots_SortInPushOrder_Lambda { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffStackSlots_SortInPushOrder_Lambda {
    pub _empty: u8,
}

impl LiftoffStackSlots_SortInPushOrder_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const LiftoffStackSlots_Slot, b: *const LiftoffStackSlots_Slot) -> bool {
        (*a).dst_slot_ > (*b).dst_slot_
    }
}

/// A logical slot, which may occupy multiple stack slots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffStackSlots_Slot {
    pub src_: LiftoffVarState,
    pub src_offset_: u32,
    pub half_: RegPairHalf,
    pub dst_slot_: i32,
}

impl LiftoffStackSlots_Slot {
    #[inline]
    pub unsafe fn new(src: LiftoffVarState, src_offset: u32, half: RegPairHalf, dst_slot: i32) -> Self {
        Self { src_: src, src_offset_: src_offset, half_: half, dst_slot_: dst_slot }
    }
}
