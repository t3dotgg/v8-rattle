// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/liftoff-assembler-inl.h, src/wasm/baseline/liftoff-assembler.cc, src/wasm/baseline/liftoff-assembler.h

use std::ptr;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, SMI_TAG_SIZE};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::sort_with_comp_ptr_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::iterator::ne;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::optional_3;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::variant::variant_3;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::platform::memory::{free, malloc};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerBuffer, AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::register::add_argument_padding_slots;
use crate::src::codegen::safepoint_table::SafepointTableBuilderSafepoint;
use crate::src::codegen::signature::{FunctionSig, Signature};
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{NO_REG, RETURN_REGISTER0, Register, WASM_IMPLICIT_ARG_REGISTER};
use crate::src::common::globals::{INT32_SIZE, SYSTEM_POINTER_SIZE, TAGGED_SIZE, UINT32_SIZE, WasmCodePointer};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::copies::base::macros::round_up_value_i32;
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::code_sandboxing_mode::CodeSandboxingMode;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::baseline::liftoff_bailout_reasons::LiftoffBailoutReason;
use crate::src::wasm::baseline::liftoff_register::{
    AFTER_MAX_LIFTOFF_REG_CODE, FP_CACHE_REG_LIST, GP_CACHE_REG_LIST, HAS_INDEPENDENT_SIMD128_REGS, LiftoffRegList,
    LiftoffRegister, NEED_I64_REG_PAIR, NEED_S128_REG_PAIR, RegClass, RegPairHalf, get_cache_reg_list,
    needs_fp_reg_pair, needs_gp_reg_pair, print_liftoff_register, reg_class_for,
};
use crate::src::wasm::baseline::liftoff_varstate::{LiftoffVarState, LiftoffVarStateLocation};
use crate::src::wasm::baseline::parallel_move::ParallelMove;
use crate::src::wasm::value_type::{LoadType, LoadTypeValue, StoreType, StoreTypeValue, ValueKind, is_reference, name};
use crate::src::wasm::wasm_linkage::{
    FP_RETURN_REGISTERS, GP_PARAM_REGISTERS, GP_RETURN_REGISTERS, SIMD128_RETURN_REGISTERS,
};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{IntVector, SmallZoneVector};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::smi_values_are31_bits, src::common::globals::MAX_INT};

#[inline]
pub unsafe fn negate(cond: Condition) -> Condition {
    match cond {
        Condition::Equal => Condition::NOT_EQUAL,
        Condition::NotEqual => Condition::EQUAL,
        Condition::Less => Condition::GREATER_THAN_EQUAL,
        Condition::LessEqual => Condition::GREATER_THAN,
        Condition::GreaterEqual => Condition::LESS_THAN,
        Condition::Greater => Condition::LESS_THAN_EQUAL,
        Condition::Below => Condition::UNSIGNED_GREATER_THAN_EQUAL,
        Condition::BelowEqual => Condition::UNSIGNED_GREATER_THAN,
        Condition::AboveEqual => Condition::UNSIGNED_LESS_THAN,
        Condition::Above => Condition::UNSIGNED_LESS_THAN_EQUAL,
        _ => unreachable!(),
    }
}

#[inline]
pub unsafe fn flip(cond: Condition) -> Condition {
    match cond {
        Condition::Equal => Condition::EQUAL,
        Condition::NotEqual => Condition::NOT_EQUAL,
        Condition::Less => Condition::GREATER_THAN,
        Condition::LessEqual => Condition::GREATER_THAN_EQUAL,
        Condition::GreaterEqual => Condition::LESS_THAN_EQUAL,
        Condition::Greater => Condition::LESS_THAN,
        Condition::Below => Condition::UNSIGNED_GREATER_THAN,
        Condition::BelowEqual => Condition::UNSIGNED_GREATER_THAN_EQUAL,
        Condition::AboveEqual => Condition::UNSIGNED_LESS_THAN_EQUAL,
        Condition::Above => Condition::UNSIGNED_LESS_THAN,
        _ => unreachable!(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreezeCacheState {
    pub _empty: u8,
}

impl FreezeCacheState {
    #[inline]
    pub unsafe fn new(assm: Ptr<LiftoffAssembler>) -> Self { Self { _empty: 0 } }
}

rt::forward!(FreezeCacheState as NewWithZone<Ptr<LiftoffAssembler>, false, (), (), (), false>: new(assm: Ptr<LiftoffAssembler>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffAssembler {
    pub base: Assembler,
    pub isolate: Ptr<Isolate>,
    /// This handle will be patched with the code object on installation.
    pub code_object: Handle_2<HeapObject>,
    /// Whether ROOT_REGISTER has been initialized.
    pub root_array_available: bool,
    /// Emit a C call to abort instead of a runtime call.
    pub hard_abort: bool,
    pub has_frame: bool,
    /// The sandboxing mode of the generated code.
    ///
    /// By default, we assume that the generated code runs sandboxed (e.g. when
    /// generating JS- or Wasm code at runtime) but we will update this for
    /// example when generating code for an unsandboxed builtin.
    pub sandboxing_mode: CodeSandboxingMode,
    /// May be set while generating builtins.
    pub maybe_builtin: Builtin,
    pub comment_depth: i32,
    pub num_locals: u32,
    pub local_kinds: [ValueKind; LiftoffAssembler::INLINE_LOCAL_KINDS as usize],
    pub cache_state: CacheState,
    /// The maximum spill offset for slots in the value stack.
    pub max_used_spill_offset: i32,
    /// The amount of memory needed for register spills in OOL code.
    pub ool_spill_space_size: i32,
    /// The maximum number of stack slots used for pushed call arguments.
    pub max_pushed_argument_slots: i32,
    pub bailout_reason: LiftoffBailoutReason,
    pub bailout_detail: Ptr<i8>,
}

impl LiftoffAssembler {
    #[inline(always)]
    pub unsafe fn more_local_kinds(&self) -> Ptr<Ptr<ValueKind>> {
        Ptr::new(&raw const self.local_kinds as *mut Ptr<ValueKind>)
    }
}

rt::derives!(LiftoffAssembler, base: Assembler);
const _: () = assert!(!NEED_I64_REG_PAIR);
const _: () = assert!(size_of::<ValueKind>() == 1, "Reconsider this inlining if ValueKind gets bigger");

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CacheState {
    /// TODO(jkummerow): Wrap all accesses to {stack_state} in accessors that
    /// check {frozen}.
    pub stack_state: SmallZoneVector<LiftoffVarState, 16>,
    pub used_registers: LiftoffRegList,
    pub register_use_count: [u32; AFTER_MAX_LIFTOFF_REG_CODE as usize],
    pub last_spilled_regs: LiftoffRegList,
    pub cached_instance_data: Register,
    /// The index of the cached memory start, or {NO_CACHED_MEM_INDEX} if none is
    /// cached ({cached_mem_start} will be {no_reg} in that case).
    pub cached_mem_index: i32,
    pub cached_mem_start: Register,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SpillLocation {
    TopOfStack,
    StackSlots,
}

impl CacheState {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.stack_state.construct::<{ INLINE_SIZE_16 }>(zone);
        self.m().used_registers = LiftoffRegList::new();
        self.m().register_use_count = [0; AFTER_MAX_LIFTOFF_REG_CODE as usize];
        self.m().last_spilled_regs = LiftoffRegList::new();
        self.m().cached_instance_data = NO_REG;
        self.m().cached_mem_index = Self::NO_CACHED_MEM_INDEX;
        self.m().cached_mem_start = NO_REG;
    }

    /// Allow move construction and move assignment.
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.stack_state.construct_move::<{ INLINE_SIZE_16 }>(other.stack_state.p());
        self.m().used_registers = other.used_registers;
        self.m().register_use_count = other.register_use_count;
        self.m().last_spilled_regs = other.last_spilled_regs;
        self.m().cached_instance_data = other.cached_instance_data;
        self.m().cached_mem_index = other.cached_mem_index;
        self.m().cached_mem_start = other.cached_mem_start;
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.stack_state.assign_move(other.stack_state.p());
        self.m().used_registers = other.used_registers;
        self.m().register_use_count = other.register_use_count;
        self.m().last_spilled_regs = other.last_spilled_regs;
        self.m().cached_instance_data = other.cached_instance_data;
        self.m().cached_mem_index = other.cached_mem_index;
        self.m().cached_mem_start = other.cached_mem_start;
        self.p()
    }

    pub const NO_CACHED_MEM_INDEX: i32 = -1;

    #[inline]
    pub unsafe fn has_unused_register_reg_class(&self, rc: RegClass, pinned: LiftoffRegList) -> bool {
        if NEED_I64_REG_PAIR && matches!(rc, RegClass::GP_REG_PAIR) {
            let available_regs = GP_CACHE_REG_LIST.mask_out(self.used_registers).mask_out(pinned);
            return available_regs.get_num_regs_set() >= 2;
        } else if NEED_S128_REG_PAIR && matches!(rc, RegClass::FP_REG_PAIR) {
            let available_regs = FP_CACHE_REG_LIST.mask_out(self.used_registers).mask_out(pinned);
            return available_regs.has_adjacent_fp_regs_set();
        }
        let candidates = get_cache_reg_list(rc);
        self.has_unused_register(candidates.mask_out(pinned))
    }

    #[inline]
    pub unsafe fn has_unused_register(&self, candidates: LiftoffRegList) -> bool {
        let available_regs = candidates.mask_out(self.used_registers);
        !available_regs.is_empty()
    }

    #[inline]
    pub unsafe fn unused_register(&self, rc: RegClass, pinned: LiftoffRegList) -> LiftoffRegister {
        if NEED_I64_REG_PAIR && matches!(rc, RegClass::GP_REG_PAIR) {
            let low = pinned.set_liftoff_register(self.unused_register(RegClass::GpReg, pinned)).gp();
            let high = self.unused_register(RegClass::GpReg, pinned).gp();
            return LiftoffRegister::for_pair(low, high);
        } else if NEED_S128_REG_PAIR && matches!(rc, RegClass::FP_REG_PAIR) {
            let available_regs = FP_CACHE_REG_LIST.mask_out(self.used_registers).mask_out(pinned);
            let low = available_regs.get_adjacent_fp_regs_set().get_first_reg_set().fp();
            rt::dcheck!(self.is_free(LiftoffRegister::for_fp_pair(low)));
            return LiftoffRegister::for_fp_pair(low);
        }
        let candidates = get_cache_reg_list(rc);
        self.unused_register_liftoff_reg_list(candidates, pinned)
    }

    #[inline]
    pub unsafe fn unused_register_liftoff_reg_list(
        &self,
        candidates: LiftoffRegList,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        let available_regs = candidates.mask_out(self.used_registers).mask_out(pinned);
        available_regs.get_first_reg_set()
    }

    /// Volatile registers are registers which are used for caching values that
    /// can easily be reloaded. Those are returned first if we run out of free
    /// registers.
    #[inline]
    pub unsafe fn has_volatile_register(&self, candidates: LiftoffRegList) -> bool {
        (self.cached_instance_data.ne(NO_REG.base) && candidates.has_register(self.cached_instance_data))
            || (self.cached_mem_start.ne(NO_REG.base) && candidates.has_register(self.cached_mem_start))
    }

    #[inline]
    pub unsafe fn take_volatile_register(&self, candidates: LiftoffRegList) -> LiftoffRegister {
        // DCHECK(!frozen);
        rt::dcheck!(self.has_volatile_register(candidates));
        let reg: Register;
        if self.cached_instance_data.ne(NO_REG.base) && candidates.has_register(self.cached_instance_data) {
            reg = self.cached_instance_data;
            self.m().cached_instance_data = NO_REG;
        } else {
            rt::dcheck!(candidates.has_register(self.cached_mem_start));
            reg = self.cached_mem_start;
            self.m().cached_mem_start = NO_REG;
            self.m().cached_mem_index = Self::NO_CACHED_MEM_INDEX;
        }
        let ret_ = LiftoffRegister::new(reg);
        rt::dcheck!(1 == *self.register_use_count.p().cast::<u32>().offset(ret_.liftoff_code() as isize));
        *self.register_use_count.p().cast::<u32>().offset(ret_.liftoff_code() as isize).m() = 0;
        self.used_registers.clear(ret_);
        ret_
    }

    #[inline]
    pub unsafe fn set_cache_register(&self, cache: Ptr<Register>, reg: Register) {
        // DCHECK(!frozen);
        // DCHECK_EQ(no_reg, *cache);
        *cache.m() = reg;
        let liftoff_code = LiftoffRegister::new(reg).liftoff_code();
        rt::dcheck!(0 == *self.register_use_count.p().cast::<u32>().offset(liftoff_code as isize));
        *self.register_use_count.p().cast::<u32>().offset(liftoff_code as isize).m() = 1;
        self.used_registers.set(reg);
    }

    #[inline]
    pub unsafe fn set_instance_cache_register(&self, reg: Register) {
        self.set_cache_register(self.cached_instance_data.p(), reg);
    }

    #[inline]
    pub unsafe fn set_mem_start_cache_register(&self, reg: Register, memory_index: i32) {
        self.set_cache_register(self.cached_mem_start.p(), reg);
        rt::dcheck!(Self::NO_CACHED_MEM_INDEX == self.cached_mem_index);
        self.m().cached_mem_index = memory_index;
    }

    #[inline]
    pub unsafe fn try_set_cached_instance_register(&self, pinned: LiftoffRegList) -> Register {
        // DCHECK_EQ(no_reg, cached_instance_data);
        let available_regs = GP_CACHE_REG_LIST.mask_out(pinned).mask_out(self.used_registers);
        if available_regs.is_empty() {
            return NO_REG;
        }
        // Prefer the {WASM_IMPLICIT_ARG_REGISTER}, because that's where the
        // instance data initially is, and where it needs to be for calls.
        let new_cache_reg: Register = if available_regs.has_register(WASM_IMPLICIT_ARG_REGISTER) {
            WASM_IMPLICIT_ARG_REGISTER
        } else {
            available_regs.get_first_reg_set().gp()
        };
        self.set_instance_cache_register(new_cache_reg);
        // DCHECK_EQ(new_cache_reg, cached_instance_data);
        new_cache_reg
    }

    #[inline(always)]
    pub unsafe fn clear_cache_register(&self, cache: Ptr<Register>) {
        // DCHECK(!frozen);
        if (*cache).eq(NO_REG.base) {
            return;
        }
        let liftoff_code = LiftoffRegister::new(*cache).liftoff_code();
        rt::dcheck!(1 == *self.register_use_count.p().cast::<u32>().offset(liftoff_code as isize));
        *self.register_use_count.p().cast::<u32>().offset(liftoff_code as isize).m() = 0;
        self.used_registers.clear_register(*cache);
        *cache.m() = NO_REG;
    }

    #[inline]
    pub unsafe fn clear_cached_instance_register(&self) { self.clear_cache_register(self.cached_instance_data.p()); }

    #[inline]
    pub unsafe fn clear_cached_mem_start_register(&self) {
        if self.cached_mem_index == Self::NO_CACHED_MEM_INDEX {
            return;
        }
        self.m().cached_mem_index = Self::NO_CACHED_MEM_INDEX;
        // DCHECK_NE(no_reg, cached_mem_start);
        self.clear_cache_register(self.cached_mem_start.p());
    }

    #[inline]
    pub unsafe fn clear_all_cache_registers(&self) {
        self.clear_cached_instance_register();
        self.clear_cached_mem_start_register();
    }

    #[inline]
    pub unsafe fn inc_used(&self, reg: LiftoffRegister) {
        // DCHECK(!frozen);
        if reg.is_pair() {
            self.inc_used(reg.low());
            self.inc_used(reg.high());
            return;
        }
        self.used_registers.set_liftoff_register(reg);
        rt::dcheck!(MAX_INT as u32 > *self.register_use_count.p().cast::<u32>().offset(reg.liftoff_code() as isize));
        let p = self.register_use_count.p().cast::<u32>().offset(reg.liftoff_code() as isize);
        *p.m() = (*p).wrapping_add(1);
    }

    /// Returns whether this was the last use.
    #[inline]
    pub unsafe fn dec_used(&self, reg: LiftoffRegister) {
        // Note that we do not DCHECK(!frozen) here due to a special case: When
        // performign a call_indirect, we first create an OOL trap label (which
        // freezes the state to make sure that the safe point table remains valid)
        // and then we drop values (which doesn't invalidate safe point table, so
        // it is actually fine to do it.)
        rt::dcheck!(self.is_used(reg));
        if reg.is_pair() {
            self.dec_used(reg.low());
            self.dec_used(reg.high());
            return;
        }
        let code = reg.liftoff_code();
        rt::dcheck!(0 < *self.register_use_count.p().cast::<u32>().offset(code as isize));
        let p = self.register_use_count.p().cast::<u32>().offset(code as isize);
        *p.m() = (*p).wrapping_sub(1);
        if *p == 0 {
            self.used_registers.clear(reg);
        }
    }

    #[inline]
    pub unsafe fn is_used(&self, reg: LiftoffRegister) -> bool {
        if reg.is_pair() {
            return self.is_used(reg.low()) || self.is_used(reg.high());
        }
        let used = self.used_registers.has(reg);
        rt::dcheck!(used == (*self.register_use_count.p().cast::<u32>().offset(reg.liftoff_code() as isize) != 0));
        used
    }

    #[inline]
    pub unsafe fn get_use_count(&self, mut reg: LiftoffRegister) -> u32 {
        if reg.is_pair() {
            rt::dcheck!(
                *self.register_use_count.p().cast::<u32>().offset(reg.low().liftoff_code() as isize)
                    == *self.register_use_count.p().cast::<u32>().offset(reg.high().liftoff_code() as isize)
            );
            reg = reg.low();
        }
        rt::dcheck!(rt::len(self.register_use_count.p()) as i128 > reg.liftoff_code() as i128);
        *self.register_use_count.p().cast::<u32>().offset(reg.liftoff_code() as isize)
    }

    #[inline]
    pub unsafe fn clear_used(&self, reg: LiftoffRegister) {
        // DCHECK(!frozen);
        if reg.is_pair() {
            self.clear_used(reg.low());
            self.clear_used(reg.high());
            return;
        }
        *self.register_use_count.p().cast::<u32>().offset(reg.liftoff_code() as isize).m() = 0;
        self.used_registers.clear(reg);
    }

    #[inline]
    pub unsafe fn is_free(&self, reg: LiftoffRegister) -> bool { !self.is_used(reg) }

    #[inline]
    pub unsafe fn reset_used_registers(&self) {
        // DCHECK(!frozen);
        self.m().used_registers = LiftoffRegList::new();
        rt::memset_inline(
            self.register_use_count.p().cast::<rt::c_void>(),
            0i32,
            size_of::<[u32; AFTER_MAX_LIFTOFF_REG_CODE as usize]>(),
        );
    }

    #[inline]
    pub unsafe fn get_next_spill_reg(&self, candidates: LiftoffRegList) -> LiftoffRegister {
        // DCHECK(!frozen);
        rt::dcheck!(!candidates.is_empty());
        // This method should only be called if none of the candidates is free.
        rt::dcheck!(candidates.mask_out(self.used_registers).is_empty());
        let mut unspilled = candidates.mask_out(self.last_spilled_regs);
        if unspilled.is_empty() {
            unspilled = candidates;
            self.m().last_spilled_regs = LiftoffRegList::new();
        }
        let reg = unspilled.get_first_reg_set();
        reg
    }

    #[inline]
    pub unsafe fn stack_height(&self) -> u32 { self.stack_state.size() as u32 }

    /// Make the copy assignment operator private (to be used from {split()}).
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.stack_state.assign(other.stack_state.p());
        self.m().used_registers = other.used_registers;
        self.m().register_use_count = other.register_use_count;
        self.m().last_spilled_regs = other.last_spilled_regs;
        self.m().cached_instance_data = other.cached_instance_data;
        self.m().cached_mem_index = other.cached_mem_index;
        self.m().cached_mem_start = other.cached_mem_start;
        self.p()
    }
}

/// Performs operations on the top {arity} value stack entries and optionally
/// on locals that would (very likely) have to be done by branches. Doing this
/// up front avoids making each subsequent (conditional) branch repeat this
/// work.
/// Locals can be ignored when branching to the end of the function to the
/// implicit return.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IgnoreLocals {
    IncludeLocals = 0,
    IgnoreLocals = 1,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JumpDirection {
    ForwardJump,
    BackwardJump,
}

/// Parallel register move: For a list of tuples <dst, src, kind>, move the
/// {src} register of kind {kind} into {dst}. If {src} equals {dst}, ignore
/// that tuple.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelRegisterMoveTuple {
    pub dst: LiftoffRegister,
    pub src: LiftoffRegister,
    pub kind: ValueKind,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LiftoffAssemblerEndianness {
    Native,
    Little,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SmiCheckMode {
    JumpOnSmi,
    JumpOnNotSmi,
}

impl LiftoffAssembler {
    /// Each slot in our stack frame currently has exactly 8 bytes.
    pub const STACK_SLOT_SIZE: i32 = 8;

    pub const INT_PTR_KIND: ValueKind = if SYSTEM_POINTER_SIZE == INT32_SIZE { ValueKind::I32 } else { ValueKind::I64 };

    /// A tagged value known to be a Smi can be treated like a ptr-sized int.
    pub const SMI_KIND: ValueKind = if TAGGED_SIZE == INT32_SIZE { ValueKind::I32 } else { ValueKind::I64 };

    /// Whether {store_const} is supported for the given store type and constant
    /// value.
    #[inline]
    pub unsafe fn can_store_const(type_: StoreType, value: i32) -> bool {
        if matches!(type_.value(), StoreTypeValue::F32StoreF16) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.cache_state.stack_state.get_allocator().zone() }

    /// Load a cache slot to a free register.
    #[inline(always)]
    pub unsafe fn load_to_register(&self, slot: LiftoffVarState, pinned: LiftoffRegList) -> LiftoffRegister {
        if slot.is_reg() {
            return slot.reg();
        }
        self.load_to_register_slow(slot, pinned)
    }

    /// Load a cache slot to a register that has no other uses, so it can be
    /// modified.
    #[inline]
    pub unsafe fn load_to_modifiable_register(&self, slot: LiftoffVarState, pinned: LiftoffRegList) -> LiftoffRegister {
        let reg = self.load_to_register(slot, pinned);
        // TODO(jkummerow): The following line is overly optimistic, as long as
        // we don't pop the VarState, the register will never be considered free.
        if self.cache_state_mut().is_free(reg) && !pinned.has(reg) {
            return reg;
        }
        let new_reg = self.get_unused_register_reg_class(reg.reg_class(), pinned);
        // {new_reg} could be equal to {reg}, but it's unused by the stack now.
        // Also, {reg} still holds the previous value, even if it was spilled.
        if !new_reg.eq(reg) {
            self.move_liftoff_register(new_reg, reg, slot.kind());
        }
        new_reg
    }

    /// Pop a VarState from the stack, updating the register use count accordingly.
    #[inline(always)]
    pub unsafe fn pop_var_state(&self) -> LiftoffVarState {
        // DCHECK(!cache_state.frozen);
        // DCHECK(!cache_state.stack_state.empty());
        let slot = *self.cache_state.stack_state.back_mut();
        self.cache_state.stack_state.pop_back(1);
        if slot.is_reg() {
            self.cache_state.dec_used(slot.reg());
        }
        slot
    }

    #[inline(always)]
    pub unsafe fn pop_to_register(&self, pinned: LiftoffRegList) -> LiftoffRegister {
        let slot = self.pop_var_state();
        self.load_to_register(slot, pinned)
    }

    /// Use this to pop a value into a register that has no other uses, so it
    /// can be modified.
    #[inline]
    pub unsafe fn pop_to_modifiable_register(&self, pinned: LiftoffRegList) -> LiftoffRegister {
        let kind = self.cache_state.stack_state.back_mut().kind();
        let reg = self.pop_to_register(pinned);
        if self.cache_state_mut().is_free(reg) && !pinned.has(reg) {
            return reg;
        }
        let new_reg = self.get_unused_register_reg_class(reg.reg_class(), pinned);
        // {new_reg} could be equal to {reg}, but it's unused by the stack now.
        // Also, {reg} still holds the previous value, even if it was spilled.
        if !new_reg.eq(reg) {
            self.move_liftoff_register(new_reg, reg, kind);
        }
        new_reg
    }

    /// Returns the register which holds the value of stack slot {index}. If the
    /// value is not stored in a register yet, a register is allocated for it. The
    /// register is then assigned to the stack slot. The value stack height is not
    /// modified. The top of the stack is index 0, i.e. {pop_to_register()} and
    /// {peek_to_register(0)} should result in the same register.
    /// When the value is finally popped, the use counter of its register has to be
    /// decremented. This can be done by popping the value with {drop_values}.
    #[inline]
    pub unsafe fn peek_to_register(&self, index: i32, pinned: LiftoffRegList) -> LiftoffRegister {
        // DCHECK_LT(index, cache_state.stack_state.size());
        let slot = self.cache_state.stack_state.end_mut().offset((-1 - index) as isize);
        if slot.is_reg() {
            return slot.reg();
        }
        let reg = self.load_to_register(*slot, pinned);
        self.cache_state.inc_used(reg);
        slot.make_register(reg);
        reg
    }

    #[inline]
    pub unsafe fn drop_values(&self, count: i32) {
        // DCHECK(!cache_state.frozen);
        // DCHECK_GE(cache_state.stack_state.size(), count);
        let range = vector_of_with_size(
            self.cache_state.stack_state.end_mut().offset((count as isize).wrapping_neg()),
            count as usize,
        );
        for slot in rt::each(range.begin(), range.end()) {
            if slot.is_reg() {
                self.cache_state.dec_used(slot.reg());
            }
        }
        self.cache_state.stack_state.pop_back(count as usize);
    }

    /// Get an unused register for class {rc}, reusing one of {try_first} if
    /// possible. May return a register from {pinned}.
    #[inline]
    pub unsafe fn get_unused_register_reg_class_liftoff_register(
        &self,
        rc: RegClass,
        try_first: initializer_list<LiftoffRegister>,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        // DCHECK(!cache_state.frozen);
        for reg in rt::values(try_first.begin(), try_first.end()) {
            rt::dcheck!(reg.reg_class() == rc);
            if self.cache_state.is_free(reg) {
                return reg;
            }
        }
        self.get_unused_register_reg_class(rc, pinned)
    }

    /// Get an unused register for class {rc}, excluding registers from {pinned},
    /// potentially spilling to free one.
    #[inline]
    pub unsafe fn get_unused_register_reg_class(&self, rc: RegClass, pinned: LiftoffRegList) -> LiftoffRegister {
        // DCHECK(!cache_state.frozen);
        if NEED_I64_REG_PAIR && matches!(rc, RegClass::GP_REG_PAIR) {
            let candidates = GP_CACHE_REG_LIST.mask_out(pinned);
            let low = candidates.clear(self.get_unused_register(candidates)).gp();
            let high = self.get_unused_register(candidates).gp();
            return LiftoffRegister::for_pair(low, high);
        } else if NEED_S128_REG_PAIR && matches!(rc, RegClass::FP_REG_PAIR) {
            // FP_REG_PAIR specific logic here because we need adjacent registers, not
            // just any two registers (like GP_REG_PAIR).
            if self.cache_state.has_unused_register_reg_class(rc, pinned) {
                return self.cache_state.unused_register(rc, pinned);
            }
            let low_fp = self.spill_adjacent_fp_registers(pinned).fp();
            return LiftoffRegister::for_fp_pair(low_fp);
        }
        let candidates = get_cache_reg_list(rc).mask_out(pinned);
        self.get_unused_register(candidates)
    }

    /// Get an unused register of {candidates}, potentially spilling to free one.
    #[inline]
    pub unsafe fn get_unused_register(&self, candidates: LiftoffRegList) -> LiftoffRegister {
        // DCHECK(!cache_state.frozen);
        rt::dcheck!(!candidates.is_empty());
        if self.cache_state.has_unused_register(candidates) {
            return self.cache_state.unused_register_liftoff_reg_list(candidates, LiftoffRegList::new());
        }
        self.spill_one_register(candidates)
    }

    /// Spills all passed registers.
    #[inline]
    pub unsafe fn spill_registers(&self, regs: Register, regs_2: Register) {
        let mut t = rt::room!([LiftoffRegister; 2]);
        *t.p().cast::<LiftoffRegister>().m() = LiftoffRegister::new(regs);
        *t.p().cast::<LiftoffRegister>().add(1).m() = LiftoffRegister::new(regs_2);
        let range = initializer_list::<LiftoffRegister>::of(t.p().raw());
        for r in rt::values(range.begin(), range.end()) {
            if self.cache_state.is_free(r) {
                continue;
            }
            self.spill_register(r);
            // DCHECK(cache_state.is_free(r));
        }
    }

    /// Call this method whenever spilling something, such that the number of used
    /// spill slot can be tracked and the stack frame will be allocated big enough.
    #[inline]
    pub unsafe fn record_used_spill_offset(&self, offset: i32) {
        if offset >= self.max_used_spill_offset {
            self.m().max_used_spill_offset = offset;
        }
    }

    #[inline]
    pub unsafe fn record_ool_spill_space_size(&self, size: i32) {
        if size > self.ool_spill_space_size {
            self.m().ool_spill_space_size = size;
        }
    }

    #[inline]
    pub unsafe fn record_pushed_call_args(&self, slots: i32) {
        if slots > self.max_pushed_argument_slots {
            self.m().max_pushed_argument_slots = slots;
        }
    }

    pub unsafe fn atomic_add_plain(
        p0: *mut Self,
        p1: u8,
        p2: u8,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
        p7: *mut u32,
        p8: bool,
        p9: u32,
    ) {
        (*p0).atomic_add(
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            Ptr::new(p7),
            p8,
        )
    }

    pub unsafe fn atomic_sub_plain(
        p0: *mut Self,
        p1: u8,
        p2: u8,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
        p7: *mut u32,
        p8: bool,
        p9: u32,
    ) {
        (*p0).atomic_sub(
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            Ptr::new(p7),
            p8,
        )
    }

    pub unsafe fn atomic_and_plain(
        p0: *mut Self,
        p1: u8,
        p2: u8,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
        p7: *mut u32,
        p8: bool,
        p9: u32,
    ) {
        (*p0).atomic_and(
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            Ptr::new(p7),
            p8,
        )
    }

    pub unsafe fn atomic_or_plain(
        p0: *mut Self,
        p1: u8,
        p2: u8,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
        p7: *mut u32,
        p8: bool,
        p9: u32,
    ) {
        (*p0).atomic_or(
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            Ptr::new(p7),
            p8,
        )
    }

    pub unsafe fn atomic_xor_plain(
        p0: *mut Self,
        p1: u8,
        p2: u8,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
        p7: *mut u32,
        p8: bool,
        p9: u32,
    ) {
        (*p0).atomic_xor(
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            Ptr::new(p7),
            p8,
        )
    }

    pub unsafe fn atomic_exchange_plain(
        p0: *mut Self,
        p1: u8,
        p2: u8,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
        p7: *mut u32,
        p8: bool,
        p9: u32,
    ) {
        (*p0).atomic_exchange(
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            Ptr::new(p7),
            p8,
        )
    }

    pub unsafe fn emit_i32_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32_add(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_addi_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i32_addi(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32_sub(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_subi_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i32_subi(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32_mul(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_and_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32_and(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_andi_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i32_andi(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_or_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32_or(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_ori_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i32_ori(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_xor_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32_xor(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_xori_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i32_xori(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_shl_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32_shl(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_shli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i32_shli(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_sar_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32_sar(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_sari_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i32_sari(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_shr_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32_shr(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32_shri_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i32_shri(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32_clz_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32_clz(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32_ctz_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32_ctz(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64_add(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_addi_plain(p0: *mut Self, p1: u8, p2: u8, p3: isize) {
        (*p0).emit_i64_addi(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64_sub(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64_mul(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_and_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64_and(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_andi_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i64_andi(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_or_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64_or(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_ori_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i64_ori(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_xor_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64_xor(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_xori_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i64_xori(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_shl_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64_shl(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_shli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i64_shli(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_sar_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64_sar(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_sari_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i64_sari(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_shr_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64_shr(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_shri_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i64_shri(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_rol_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64_rol(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_roli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i64_roli(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_ror_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64_ror(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64_rori_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i64_rori(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64_clz_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64_clz(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_ctz_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64_ctz(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32_add(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32_sub(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32_mul(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_div_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32_div(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32_min(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32_max(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_copysign_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32_copysign(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f32_abs(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f32_neg(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_ceil_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f32_ceil(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_floor_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f32_floor(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_trunc_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f32_trunc(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_nearest_int_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f32_nearest_int(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32_sqrt_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f32_sqrt(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64_add(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64_sub(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64_mul(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_div_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64_div(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64_min(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64_max(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_copysign_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64_copysign(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f64_abs(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f64_neg(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_ceil_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f64_ceil(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_floor_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f64_floor(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_trunc_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f64_trunc(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_nearest_int_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f64_nearest_int(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64_sqrt_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f64_sqrt(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32_signextend_i8_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32_signextend_i8(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32_signextend_i16_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32_signextend_i16(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_signextend_i8_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64_signextend_i8(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_signextend_i16_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64_signextend_i16(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_signextend_i32_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64_signextend_i32(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32_eqz_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32_eqz(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32_set_cond_plain(p0: *mut Self, p1: i32, p2: u8, p3: u8, p4: u8) {
        (*p0).emit_i32_set_cond(Condition::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_i64_eqz_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64_eqz(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_set_cond_plain(p0: *mut Self, p1: i32, p2: u8, p3: u8, p4: u8) {
        (*p0).emit_i64_set_cond(Condition::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f32_set_cond_plain(p0: *mut Self, p1: i32, p2: u8, p3: u8, p4: u8) {
        (*p0).emit_f32_set_cond(Condition::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f64_set_cond_plain(p0: *mut Self, p1: i32, p2: u8, p3: u8, p4: u8) {
        (*p0).emit_f64_set_cond(Condition::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_i32x4_relaxed_trunc_f32x4_s_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_relaxed_trunc_f32x4_s(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_relaxed_trunc_f32x4_u_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_relaxed_trunc_f32x4_u(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_relaxed_trunc_f64x2_s_zero_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_relaxed_trunc_f64x2_s_zero(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_relaxed_trunc_f64x2_u_zero_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_relaxed_trunc_f64x2_u_zero(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_s128_relaxed_laneselect_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8, p5: i32) {
        (*p0).emit_s128_relaxed_laneselect(
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            rt::same_bytes(p3),
            rt::same_bytes(p4),
            p5,
        )
    }

    pub unsafe fn emit_i8x16_popcnt_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i8x16_popcnt(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i8x16_splat_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i8x16_splat(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_splat_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i16x8_splat(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_splat_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_splat(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_splat_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64x2_splat(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_splat_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f32x4_splat(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_splat_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f64x2_splat(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i8x16_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_eq(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_ne(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_gt_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_gt_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_gt_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_gt_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_ge_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_ge_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_ge_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_ge_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_eq(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_ne(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_gt_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_gt_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_gt_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_gt_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_ge_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_ge_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_ge_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_ge_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_eq(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_ne(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_gt_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_gt_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_gt_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_gt_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_ge_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_ge_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_ge_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_ge_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_eq(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_ne(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_gt_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_gt_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_ge_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_ge_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        (*p0).emit_f16x8_eq(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        (*p0).emit_f16x8_ne(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_lt_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        (*p0).emit_f16x8_lt(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_le_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        (*p0).emit_f16x8_le(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_eq(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_ne(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_lt_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_lt(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_le_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_le(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_eq_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_eq(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_ne_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_ne(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_lt_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_lt(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_le_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_le(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_s128_not_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_s128_not(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_s128_and_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_s128_and(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_s128_or_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_s128_or(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_s128_xor_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_s128_xor(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_s128_select_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        (*p0).emit_s128_select(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_i8x16_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i8x16_neg(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_v128_anytrue_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_v128_anytrue(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i8x16_alltrue_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i8x16_alltrue(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i8x16_bitmask_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i8x16_bitmask(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i8x16_shl_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_shl(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_shli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i8x16_shli(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i8x16_shr_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_shr_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_shri_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i8x16_shri_s(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i8x16_shr_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_shr_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_shri_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i8x16_shri_u(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i8x16_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_add(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_add_sat_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_add_sat_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_add_sat_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_add_sat_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_sub(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_sub_sat_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_sub_sat_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_sub_sat_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_sub_sat_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_min_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_min_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_min_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_min_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_max_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_max_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_max_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_max_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i16x8_neg(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_alltrue_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i16x8_alltrue(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_bitmask_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i16x8_bitmask(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_shl_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_shl(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_shli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i16x8_shli(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i16x8_shr_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_shr_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_shri_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i16x8_shri_s(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i16x8_shr_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_shr_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_shri_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i16x8_shri_u(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i16x8_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_add(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_add_sat_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_add_sat_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_add_sat_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_add_sat_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_sub(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_sub_sat_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_sub_sat_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_sub_sat_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_sub_sat_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_mul(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_min_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_min_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_min_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_min_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_max_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_max_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_max_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_max_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_extadd_pairwise_i8x16_s_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i16x8_extadd_pairwise_i8x16_s(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_extadd_pairwise_i8x16_u_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i16x8_extadd_pairwise_i8x16_u(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_extmul_low_i8x16_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_extmul_low_i8x16_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_extmul_low_i8x16_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_extmul_low_i8x16_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_extmul_high_i8x16_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_extmul_high_i8x16_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_extmul_high_i8x16_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_extmul_high_i8x16_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_q15mulr_sat_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_q15mulr_sat_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_relaxed_q15mulr_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_relaxed_q15mulr_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_dot_i8x16_i7x16_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_dot_i8x16_i7x16_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_neg(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_alltrue_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_alltrue(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_bitmask_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_bitmask(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_shl_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_shl(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_shli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i32x4_shli(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32x4_shr_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_shr_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_shri_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i32x4_shri_s(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32x4_shr_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_shr_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_shri_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i32x4_shri_u(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i32x4_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_add(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_sub(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_mul(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_min_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_min_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_min_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_min_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_max_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_max_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_max_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_max_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_dot_i16x8_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_dot_i16x8_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_extadd_pairwise_i16x8_s_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_extadd_pairwise_i16x8_s(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_extadd_pairwise_i16x8_u_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_extadd_pairwise_i16x8_u(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_extmul_low_i16x8_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_extmul_low_i16x8_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_extmul_low_i16x8_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_extmul_low_i16x8_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_extmul_high_i16x8_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_extmul_high_i16x8_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i32x4_extmul_high_i16x8_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i32x4_extmul_high_i16x8_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64x2_neg(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_alltrue_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64x2_alltrue(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_shl_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_shl(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_shli_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i64x2_shli(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64x2_shr_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_shr_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_shri_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i64x2_shri_s(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64x2_shr_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_shr_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_shri_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: i32) {
        (*p0).emit_i64x2_shri_u(rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    pub unsafe fn emit_i64x2_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_add(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_sub(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_mul(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_extmul_low_i32x4_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_extmul_low_i32x4_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_extmul_low_i32x4_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_extmul_low_i32x4_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_extmul_high_i32x4_s_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_extmul_high_i32x4_s(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_extmul_high_i32x4_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i64x2_extmul_high_i32x4_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i64x2_bitmask_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64x2_bitmask(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_sconvert_i32x4_low_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64x2_sconvert_i32x4_low(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_sconvert_i32x4_high_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64x2_sconvert_i32x4_high(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_uconvert_i32x4_low_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64x2_uconvert_i32x4_low(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_uconvert_i32x4_high_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64x2_uconvert_i32x4_high(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_abs_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f16x8_abs(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_neg_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f16x8_neg(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_sqrt_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f16x8_sqrt(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_ceil_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f16x8_ceil(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_floor_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f16x8_floor(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_trunc_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f16x8_trunc(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_nearest_int_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f16x8_nearest_int(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        (*p0).emit_f16x8_add(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        (*p0).emit_f16x8_sub(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        (*p0).emit_f16x8_mul(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_div_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        (*p0).emit_f16x8_div(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        (*p0).emit_f16x8_min(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        (*p0).emit_f16x8_max(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_pmin_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        (*p0).emit_f16x8_pmin(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f16x8_pmax_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) -> bool {
        (*p0).emit_f16x8_pmax(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f32x4_abs(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f32x4_neg(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_sqrt_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f32x4_sqrt(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_ceil_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f32x4_ceil(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_floor_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f32x4_floor(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_trunc_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f32x4_trunc(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_nearest_int_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f32x4_nearest_int(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_add(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_sub(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_mul(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_div_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_div(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_min(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_max(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_pmin_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_pmin(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_pmax_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_pmax(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_relaxed_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_relaxed_min(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f32x4_relaxed_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f32x4_relaxed_max(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f64x2_abs(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_neg_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f64x2_neg(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_sqrt_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f64x2_sqrt(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_ceil_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f64x2_ceil(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_floor_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f64x2_floor(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_trunc_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f64x2_trunc(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_nearest_int_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f64x2_nearest_int(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_add_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_add(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_sub_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_sub(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_mul_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_mul(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_div_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_div(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_min(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_max(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_pmin_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_pmin(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_pmax_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_pmax(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_relaxed_min_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_relaxed_min(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_relaxed_max_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_f64x2_relaxed_max(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_f64x2_convert_low_i32x4_s_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f64x2_convert_low_i32x4_s(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_convert_low_i32x4_u_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f64x2_convert_low_i32x4_u(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_trunc_sat_f64x2_s_zero_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_trunc_sat_f64x2_s_zero(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_trunc_sat_f64x2_u_zero_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_trunc_sat_f64x2_u_zero(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_demote_f64x2_zero_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f32x4_demote_f64x2_zero(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f64x2_promote_low_f32x4_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f64x2_promote_low_f32x4(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_sconvert_f32x4_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_sconvert_f32x4(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_uconvert_f32x4_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_uconvert_f32x4(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_sconvert_i32x4_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f32x4_sconvert_i32x4(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_uconvert_i32x4_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_f32x4_uconvert_i32x4(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_demote_f32x4_zero_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f16x8_demote_f32x4_zero(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_demote_f64x2_zero_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f16x8_demote_f64x2_zero(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f32x4_promote_low_f16x8_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f32x4_promote_low_f16x8(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_sconvert_f16x8_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_i16x8_sconvert_f16x8(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_uconvert_f16x8_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_i16x8_uconvert_f16x8(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_sconvert_i16x8_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f16x8_sconvert_i16x8(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_uconvert_i16x8_plain(p0: *mut Self, p1: u8, p2: u8) -> bool {
        (*p0).emit_f16x8_uconvert_i16x8(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i8x16_sconvert_i16x8_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_sconvert_i16x8(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_uconvert_i16x8_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_uconvert_i16x8(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_sconvert_i32x4_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_sconvert_i32x4(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_uconvert_i32x4_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_uconvert_i32x4(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_sconvert_i8x16_low_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i16x8_sconvert_i8x16_low(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_sconvert_i8x16_high_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i16x8_sconvert_i8x16_high(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_uconvert_i8x16_low_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i16x8_uconvert_i8x16_low(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_uconvert_i8x16_high_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i16x8_uconvert_i8x16_high(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_sconvert_i16x8_low_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_sconvert_i16x8_low(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_sconvert_i16x8_high_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_sconvert_i16x8_high(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_uconvert_i16x8_low_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_uconvert_i16x8_low(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_uconvert_i16x8_high_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_uconvert_i16x8_high(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_s128_and_not_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_s128_and_not(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_rounding_average_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i8x16_rounding_average_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i16x8_rounding_average_u_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8) {
        (*p0).emit_i16x8_rounding_average_u(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    pub unsafe fn emit_i8x16_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i8x16_abs(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i16x8_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i16x8_abs(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i32x4_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i32x4_abs(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64x2_abs_plain(p0: *mut Self, p1: u8, p2: u8) {
        (*p0).emit_i64x2_abs(rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_f16x8_qfma_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) -> bool {
        (*p0).emit_f16x8_qfma(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f16x8_qfms_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) -> bool {
        (*p0).emit_f16x8_qfms(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f32x4_qfma_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        (*p0).emit_f32x4_qfma(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f32x4_qfms_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        (*p0).emit_f32x4_qfms(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f64x2_qfma_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        (*p0).emit_f64x2_qfma(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f64x2_qfms_plain(p0: *mut Self, p1: u8, p2: u8, p3: u8, p4: u8) {
        (*p0).emit_f64x2_qfms(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    //
    // End of platform-specific part. //

    #[inline]
    pub unsafe fn num_locals(&self) -> u32 { self.num_locals }

    #[inline]
    pub unsafe fn get_total_frame_size(&self) -> i32 { self.max_used_spill_offset }

    #[inline]
    pub unsafe fn local_kind(&self, index: u32) -> ValueKind {
        rt::dcheck!(self.num_locals > index);
        let locals: Ptr<ValueKind> = if self.num_locals <= Self::INLINE_LOCAL_KINDS {
            self.local_kinds.p().cast()
        } else {
            *self.more_local_kinds()
        };
        *locals.offset(index as isize)
    }

    #[inline]
    pub unsafe fn set_local_kind(&self, index: u32, kind: ValueKind) {
        let locals: Ptr<ValueKind> = if self.num_locals <= Self::INLINE_LOCAL_KINDS {
            self.local_kinds.p().cast()
        } else {
            *self.more_local_kinds()
        };
        *locals.offset(index as isize).m() = kind;
    }

    #[inline]
    pub unsafe fn cache_state_mut(&self) -> Ptr<CacheState> { self.cache_state.p() }

    #[inline]
    pub unsafe fn cache_state(&self) -> Ptr<CacheState> { self.cache_state.p() }

    #[inline]
    pub unsafe fn did_bailout(&self) -> bool { !matches!(self.bailout_reason, LiftoffBailoutReason::NoReason) }

    #[inline]
    pub unsafe fn bailout_reason(&self) -> LiftoffBailoutReason { self.bailout_reason }

    #[inline]
    pub unsafe fn bailout_detail(&self) -> Ptr<i8> { self.bailout_detail }

    pub const INLINE_LOCAL_KINDS: u32 = 16;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffAssemblerVtable {
    pub destroy: unsafe fn(*mut LiftoffAssembler),
    pub delete: unsafe fn(*mut LiftoffAssembler),
    pub aborted_code_generation: unsafe fn(*mut LiftoffAssembler),
    pub patch_in_heap_number_request: unsafe fn(*mut LiftoffAssembler, usize, usize),
    pub load_from_constants_table: unsafe fn(*mut LiftoffAssembler, u8, i32),
    pub load_root_register_offset: unsafe fn(*mut LiftoffAssembler, u8, isize),
    pub load_root_relative: unsafe fn(*mut LiftoffAssembler, u8, i32),
    pub store_root_relative: unsafe fn(*mut LiftoffAssembler, i32, u8),
    pub load_root: unsafe fn(*mut LiftoffAssembler, u8, u16),
}

impl rt::Destroy for LiftoffAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiftoffAssembler) { LiftoffAssembler::destroy(&*this) }
}

pub static LIFTOFF_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<LiftoffAssemblerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LiftoffAssemblerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        aborted_code_generation: |p0| unsafe { Ptr::new(p0 as *mut AssemblerBase).aborted_code_generation() },
        patch_in_heap_number_request: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Assembler).patch_in_heap_number_request(p1, rt::same_bytes(p2))
        },
        load_from_constants_table: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MacroAssembler).load_from_constants_table(rt::same_bytes(p1), p2)
        },
        load_root_register_offset: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MacroAssembler).load_root_register_offset(rt::same_bytes(p1), p2)
        },
        load_root_relative: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MacroAssembler).load_root_relative(rt::same_bytes(p1), p2)
        },
        store_root_relative: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MacroAssembler).store_root_relative(p1, rt::same_bytes(p2))
        },
        load_root: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MacroAssembler).load_root(rt::same_bytes(p1), RootIndex::from_raw(p2))
        },
    },
},));

/// This is subtle. In situations where control flow in the compiled function
/// does not return, it is safe to modify a frozen cache state, so long as it
/// is restored to its previous state afterwards.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveAndUnfreezeCacheState {
    pub original: Ptr<CacheState>,
    pub saved_state: CacheState,
}

impl SaveAndUnfreezeCacheState {
    #[inline]
    pub unsafe fn construct(&self, original: Ptr<CacheState>, zone: Ptr<Zone>) {
        self.m().original = original;
        self.saved_state.construct(zone);
        self.saved_state.split(original);
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.original.steal(self.saved_state.p()); }
}

impl rt::Destroy for SaveAndUnfreezeCacheState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveAndUnfreezeCacheState) { SaveAndUnfreezeCacheState::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffStackSlots {
    pub slots: SmallVector<LiftoffStackSlotsSlot, 8>,
    pub asm: Ptr<LiftoffAssembler>,
}

impl LiftoffStackSlots {
    #[inline]
    pub unsafe fn destroy(&self) { self.slots.destroy(); }
}

/// A logical slot, which may occupy multiple stack slots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffStackSlotsSlot {
    pub src: LiftoffVarState,
    pub src_offset: u32,
    pub half: RegPairHalf,
    pub dst_slot: i32,
}

impl LiftoffStackSlotsSlot {
    #[inline]
    pub unsafe fn new(src: LiftoffVarState, src_offset: u32, half: RegPairHalf, dst_slot: i32) -> Self {
        Self { src, src_offset, half, dst_slot }
    }
}

impl LiftoffStackSlots {
    #[inline]
    pub unsafe fn construct(&self, wasm_asm: Ptr<LiftoffAssembler>) {
        self.slots.construct();
        self.m().asm = wasm_asm;
    }

    #[inline]
    pub unsafe fn add(&self, src: Ptr<LiftoffVarState>, mut src_offset: u32, mut half: RegPairHalf, mut dst_slot: i32) {
        rt::dcheck!(0 <= dst_slot);
        self.slots.emplace_back_u32(src, src_offset.p(), half.p(), dst_slot.p());
    }

    #[inline]
    pub unsafe fn sort_in_push_order(&self) {
        sort_with_comp_ptr_2(
            self.slots.begin_mut(),
            self.slots.end_mut(),
            |a: Ptr<LiftoffStackSlotsSlot>, b: Ptr<LiftoffStackSlotsSlot>| a.dst_slot > b.dst_slot,
        );
    }
}

impl rt::Destroy for LiftoffStackSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiftoffStackSlots) { LiftoffStackSlots::destroy(&*this) }
}

impl LiftoffAssembler {
    // Include the non-inl header before the rest of the headers.

    // Include platform specific implementation.

    #[inline(always)]
    pub unsafe fn next_spill_offset_with_top_spill_offset(kind: ValueKind, top_spill_offset: i32) -> i32 {
        let mut offset = top_spill_offset.wrapping_add(Self::slot_size_for_type(kind));
        if Self::needs_alignment(kind) {
            offset = round_up_value_i32(offset, Self::slot_size_for_type(kind) as isize);
        }
        offset
    }

    #[inline(always)]
    pub unsafe fn next_spill_offset(&self, kind: ValueKind) -> i32 {
        Self::next_spill_offset_with_top_spill_offset(kind, self.top_spill_offset())
    }

    #[inline]
    pub unsafe fn top_spill_offset(&self) -> i32 {
        if self.cache_state.stack_state.empty() {
            Self::static_stack_frame_size()
        } else {
            (*self.cache_state.stack_state.back()).offset()
        }
    }

    #[inline]
    pub unsafe fn push_register(&self, mut kind: ValueKind, mut reg: LiftoffRegister) {
        rt::dcheck!(reg_class_for(kind) == reg.reg_class());
        self.cache_state.inc_used(reg);
        self.cache_state.stack_state.emplace_back_ref::<LiftoffRegister>(
            kind.p(),
            reg.p(),
            Ptr::to(&mut self.next_spill_offset(kind)),
        );
    }

    /// Assumes that the exception is in {RETURN_REGISTER0}. This is where the
    /// exception is stored by the unwinder after a throwing call.
    #[inline]
    pub unsafe fn push_exception(&self) {
        let mut reg = LiftoffRegister::new(RETURN_REGISTER0);
        // This is used after a call, so {RETURN_REGISTER0} is not used yet.
        rt::dcheck!(self.cache_state.is_free(reg));
        self.cache_state.inc_used(reg);
        self.cache_state.stack_state.emplace_back_ref::<LiftoffRegister>(
            Ptr::to(&mut ValueKind::Ref),
            reg.p(),
            Ptr::to(&mut self.next_spill_offset(ValueKind::Ref)),
        );
    }

    #[inline]
    pub unsafe fn push_constant(&self, mut kind: ValueKind, mut i32_const: i32) {
        self.cache_state.stack_state.emplace_back_ref::<i32>(
            kind.p(),
            i32_const.p(),
            Ptr::to(&mut self.next_spill_offset(kind)),
        );
    }

    #[inline]
    pub unsafe fn push_stack(&self, mut kind: ValueKind) {
        self.cache_state.stack_state.emplace_back_i32(kind.p(), Ptr::to(&mut self.next_spill_offset(kind)));
    }

    /// Load a non-register cache slot to a given (fixed) register.
    #[inline]
    pub unsafe fn load_to_fixed_register(&self, slot: LiftoffVarState, reg: LiftoffRegister) {
        rt::dcheck!(slot.is_const() || slot.is_stack());
        if slot.is_const() {
            self.load_constant(reg, slot.constant());
        } else {
            self.fill(reg, slot.offset(), slot.kind());
        }
    }

    #[inline]
    pub unsafe fn pop_to_fixed_register(&self, reg: LiftoffRegister) {
        // DCHECK(!cache_state.stack_state.empty());
        let slot = *self.cache_state.stack_state.back_mut();
        self.cache_state.stack_state.pop_back(1);
        if slot.is_reg() {
            self.cache_state.dec_used(slot.reg());
            if slot.reg().eq(reg) {
                return;
            }
            if self.cache_state.is_used(reg) {
                self.spill_register(reg);
            }
            self.move_liftoff_register(reg, slot.reg(), slot.kind());
            return;
        }
        if self.cache_state.is_used(reg) {
            self.spill_register(reg);
        }
        self.load_to_fixed_register(slot, reg);
    }

    #[inline]
    pub unsafe fn load_smi_as_int32(&self, dst: LiftoffRegister, src_addr: Register, offset: i32) {
        rt::dcheck!(smi_values_are31_bits());
        self.load(
            dst,
            src_addr,
            NO_REG,
            offset as usize,
            LoadType::new(LoadTypeValue::I32Load),
            Ptr::null(),
            false,
            false,
            false,
        );
        self.emit_i32_sari(dst.gp(), dst.gp(), SMI_TAG_SIZE);
    }

    #[inline]
    pub unsafe fn load_code_pointer(&self, dst: Register, src_addr: Register, field_offset: i32) {
        self.load(
            LiftoffRegister::new(dst),
            src_addr,
            NO_REG,
            field_offset.wrapping_sub(HEAP_OBJECT_TAG) as usize,
            LoadType::new(LoadTypeValue::I32Load),
            Ptr::null(),
            false,
            false,
            false,
        );
    }

    #[inline]
    pub unsafe fn emit_ptrsize_add(&self, dst: Register, lhs: Register, rhs: Register) {
        self.emit_i64_add(LiftoffRegister::new(dst), LiftoffRegister::new(lhs), LiftoffRegister::new(rhs));
    }

    #[inline]
    pub unsafe fn emit_ptrsize_sub(&self, dst: Register, lhs: Register, rhs: Register) {
        self.emit_i64_sub(LiftoffRegister::new(dst), LiftoffRegister::new(lhs), LiftoffRegister::new(rhs));
    }

    #[inline]
    pub unsafe fn emit_ptrsize_shri(&self, dst: Register, src: Register, amount: i32) {
        self.emit_i64_shri(LiftoffRegister::new(dst), LiftoffRegister::new(src), amount);
    }

    #[inline]
    pub unsafe fn emit_ptrsize_addi(&self, dst: Register, lhs: Register, imm: isize) {
        self.emit_i64_addi(LiftoffRegister::new(dst), LiftoffRegister::new(lhs), imm);
    }

    #[inline]
    pub unsafe fn emit_ptrsize_muli(&self, dst: Register, lhs: Register, imm: i32) {
        self.emit_i64_muli(LiftoffRegister::new(dst), LiftoffRegister::new(lhs), imm);
    }

    #[inline]
    pub unsafe fn bailout(&self, reason: LiftoffBailoutReason, detail: Ptr<i8>) {
        rt::dcheck!(!matches!(reason, LiftoffBailoutReason::NoReason));
        if !matches!(self.bailout_reason, LiftoffBailoutReason::NoReason) {
            return;
        }
        self.m().bailout_reason = reason;
        self.m().bailout_detail = detail;
    }

    #[inline]
    pub unsafe fn load_memory_start(&self, dst: Register, instance_data: Register, mem_index: i32) {
        if mem_index == 0 {
            self.load_from_instance(
                dst,
                instance_data,
                WasmTrustedInstanceData::MEMORY0_START_OFFSET as i32,
                size_of::<usize>() as i32,
            );
        } else {
            self.load_protected_pointer(
                dst,
                instance_data,
                WasmTrustedInstanceData::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32,
            );
            let buffer_offset = TrustedByteArray::offset_of_data_start_trusted_fixed_address_array()
                .wrapping_sub(HEAP_OBJECT_TAG)
                .wrapping_add(SYSTEM_POINTER_SIZE.wrapping_mul(mem_index).wrapping_mul(2));
            self.load_full_pointer(dst, dst, buffer_offset);
        }
    }

    #[inline]
    pub unsafe fn restore_cached_registers(
        &self,
        mut instance_data: Register,
        mut reload_instance_data: bool,
        mem_start: Register,
        reload_mem_start: bool,
        mem_index: i32,
    ) {
        if reload_mem_start && instance_data.eq(NO_REG.base) {
            // If there is no instance data available, load it first into the mem_start
            // register.
            rt::dcheck!(!reload_instance_data);
            instance_data = mem_start;
            reload_instance_data = true;
        }
        if reload_instance_data {
            // DCHECK_NE(no_reg, instance_data);
            self.load_instance_data_from_frame(instance_data);
        }
        if reload_mem_start {
            // DCHECK_NE(no_reg, mem_start);
            self.load_memory_start(mem_start, instance_data, mem_index);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterReuseMap {
    /// {map} holds pairs of <src, dst>.
    pub map: SmallVector<LiftoffRegister, 8>,
}

impl RegisterReuseMap {
    #[inline]
    pub unsafe fn construct(&self) { self.map.construct(); }

    #[inline]
    pub unsafe fn destroy(&self) { self.map.destroy(); }

    #[inline]
    pub unsafe fn add(&self, mut src: LiftoffRegister, mut dst: LiftoffRegister) {
        let previous = self.lookup(src);
        if previous.to_bool() {
            // DCHECK_EQ(previous, dst);
            return;
        }
        self.map.emplace_back(src.p());
        self.map.emplace_back(dst.p());
    }

    #[inline]
    pub unsafe fn lookup(&self, src: LiftoffRegister) -> optional_3<LiftoffRegister> {
        let mut it = self.map.begin_mut();
        let end = self.map.end_mut();
        while it != end {
            if it.is_gp_pair() == src.is_gp_pair() && it.is_fp_pair() == src.is_fp_pair() && (*it).eq(src) {
                return optional_3::from_value_2(*it.add(1));
            }
            it = it.add(2);
        }
        optional_3::new()
    }
}

impl rt::Destroy for RegisterReuseMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegisterReuseMap) { RegisterReuseMap::destroy(&*this) }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MergeKeepStackSlots {
    KeepStackSlots = 1,
    TurnStackSlotsIntoRegisters = 0,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MergeAllowConstants {
    ConstantsAllowed = 1,
    ConstantsNotAllowed = 0,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MergeAllowRegisters {
    RegistersAllowed = 1,
    RegistersNotAllowed = 0,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReuseRegisters {
    ReuseRegisters = 1,
    NoReuseRegisters = 0,
}

/// {init_merge_region} is a helper used by {merge_into_new_state} to initialize
/// a part of the target stack ([target, target+count]) from [source,
/// source+count]. The parameters specify how to initialize the part. The goal is
/// to set up the region such that later merges (via {merge_stack_with} /
/// {merge_full_stack_with} can successfully transfer their values to this new
/// state.
pub unsafe fn init_merge_region(
    target_state: Ptr<CacheState>,
    mut source: Ptr<LiftoffVarState>,
    mut target: Ptr<LiftoffVarState>,
    count: u32,
    keep_stack_slots: MergeKeepStackSlots,
    allow_constants: MergeAllowConstants,
    allow_registers: MergeAllowRegisters,
    reuse_registers: ReuseRegisters,
    used_regs: LiftoffRegList,
    mut new_stack_offset: i32,
    parallel_move: Ptr<ParallelMove>,
) {
    rt::object!(register_reuse_map = RegisterReuseMap::construct());
    let source_end = source.offset(count as isize);
    while source < source_end {
        'next: {
            if source.is_stack() && !matches!(keep_stack_slots, MergeKeepStackSlots::TurnStackSlotsIntoRegisters) {
                *target.m() = *source;
                // If {new_stack_offset} is set, we want to recompute stack offsets for
                // the region we are initializing such that they are contiguous. If
                // {new_stack_offset} is zero (which is an illegal stack offset), we just
                // keep the source offsets.
                if new_stack_offset != 0 {
                    new_stack_offset =
                        LiftoffAssembler::next_spill_offset_with_top_spill_offset(source.kind(), new_stack_offset);
                    if new_stack_offset != (*source).offset() {
                        target.set_offset(new_stack_offset);
                        parallel_move.transfer_to_stack(new_stack_offset, source);
                    }
                }
                break 'next;
            }
            if source.is_const() && !matches!(allow_constants, MergeAllowConstants::ConstantsNotAllowed) {
                *target.m() = *source;
                rt::dcheck!(new_stack_offset == 0);
                break 'next;
            }
            let mut reg = optional_3::<LiftoffRegister>::new();
            let mut needs_reg_transfer = true;
            if !matches!(allow_registers, MergeAllowRegisters::RegistersNotAllowed) {
                // First try: Keep the same register, if it's free.
                if source.is_reg() && target_state.is_free(source.reg()) {
                    reg.assign_value(source.reg());
                    needs_reg_transfer = false;
                }
                // Second try: Use the same register we used before (if we reuse
                // registers).
                if !reg.to_bool() && !matches!(reuse_registers, ReuseRegisters::NoReuseRegisters) {
                    reg = register_reuse_map.lookup(source.reg());
                }
                // Third try: Use any free register.
                let rc = reg_class_for(source.kind());
                if !reg.to_bool() && target_state.has_unused_register_reg_class(rc, used_regs) {
                    reg.assign_value(target_state.unused_register(rc, used_regs));
                }
            }
            // See above: Recompute the stack offset if requested.
            let mut target_offset = (*source).offset();
            if new_stack_offset != 0 {
                new_stack_offset =
                    LiftoffAssembler::next_spill_offset_with_top_spill_offset(source.kind(), new_stack_offset);
                target_offset = new_stack_offset;
            }
            if reg.to_bool() {
                if needs_reg_transfer {
                    parallel_move.load_into_register(*reg.deref_mut_2(), *source);
                }
                if !matches!(reuse_registers, ReuseRegisters::NoReuseRegisters) {
                    (*register_reuse_map).add(source.reg(), *reg.deref_mut_2());
                }
                target_state.inc_used(*reg.deref_mut_2());
                *target.m() = LiftoffVarState::with_value(source.kind(), *reg.deref_mut_2(), target_offset);
            } else {
                // No free register; make this a stack slot.
                *target.m() = LiftoffVarState::new(source.kind(), target_offset);
                parallel_move.transfer_to_stack(target_offset, source);
            }
        }
        source = source.add(1);
        target = target.add(1);
    }
}

impl LiftoffAssembler {
    /// These methods handle control-flow merges. {merge_into_new_state} is used to
    /// generate a new {CacheState} for a merge point, and also emits code to
    /// transfer values from the current state to the new merge state.
    /// {merge_full_stack_with} and {merge_stack_with} then later generate the code for
    /// more merges into an existing state.
    pub unsafe fn merge_into_new_state(
        &self,
        ret: Ptr<CacheState>,
        num_locals: u32,
        arity: u32,
        stack_depth: u32,
        ignore_locals: IgnoreLocals,
    ) {
        ret.construct(self.zone());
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

        if self.cache_state.cached_instance_data.ne(NO_REG.base) {
            ret.set_instance_cache_register(self.cache_state.cached_instance_data);
        }
        // DCHECK_EQ(cache_state.cached_mem_start == no_reg, cache_state.cached_mem_index ==
        //     CacheState::NO_CACHED_MEM_INDEX);
        if self.cache_state.cached_mem_start.ne(NO_REG.base) {
            ret.set_mem_start_cache_register(self.cache_state.cached_mem_start, self.cache_state.cached_mem_index);
        }
        let effective_num_locals: u32 =
            if matches!(ignore_locals, IgnoreLocals::IgnoreLocals) { 0 } else { num_locals };
        let target_height = effective_num_locals.wrapping_add(stack_depth).wrapping_add(arity);
        // Can't copy more values than we have. If this fails, you may have passed
        // a {stack_depth} that includes locals.
        rt::dcheck!(target_height <= self.cache_state.stack_height());
        ret.stack_state.resize_no_init(target_height as usize);
        let source_begin = self.cache_state.stack_state.data();
        let target_begin = ret.stack_state.data();
        // Compute the starts of the different regions, for source and target (see
        // pictograms above).
        let locals_source = source_begin;
        let stack_prefix_source = source_begin.offset(num_locals as isize);
        let discarded_source = stack_prefix_source.offset(stack_depth as isize);
        let merge_source = self.cache_state.stack_state.end_mut().offset((arity as isize).wrapping_neg());
        let locals_target = target_begin;
        let stack_prefix_target = target_begin.offset(effective_num_locals as isize);
        let merge_target = target_begin.offset(effective_num_locals as isize).offset(stack_depth as isize);
        // Try to keep locals and the merge region in their registers. Registers used
        // multiple times need to be copied to another free register. Compute the list
        // of used registers.
        let used_regs = LiftoffRegList::new();
        let range = vector_of_with_size(locals_source, effective_num_locals as usize);
        for src in rt::each(range.begin(), range.end()) {
            if src.is_reg() {
                used_regs.set_liftoff_register(src.reg());
            }
        }
        // If there is more than one operand in the merge region, a stack-to-stack
        // move can interfere with a register reload, which would not be handled
        // correctly by the ParallelMove. To avoid this, spill all registers in
        // this region.
        let allow_registers: MergeAllowRegisters =
            if arity <= 1 { MergeAllowRegisters::RegistersAllowed } else { MergeAllowRegisters::RegistersNotAllowed };
        if !matches!(allow_registers, MergeAllowRegisters::RegistersNotAllowed) {
            let range_2 = vector_of_with_size(merge_source, arity as usize);
            for src in rt::each(range_2.begin(), range_2.end()) {
                if src.is_reg() {
                    used_regs.set_liftoff_register(src.reg());
                }
            }
        }
        rt::object!(parallel_move = ParallelMove::construct(self.p()));
        // The merge region is often empty, hence check for this before doing any
        // work (even though not needed for correctness).
        if arity != 0 {
            // Initialize the merge region. If this region moves, try to turn stack
            // slots into registers since we need to load the value anyways.
            let keep_merge_stack_slots: MergeKeepStackSlots = if target_height == self.cache_state.stack_height() {
                MergeKeepStackSlots::KeepStackSlots
            } else {
                MergeKeepStackSlots::TurnStackSlotsIntoRegisters
            };
            // Shift spill offsets down to keep slots contiguous. We place the merge
            // region right after the "stack prefix", if it exists.
            let merge_region_stack_offset: i32 = if discarded_source == source_begin {
                Self::static_stack_frame_size()
            } else {
                (*discarded_source.offset(-1)).offset()
            };
            init_merge_region(
                ret,
                merge_source,
                merge_target,
                arity,
                keep_merge_stack_slots,
                MergeAllowConstants::ConstantsNotAllowed,
                allow_registers,
                ReuseRegisters::NoReuseRegisters,
                used_regs,
                merge_region_stack_offset,
                parallel_move,
            );
        }
        // Initialize the locals region. Here, stack slots stay stack slots (because
        // they do not move). Try to keep register in registers, but avoid duplicates.
        if effective_num_locals != 0 {
            init_merge_region(
                ret,
                locals_source,
                locals_target,
                effective_num_locals,
                MergeKeepStackSlots::KeepStackSlots,
                MergeAllowConstants::ConstantsNotAllowed,
                MergeAllowRegisters::RegistersAllowed,
                ReuseRegisters::NoReuseRegisters,
                used_regs,
                0,
                parallel_move,
            );
        }
        // Consistency check: All the {used_regs} are really in use now.
        // DCHECK_EQ(used_regs, target.used_registers & used_regs);
        // Last, initialize the "stack prefix" region. Here, constants are allowed,
        // but registers which are already used for the merge region or locals must be
        // moved to other registers or spilled. If a register appears twice in the
        // source region, ensure to use the same register twice in the target region.
        if stack_depth != 0 {
            init_merge_region(
                ret,
                stack_prefix_source,
                stack_prefix_target,
                stack_depth,
                MergeKeepStackSlots::KeepStackSlots,
                MergeAllowConstants::ConstantsAllowed,
                MergeAllowRegisters::RegistersAllowed,
                ReuseRegisters::ReuseRegisters,
                used_regs,
                0,
                parallel_move,
            );
        }
    }
}

impl CacheState {
    pub unsafe fn steal(&self, source: Ptr<Self>) {
        // Just use the move assignment operator.
        self.assign_move(source);
    }

    pub unsafe fn split(&self, source: Ptr<Self>) {
        // Call the private copy assignment operator.
        self.assign(source);
    }
}

pub unsafe fn get_safepoint_index_for_stack_slot(slot: LiftoffVarState) -> i32 {
    // index = 0 is for the stack slot at 'fp + FIXED_FRAME_SIZE_ABOVE_FP -
    // SYSTEM_POINTER_SIZE', the location of the current stack slot is 'fp -
    // slot.offset()'. The index we need is therefore '(fp +
    // FIXED_FRAME_SIZE_ABOVE_FP - SYSTEM_POINTER_SIZE) - (fp - slot.offset())' =
    // 'slot.offset() + FIXED_FRAME_SIZE_ABOVE_FP - SYSTEM_POINTER_SIZE'.
    // Concretely, the index of the first stack slot is '4'.
    slot.offset().wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP).wrapping_sub(SYSTEM_POINTER_SIZE)
        / SYSTEM_POINTER_SIZE
}

impl CacheState {
    /// Generates two lists of locations that contain references. {slots}
    /// contains the indices of slots on the value stack that contain references.
    /// {spills} contains all registers that contain references. The
    /// {spill_location} defines where register values will be spilled for a
    /// function call within the out-of-line code. {StackSlots} means that the
    /// values in the registers will be written back to their stack slots.
    /// {TopOfStack} means that the registers will be spilled on the stack with
    /// a {push} instruction.
    pub unsafe fn get_tagged_slots_for_ool_code(
        &self,
        slots: Ptr<IntVector>,
        spills: Ptr<LiftoffRegList>,
        spill_location: SpillLocation,
    ) {
        for slot in rt::each(self.stack_state.begin_mut(), self.stack_state.end_mut()) {
            if !is_reference(slot.kind()) {
                continue;
            }
            if matches!(spill_location, SpillLocation::TopOfStack) && slot.is_reg() {
                // Registers get spilled just before the call to the runtime. In {spills}
                // we store which of the spilled registers contain references, so that we
                // can add the spill slots to the safepoint.
                spills.set_liftoff_register(slot.reg());
                continue;
            }
            rt::dcheck!(!slot.is_reg() || matches!(spill_location, SpillLocation::StackSlots));
            slots.push_back(Ptr::to(&mut get_safepoint_index_for_stack_slot(*slot)));
        }
        if matches!(spill_location, SpillLocation::TopOfStack) && self.cached_instance_data.ne(NO_REG.base) {
            spills.set_liftoff_register(LiftoffRegister::new(self.cached_instance_data));
        }
    }

    pub unsafe fn define_safepoint(&self, safepoint: Ptr<SafepointTableBuilderSafepoint>) {
        // Go in reversed order to set the higher bits first; this avoids cost for
        // growing the underlying bitvector.
        let range = reversed(self.stack_state.p());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            'next: {
                let slot = begin.deref();
                if is_reference(slot.kind()) {
                    // TODO(v8:14422): References that are not on the stack now will get lost
                    // at the moment. Once v8:14422 is resolved, this `continue` should be
                    // revisited and potentially updated to a DCHECK.
                    if !slot.is_stack() {
                        break 'next;
                    }
                    safepoint.define_tagged_stack_slot(get_safepoint_index_for_stack_slot(*slot));
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn define_safepoint_with_callee_saved_registers(&self, safepoint: Ptr<SafepointTableBuilderSafepoint>) {
        for slot in rt::each(self.stack_state.begin_mut(), self.stack_state.end_mut()) {
            if !is_reference(slot.kind()) {
                continue;
            }
            if slot.is_stack() {
                safepoint.define_tagged_stack_slot(get_safepoint_index_for_stack_slot(*slot));
            } else {
                rt::dcheck!(slot.is_reg());
                safepoint.define_tagged_register(slot.reg().gp().code() as i32);
            }
        }
        if self.cached_instance_data.ne(NO_REG.base) {
            safepoint.define_tagged_register(self.cached_instance_data.code() as i32);
        }
    }
}

impl LiftoffAssembler {
    pub unsafe fn get_total_frame_slot_count_for_gc(&self) -> i32 {
        // The GC does not care about the actual number of spill slots, just about
        // the number of references that could be there in the spilling area. Note
        // that the offset of the first spill slot is SYSTEM_POINTER_SIZE and not
        // '0'. Therefore we don't have to add '+1' here.
        self.max_used_spill_offset
            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP)
            .wrapping_add(self.ool_spill_space_size)
            / SYSTEM_POINTER_SIZE
    }

    pub unsafe fn ool_spill_count(&self) -> i32 { self.ool_spill_space_size / SYSTEM_POINTER_SIZE }
}

pub unsafe fn default_liftoff_options() -> AssemblerOptions {
    AssemblerOptions {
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
        is_wasm: true,
    }
}

impl LiftoffAssembler {
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(buffer.p());
        self.p().cast::<MacroAssembler>().construct_zone_zone(
            variant_3::from_0::<_, Ptr<Ptr<Zone>>>(zone),
            default_liftoff_options(),
            CodeObjectRequired::new(false),
            unique_ptr::new_move(buffer.p()),
        );
        self.m().vptr = Ptr::new(rt::table!(LIFTOFF_ASSEMBLER_VTABLE));
        self.m().num_locals = 0;
        self.cache_state.construct(zone);
        self.m().max_used_spill_offset = Self::static_stack_frame_size();
        self.m().ool_spill_space_size = 0;
        self.m().max_pushed_argument_slots = 0;
        self.m().bailout_reason = LiftoffBailoutReason::NoReason;
        self.m().bailout_detail = Ptr::null();
        self.p().cast::<MacroAssemblerBase>().set_abort_hard(true); // Avoid calls to Abort.
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LIFTOFF_ASSEMBLER_VTABLE));
        if self.num_locals > Self::INLINE_LOCAL_KINDS {
            free((*self.more_local_kinds()).cast());
        }
        self.p().cast::<MacroAssembler>().destroy();
    }

    /// Slow path called for the method above.
    #[inline(never)]
    pub unsafe fn load_to_register_slow(&self, slot: LiftoffVarState, pinned: LiftoffRegList) -> LiftoffRegister {
        rt::dcheck!(!slot.is_reg());
        let reg = self.get_unused_register_reg_class(reg_class_for(slot.kind()), pinned);
        self.load_to_fixed_register(slot, reg);
        reg
    }

    pub unsafe fn load_i64_half_into_register(
        &self,
        slot: LiftoffVarState,
        half: RegPairHalf,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        if slot.is_reg() {
            return if matches!(half, RegPairHalf::LowWord) { slot.reg().low() } else { slot.reg().high() };
        }
        let dst = self.get_unused_register_reg_class(RegClass::GpReg, pinned);
        if slot.is_stack() {
            self.fill_i64_half(dst.gp(), slot.offset(), half);
            return dst;
        }
        rt::dcheck!(slot.is_const());
        let half_word = if matches!(half, RegPairHalf::LowWord) {
            slot.constant().to_i64()
        } else {
            slot.constant().to_i64() >> 32
        } as i32;
        self.load_constant(dst, {
            rt::local!(v = WasmValue::construct_from_i32(half_word));
            *v
        });
        dst
    }

    /// Drop a specific value from the stack; this is an expensive operation which
    /// is currently only used for exceptions.
    /// Careful: this indexes "from the other end", i.e. offset=0 is the value at
    /// the bottom of the stack.
    pub unsafe fn drop_exception_value_at_offset(&self, offset: i32) {
        let dropped = self.cache_state.stack_state.begin_mut().offset(offset as isize);
        if dropped.is_reg() {
            self.cache_state.dec_used(dropped.reg());
        }
        // Compute the stack offset that the remaining slots are based on.
        let mut stack_offset: i32 =
            if offset == 0 { Self::static_stack_frame_size() } else { (*dropped.offset(-1)).offset() };
        // Move remaining slots down.
        let mut slot = dropped;
        let end = self.cache_state.stack_state.end_mut().sub(1);
        while slot != end {
            *slot.m() = *slot.add(1);
            stack_offset = Self::next_spill_offset_with_top_spill_offset(slot.kind(), stack_offset);
            // Padding could cause some spill offsets to remain the same.
            if (*slot).offset() != stack_offset {
                if slot.is_stack() {
                    self.move_stack_value(stack_offset as u32, (*slot).offset() as u32, slot.kind());
                }
                slot.set_offset(stack_offset);
            }
            slot = slot.add(1);
        }
        self.cache_state.stack_state.pop_back(1);
    }

    /// Spill all loop inputs to the stack to free registers and to ensure that we
    /// can merge different values on the back-edge.
    pub unsafe fn spill_loop_args(&self, num: i32) {
        let range = vector_of_with_size(
            self.cache_state.stack_state.end_mut().offset((num as isize).wrapping_neg()),
            num as usize,
        );
        for slot in rt::each(range.begin(), range.end()) {
            self.spill(slot);
        }
    }

    pub unsafe fn prepare_for_branch(&self, arity: u32, pinned: LiftoffRegList, ignore_locals: IgnoreLocals) {
        let stack_base = self.cache_state.stack_state.data();
        let seen_regs = LiftoffRegList::new();
        let mut vectors: [Vector<LiftoffVarState>; 2] = [
            vector_of_with_size(
                stack_base.add(self.cache_state.stack_state.size()).offset((arity as isize).wrapping_neg()),
                arity as usize,
            ),
            vector_of_with_size(stack_base, self.num_locals() as usize),
        ];
        let num_vectors = if !matches!(ignore_locals, IgnoreLocals::IncludeLocals) { 1i32 } else { 2i32 } as usize;
        for i in 0..num_vectors {
            let range = vectors.p().cast::<Vector<LiftoffVarState>>().add(i);
            for slot in rt::each(range.begin(), range.end()) {
                if slot.is_reg() {
                    // Registers used more than once can't be used for merges.
                    if !seen_regs.has(slot.reg()) {
                        seen_regs.set_liftoff_register(slot.reg());
                        continue;
                    }
                    let rc = reg_class_for(slot.kind());
                    if self.cache_state.has_unused_register_reg_class(rc, pinned) {
                        let dst_reg = self.cache_state.unused_register(rc, pinned);
                        self.move_liftoff_register(dst_reg, slot.reg(), slot.kind());
                        self.cache_state.inc_used(dst_reg);
                        self.cache_state.dec_used(slot.reg());
                        slot.make_register(dst_reg);
                    } else {
                        self.spill_i32_liftoff_register((*slot).offset(), slot.reg(), slot.kind());
                        self.cache_state.dec_used(slot.reg());
                        slot.make_stack();
                    }
                } else if slot.is_const() {
                    // Materialize constants.
                    let rc = reg_class_for(slot.kind());
                    if self.cache_state.has_unused_register_reg_class(rc, pinned) {
                        let reg = self.cache_state.unused_register(rc, pinned);
                        self.load_constant(reg, slot.constant());
                        self.cache_state.inc_used(reg);
                        slot.make_register(reg);
                    } else {
                        self.spill_i32((*slot).offset(), slot.constant());
                        slot.make_stack();
                    }
                }
            }
        }
    }

    pub unsafe fn merge_full_stack_with(&self, target: Ptr<CacheState>) {
        rt::dcheck!(self.cache_state.stack_height() == target.stack_height());
        // TODO(clemensb): Reuse the same ParallelMove object to save some
        // allocations.
        rt::object!(parallel_move = ParallelMove::construct(self.p()));
        let mut i: u32 = 0;
        let e = self.cache_state.stack_height();
        while i < e {
            parallel_move.transfer(
                *target.stack_state.index_mut(i as usize),
                self.cache_state.stack_state.index_mut(i as usize),
            );
            // DCHECK(!SlotInterference(target.stack_state[i], base::vector_of(cache_state.stack_state) + i + 1));
            i += 1;
        }
        // Full stack merging is only done for forward jumps, so we can just clear the
        // cache registers at the target in case of mismatch.
        if self.cache_state.cached_instance_data.ne(target.cached_instance_data.base) {
            target.clear_cached_instance_register();
        }
        if self.cache_state.cached_mem_index != target.cached_mem_index
            || self.cache_state.cached_mem_start.ne(target.cached_mem_start.base)
        {
            target.clear_cached_mem_start_register();
        }
    }

    pub unsafe fn merge_stack_with(&self, target: Ptr<CacheState>, arity: u32, jump_direction: JumpDirection) {
        // Before: ----------------|----- (discarded) ----|--- arity ---|
        //                         ^target_stack_height   ^stack_base   ^stack_height
        // After:  ----|-- arity --|
        //             ^           ^target_stack_height
        //             ^target_stack_base
        let stack_height = self.cache_state.stack_height();
        let target_stack_height = target.stack_height();
        rt::dcheck!(target_stack_height <= stack_height);
        rt::dcheck!(arity <= target_stack_height);
        let stack_base = stack_height.wrapping_sub(arity);
        let target_stack_base = target_stack_height.wrapping_sub(arity);
        rt::object!(parallel_move = ParallelMove::construct(self.p()));
        for i in 0..target_stack_base {
            parallel_move.transfer(
                *target.stack_state.index_mut(i as usize),
                self.cache_state.stack_state.index_mut(i as usize),
            );
            // DCHECK(!SlotInterference(target.stack_state[i], base::vector_of(cache_state.stack_state.data() + i + 1,
            //     target_stack_base - i - 1)));
            // DCHECK(!SlotInterference(target.stack_state[i], base::vector_of(cache_state.stack_state.data() + stack_base,
            //     arity)));
        }
        for i in 0..arity {
            parallel_move.transfer(
                *target.stack_state.index_mut(target_stack_base.wrapping_add(i) as usize),
                self.cache_state.stack_state.index_mut(stack_base.wrapping_add(i) as usize),
            );
            // DCHECK(!SlotInterference(target.stack_state[target_stack_base + i],
            //     base::vector_of(cache_state.stack_state.data() + stack_base + i + 1, arity - i - 1)));
        }
        // Check whether the cached instance and/or memory start need to be moved to
        // another register. Register moves are executed as part of the
        // {ParallelMove}. Remember whether the register content has to be
        // reloaded after executing the stack parallel_move.
        let mut reload_instance_data = false;
        // If the instance cache registers match, or the destination has no instance
        // cache register, nothing needs to be done.
        if self.cache_state.cached_instance_data.ne(target.cached_instance_data.base)
            && target.cached_instance_data.ne(NO_REG.base)
        {
            // On forward jumps, just reset the cached register in the target state.
            if matches!(jump_direction, JumpDirection::ForwardJump) {
                target.clear_cached_instance_register();
            } else if self.cache_state.cached_instance_data.ne(NO_REG.base) {
                // If the source has the instance cached but in the wrong register,
                // execute a register move as part of the stack transfer.
                parallel_move.move_register(
                    LiftoffRegister::new(target.cached_instance_data),
                    LiftoffRegister::new(self.cache_state.cached_instance_data),
                    Self::INT_PTR_KIND,
                );
            } else {
                // Otherwise (the source state has no cached instance), we reload later.
                reload_instance_data = true;
            }
        }
        let mut reload_mem_start = false;
        // If the cached memory start registers match, or the destination has no cache
        // register, nothing needs to be done.
        // DCHECK_EQ(target.cached_mem_start == no_reg, target.cached_mem_index == CacheState::NO_CACHED_MEM_INDEX);
        if (self.cache_state.cached_mem_start.ne(target.cached_mem_start.base)
            || self.cache_state.cached_mem_index != target.cached_mem_index)
            && target.cached_mem_start.ne(NO_REG.base)
        {
            // On forward jumps, just reset the cached register in the target state.
            if matches!(jump_direction, JumpDirection::ForwardJump) {
                target.clear_cached_mem_start_register();
            } else if self.cache_state.cached_mem_index == target.cached_mem_index {
                // DCHECK_NE(no_reg, cache_state.cached_mem_start);
                // If the source has the content but in the wrong register, execute a
                // register move as part of the stack transfer.
                parallel_move.move_register(
                    LiftoffRegister::new(target.cached_mem_start),
                    LiftoffRegister::new(self.cache_state.cached_mem_start),
                    Self::INT_PTR_KIND,
                );
            } else {
                // Otherwise (the source state has no cached content), we reload later.
                reload_mem_start = true;
            }
        }
        // Now execute stack transfers and register moves/loads.
        parallel_move.execute();
        self.restore_cached_registers(
            target.cached_instance_data,
            reload_instance_data,
            target.cached_mem_start,
            reload_mem_start,
            target.cached_mem_index,
        );
    }

    pub unsafe fn spill(&self, slot: Ptr<LiftoffVarState>) {
        match slot.loc() {
            LiftoffVarStateLocation::Stack => return,
            LiftoffVarStateLocation::Register => {
                self.spill_i32_liftoff_register((*slot).offset(), slot.reg(), slot.kind());
                self.cache_state.dec_used(slot.reg());
            }
            LiftoffVarStateLocation::IntConst => {
                self.spill_i32((*slot).offset(), slot.constant());
            }
        }
        slot.make_stack();
    }

    pub unsafe fn spill_locals(&self) {
        let range = vector_of_with_size(self.cache_state.stack_state.data(), self.num_locals as usize);
        for local_slot in rt::each(range.begin(), range.end()) {
            self.spill(local_slot);
        }
    }

    pub unsafe fn spill_all_registers(&self) {
        for slot in rt::each(self.cache_state.stack_state.begin_mut(), self.cache_state.stack_state.end_mut()) {
            if !slot.is_reg() {
                continue;
            }
            self.spill_i32_liftoff_register((*slot).offset(), slot.reg(), slot.kind());
            slot.make_stack();
        }
        self.cache_state.clear_all_cache_registers();
        self.cache_state.reset_used_registers();
    }

    /// Clear any uses of {reg} in both the cache and in {possible_uses}.
    /// Any use in the stack is spilled. If any register in {possible_uses} matches
    /// {reg}, then the content of {reg} is moved to a new temporary register, and
    /// all matches in {possible_uses} are rewritten to that temporary register.
    pub unsafe fn clear_register(
        &self,
        reg: Register,
        possible_uses: initializer_list<Ptr<Register>>,
        pinned: Ptr<LiftoffRegList>,
    ) {
        if reg.eq(self.cache_state_mut().cached_instance_data.base) {
            self.cache_state_mut().clear_cached_instance_register();
            return;
        } else if reg.eq(self.cache_state_mut().cached_mem_start.base) {
            self.cache_state_mut().clear_cached_mem_start_register();
            // The memory start may be among the {possible_uses}, e.g. for an atomic
            // compare exchange. Therefore it is necessary to iterate over the
            // {possible_uses} below, and we cannot return early.
        } else if self.cache_state_mut().is_used(LiftoffRegister::new(reg)) {
            self.spill_register(LiftoffRegister::new(reg));
        }
        let mut replacement = NO_REG;
        for use_ in rt::values(possible_uses.begin(), possible_uses.end()) {
            if reg.ne(use_.base) {
                continue;
            }
            if replacement.eq(NO_REG.base) {
                replacement = pinned.set(self.get_unused_register_reg_class(RegClass::GpReg, *pinned).gp());
                self.move_(replacement, reg, Self::INT_PTR_KIND);
            }
            // We cannot leave this loop early. There may be multiple uses of {reg}.
            *use_.m() = replacement;
        }
    }
}

pub unsafe fn prepare_stack_transfers(
    sig: Ptr<Signature<ValueKind>>,
    call_descriptor: Ptr<CallDescriptor>,
    slots: Ptr<LiftoffVarState>,
    stack_slots: Ptr<LiftoffStackSlots>,
    parallel_move: Ptr<ParallelMove>,
    param_regs: Ptr<LiftoffRegList>,
) {
    // Process parameters backwards, to reduce the amount of Slot sorting for
    // the most common case - a normal Wasm Call. Slots will be mostly unsorted
    // in the Builtin call case.
    let mut call_desc_input_idx = call_descriptor.input_count() as u32;
    let num_params = sig.parameter_count() as u32;
    let mut i = num_params;
    while i > 0 {
        let param = i - 1;
        let kind = sig.get_param(param as usize);
        let is_gp_pair = NEED_I64_REG_PAIR && matches!(kind, ValueKind::I64);
        let num_lowered_params: i32 = if is_gp_pair { 2 } else { 1 };
        let slot = slots.offset(param as isize);
        // DCHECK(CompatibleStackSlotTypes(slot.kind(), kind));
        // Process both halfs of a register pair separately, because they are passed
        // as separate parameters. One or both of them could end up on the stack.
        for lowered_idx in 0..num_lowered_params {
            let half: RegPairHalf =
                if is_gp_pair && lowered_idx == 0 { RegPairHalf::HighWord } else { RegPairHalf::LowWord };
            call_desc_input_idx = call_desc_input_idx.wrapping_sub(1);
            let loc = call_descriptor.get_input_location(call_desc_input_idx as usize);
            if loc.is_register() {
                rt::dcheck!(!loc.is_any_register());
                let rc: RegClass = if is_gp_pair { RegClass::GpReg } else { reg_class_for(kind) };
                let reg_code = loc.as_register();
                let reg = LiftoffRegister::from_external_code(rc, kind, reg_code);
                param_regs.set_liftoff_register(reg);
                if is_gp_pair {
                    parallel_move.load_i64_half_into_register(reg, slot, half);
                } else {
                    parallel_move.load_into_register(reg, *slot);
                }
            } else {
                rt::dcheck!(loc.is_caller_frame_slot());
                let param_offset = loc.get_location().wrapping_neg().wrapping_sub(1);
                (*stack_slots).add(slot, (*slot).offset() as u32, half, param_offset);
            }
        }
        i -= 1;
    }
}

impl LiftoffAssembler {
    /// Load parameters into the right registers / stack slots for the call.
    pub unsafe fn prepare_builtin_call(
        &self,
        sig: Ptr<Signature<ValueKind>>,
        call_descriptor: Ptr<CallDescriptor>,
        params: initializer_list<LiftoffVarState>,
    ) {
        rt::object!(stack_slots = LiftoffStackSlots::construct(self.p()));
        rt::object!(parallel_move = ParallelMove::construct(self.p()));
        let mut param_regs = LiftoffRegList::new();
        prepare_stack_transfers(sig, call_descriptor, params.begin(), stack_slots, parallel_move, param_regs.p());
        self.spill_all_registers();
        let param_slots = call_descriptor.parameter_slot_count() as i32;
        if param_slots > 0 {
            self.record_pushed_call_args(add_argument_padding_slots(param_slots));
            stack_slots.construct_i32(param_slots);
        }
        // Execute the stack transfers before filling the instance register.
        parallel_move.execute();
        // Reset register use counters.
        self.cache_state.reset_used_registers();
    }

    /// Load parameters into the right registers / stack slots for the call.
    /// Move {*target} into another register if needed and update {*target} to that
    /// register, or {no_reg} if target was spilled to the stack.
    pub unsafe fn prepare_call(
        &self,
        sig: Ptr<Signature<ValueKind>>,
        call_descriptor: Ptr<CallDescriptor>,
        target: Ptr<Register>,
        mut target_instance_data: Register,
    ) {
        let num_params = sig.parameter_count() as u32;
        rt::object!(stack_slots = LiftoffStackSlots::construct(self.p()));
        rt::object!(parallel_move = ParallelMove::construct(self.p()));
        let mut param_regs = LiftoffRegList::new();
        // Move the target instance (if supplied) into the correct instance register.
        let instance_reg = GP_PARAM_REGISTERS.p()[0];
        // Check that the call descriptor agrees. Input 0 is the call target, 1 is the
        // instance.
        // DCHECK_EQ(instance_reg, Register::from_code(call_descriptor->get_input_location(1).as_register()));
        param_regs.set(instance_reg);
        if target_instance_data.eq(NO_REG.base) {
            target_instance_data = self.cache_state.cached_instance_data;
        }
        if target_instance_data.ne(NO_REG.base) && target_instance_data.ne(instance_reg.base) {
            parallel_move.move_register(
                LiftoffRegister::new(instance_reg),
                LiftoffRegister::new(target_instance_data),
                Self::INT_PTR_KIND,
            );
        }
        let param_slots = call_descriptor.parameter_slot_count() as i32;
        if num_params != 0 {
            let param_base = self.cache_state.stack_height().wrapping_sub(num_params);
            prepare_stack_transfers(
                sig,
                call_descriptor,
                self.cache_state.stack_state.index_mut(param_base as usize),
                stack_slots,
                parallel_move,
                param_regs.p(),
            );
        }
        // If the target register overlaps with a parameter register, then move the
        // target to another free register.
        if !target.is_null() && param_regs.has(LiftoffRegister::new(*target)) {
            // Find another free register. Since all platforms have more cache regs
            // than param regs, this will always succeed.
            let free_regs = GP_CACHE_REG_LIST.mask_out(param_regs);
            rt::dcheck!(!free_regs.is_empty());
            let new_target = free_regs.get_first_reg_set();
            const { assert!(size_of::<WasmCodePointer>() == UINT32_SIZE as usize) };
            parallel_move.move_register(new_target, LiftoffRegister::new(*target), ValueKind::I32);
            *target.m() = new_target.gp();
        }
        // After figuring out all register and stack moves, drop the parameter slots
        // from the stack.
        self.drop_values(num_params as i32);
        // Spill all remaining cache slots.
        self.cache_state.clear_all_cache_registers();
        // Iterate backwards, spilling register slots until all registers are free.
        if !self.cache_state.used_registers.is_empty() {
            let mut slot = self.cache_state.stack_state.end_mut().sub(1);
            'outer: loop {
                'next: {
                    // DCHECK_LE(cache_state.stack_state.begin(), slot);
                    if !slot.is_reg() {
                        break 'next;
                    }
                    self.spill_i32_liftoff_register((*slot).offset(), slot.reg(), slot.kind());
                    self.cache_state.dec_used(slot.reg());
                    slot.make_stack();
                    if self.cache_state.used_registers.is_empty() {
                        break 'outer;
                    }
                }
                slot = slot.sub(1);
            }
        }
        // All slots are either spilled on the stack, or hold constants now.
        // DCHECK(std::all_of(cache_state.stack_state.begin(), cache_state.stack_state.end(), [](const VarState&
        //     slot) { return slot.is_stack() || slot.is_const(); }));
        if param_slots > 0 {
            self.record_pushed_call_args(param_slots);
            stack_slots.construct_i32(param_slots);
        }
        // Execute the stack transfers before filling the instance register.
        parallel_move.execute();
        // Reload the instance from the stack if we do not have it in a register.
        if target_instance_data.eq(NO_REG.base) {
            self.load_instance_data_from_frame(instance_reg);
        }
    }
}

#[inline]
pub unsafe fn all_return_regs() -> LiftoffRegList {
    let result = LiftoffRegList::new();
    for r in rt::values_in(GP_RETURN_REGISTERS.p()) {
        result.set(r);
    }
    for r in rt::values_in(FP_RETURN_REGISTERS.p()) {
        result.set_xmm_register(r);
    }
    for r in rt::values(SIMD128_RETURN_REGISTERS.p().begin().__i, SIMD128_RETURN_REGISTERS.p().end().__i) {
        result.set_xmm_register(r);
    }
    result
}

impl LiftoffAssembler {
    /// Process return values of the call.
    pub unsafe fn finish_call(&self, sig: Ptr<Signature<ValueKind>>, call_descriptor: Ptr<CallDescriptor>) {
        let mut call_desc_return_idx: i32 = 0;
        let range = sig.returns();
        for return_kind in rt::values(range.begin(), range.end()) {
            rt::dcheck!((call_desc_return_idx as i128) < call_descriptor.return_count() as i128);
            let needs_gp_pair = needs_gp_reg_pair(return_kind);
            let num_lowered_params: i32 = 1 + needs_gp_pair as i32;
            let lowered_kind: ValueKind = if needs_gp_pair { ValueKind::I32 } else { return_kind };
            let rc = reg_class_for(lowered_kind);
            // Initialize to anything, will be set in the loop and used afterwards.
            let mut reg_pair: [LiftoffRegister; 2] =
                [GP_CACHE_REG_LIST.get_first_reg_set(), GP_CACHE_REG_LIST.get_first_reg_set()];
            // Make sure not to clobber results in registers (which might not be the
            // first values to be processed) prematurely.
            let pinned = all_return_regs();
            for pair_idx in 0..num_lowered_params {
                let loc = call_descriptor.get_return_location(call_desc_return_idx as usize);
                call_desc_return_idx = call_desc_return_idx.wrapping_add(1);
                if loc.is_register() {
                    rt::dcheck!(!loc.is_any_register());
                    *reg_pair.p().cast::<LiftoffRegister>().offset(pair_idx as isize).m() =
                        LiftoffRegister::from_external_code(rc, lowered_kind, loc.as_register());
                    // See explanation in `LiftoffCompiler::ParameterProcessor`.
                    if matches!(return_kind, ValueKind::I32) {
                        rt::dcheck!(!needs_gp_pair);
                        self.clear_i32_upper_half(reg_pair[0].gp());
                    }
                } else {
                    rt::dcheck!(loc.is_caller_frame_slot());
                    *reg_pair.p().cast::<LiftoffRegister>().offset(pair_idx as isize).m() =
                        self.get_unused_register_reg_class(rc, pinned);
                    // Get slot offset relative to the stack pointer.
                    let offset = call_descriptor.get_offset_to_returns();
                    let return_slot = loc.get_location().wrapping_neg().wrapping_sub(offset).wrapping_sub(1);
                    self.load_return_stack_slot(
                        *reg_pair.p().cast::<LiftoffRegister>().offset(pair_idx as isize),
                        return_slot.wrapping_mul(SYSTEM_POINTER_SIZE),
                        lowered_kind,
                    );
                }
                if pair_idx == 0 {
                    pinned.set_liftoff_register(reg_pair[0]);
                }
            }
            if num_lowered_params == 1 {
                // For sandbox hardening, treat tagged return values from Wasm calls as
                // compressed values and re-apply the pointer compression cage base.
                if is_reference(return_kind) && call_descriptor.is_any_wasm_function_call() {
                    self.p().cast::<MacroAssembler>().decompress_tagged_register(reg_pair[0].gp(), reg_pair[0].gp());
                }
                self.push_register(return_kind, reg_pair[0]);
            } else {
                self.push_register(return_kind, LiftoffRegister::for_pair(reg_pair[0].gp(), reg_pair[1].gp()));
            }
        }
        let return_slots = call_descriptor.return_slot_count() as i32;
        self.record_used_spill_offset(
            self.top_spill_offset().wrapping_add(return_slots.wrapping_mul(SYSTEM_POINTER_SIZE)),
        );
    }

    /// Move {src} into {dst}. {src} and {dst} must be different.
    pub unsafe fn move_liftoff_register(&self, dst: LiftoffRegister, src: LiftoffRegister, kind: ValueKind) {
        rt::dcheck!(dst.reg_class() == src.reg_class());
        rt::dcheck!(!dst.eq(src));
        if NEED_I64_REG_PAIR && dst.is_gp_pair() {
            // Use the {ParallelMove} to move pairs, as the registers in the
            // pairs might overlap.
            rt::object!(t = ParallelMove::construct(self.p()));
            t.move_register(dst, src, kind);
        } else if NEED_S128_REG_PAIR && dst.is_fp_pair() {
            // Calling low_fp is fine, Move will automatically check the kind and
            // convert this FP to its SIMD register, and use a SIMD move.
            self.move_xmm_register(dst.low_fp(), src.low_fp(), kind);
        } else if dst.is_gp() {
            self.move_(dst.gp(), src.gp(), kind);
        } else if HAS_INDEPENDENT_SIMD128_REGS && dst.is_simd128() {
            self.move_xmm_register(dst.simd128(), src.simd128(), kind);
        } else {
            rt::dcheck!(dst.is_fp());
            self.move_xmm_register(dst.fp(), src.fp(), kind);
        }
    }

    pub unsafe fn parallel_register_move(&self, tuples: Vector<ParallelRegisterMoveTuple>) {
        rt::object!(parallel_move = ParallelMove::construct(self.p()));
        for tuple in rt::values(tuples.begin(), tuples.end()) {
            if tuple.dst.eq(tuple.src) {
                continue;
            }
            parallel_move.move_register(tuple.dst, tuple.src, tuple.kind);
        }
    }

    /// Move the top stack values into the expected return locations specified by
    /// the given call descriptor.
    pub unsafe fn move_to_return_locations(&self, sig: Ptr<FunctionSig>, descriptor: Ptr<CallDescriptor>) {
        // DCHECK_LT(0, sig->return_count());
        if sig.return_count() > 1 {
            self.move_to_return_locations_multi_return(sig, descriptor);
            return;
        }
        let return_kind = sig.get_return(0).kind();
        // Defaults to a gp reg, will be set below if return kind is not gp.
        let mut return_reg = LiftoffRegister::new(GP_RETURN_REGISTERS.p()[0]);
        if needs_gp_reg_pair(return_kind) {
            return_reg = LiftoffRegister::for_pair(GP_RETURN_REGISTERS.p()[0], GP_RETURN_REGISTERS.p()[1]);
        } else if needs_fp_reg_pair(return_kind) {
            return_reg = LiftoffRegister::for_fp_pair(FP_RETURN_REGISTERS.p()[0]);
        } else if matches!(reg_class_for(return_kind), RegClass::FpReg) {
            return_reg = LiftoffRegister::from_xmm_register(FP_RETURN_REGISTERS.p()[0]);
        } else if matches!(reg_class_for(return_kind), RegClass::SIMD128_REG) {
            return_reg = LiftoffRegister::from_xmm_register(*SIMD128_RETURN_REGISTERS.p().index(0));
            // DCHECK_EQ(GpReg, reg_class_for(return_kind));
        }
        let slot = self.cache_state.stack_state.back_mut();
        if slot.is_reg() {
            if !slot.reg().eq(return_reg) {
                self.move_liftoff_register(return_reg, slot.reg(), slot.kind());
            }
        } else {
            self.load_to_fixed_register(*self.cache_state.stack_state.back_mut(), return_reg);
        }
    }

    /// Slow path for multi-return, called from {move_to_return_locations}.
    #[inline(never)]
    pub unsafe fn move_to_return_locations_multi_return(&self, sig: Ptr<FunctionSig>, descriptor: Ptr<CallDescriptor>) {
        // DCHECK_LT(1, sig->return_count());
        rt::object!(parallel_move = ParallelMove::construct(self.p()));
        // We sometimes allocate a register to perform stack-to-stack moves, which can
        // cause a spill in the cache state. Conservatively save and restore the
        // original state in case it is needed after the current instruction
        // (conditional branch).
        rt::object!(saved_state = SaveAndUnfreezeCacheState::construct(self.cache_state.p(), self.zone()));
        let mut call_desc_return_idx: i32 = 0;
        // DCHECK_LE(sig->return_count(), cache_state.stack_height());
        let slots = self.cache_state.stack_state.end_mut().offset((sig.return_count() as isize).wrapping_neg());
        let pinned = LiftoffRegList::new();
        // Fill return frame slots first to ensure that all potential spills happen
        // before we prepare the stack transfers.
        let mut i: usize = 0;
        while i < sig.return_count() {
            let return_kind = sig.get_return(i).kind();
            let needs_gp_pair = needs_gp_reg_pair(return_kind);
            let num_lowered_params: i32 = 1 + needs_gp_pair as i32;
            for pair_idx in 0..num_lowered_params {
                let loc = descriptor.get_return_location(call_desc_return_idx as usize);
                call_desc_return_idx = call_desc_return_idx.wrapping_add(1);
                if loc.is_caller_frame_slot() {
                    let half: RegPairHalf = if pair_idx == 0 { RegPairHalf::LowWord } else { RegPairHalf::HighWord };
                    let slot = slots.add(i);
                    let reg: LiftoffRegister = if needs_gp_pair {
                        self.load_i64_half_into_register(*slot, half, pinned)
                    } else {
                        self.load_to_register(*slot, pinned)
                    };
                    let lowered_kind: ValueKind = if needs_gp_pair { ValueKind::I32 } else { return_kind };
                    self.store_caller_frame_slot(reg, loc.as_caller_frame_slot().wrapping_neg() as u32, lowered_kind);
                }
            }
            i += 1;
        }
        // Prepare and execute stack transfers.
        call_desc_return_idx = 0;
        let mut i: usize = 0;
        while i < sig.return_count() {
            let return_kind = sig.get_return(i).kind();
            let needs_gp_pair = needs_gp_reg_pair(return_kind);
            let num_lowered_params: i32 = 1 + needs_gp_pair as i32;
            for pair_idx in 0..num_lowered_params {
                let half: RegPairHalf = if pair_idx == 0 { RegPairHalf::LowWord } else { RegPairHalf::HighWord };
                let loc = descriptor.get_return_location(call_desc_return_idx as usize);
                call_desc_return_idx = call_desc_return_idx.wrapping_add(1);
                if loc.is_register() {
                    rt::dcheck!(!loc.is_any_register());
                    let reg_code = loc.as_register();
                    let lowered_kind: ValueKind = if needs_gp_pair { ValueKind::I32 } else { return_kind };
                    let rc = reg_class_for(lowered_kind);
                    let reg = LiftoffRegister::from_external_code(rc, return_kind, reg_code);
                    let slot = slots.add(i);
                    if needs_gp_pair {
                        parallel_move.load_i64_half_into_register(reg, slot, half);
                    } else {
                        parallel_move.load_into_register(reg, *slot);
                    }
                }
            }
            i += 1;
        }
    }

    /// Spill one of the candidate registers.
    #[inline(never)]
    pub unsafe fn spill_one_register(&self, candidates: LiftoffRegList) -> LiftoffRegister {
        // Before spilling a regular stack slot, try to drop a "volatile" register
        // (used for caching the memory start or the instance itself). Those can be
        // reloaded without requiring a spill here.
        if self.cache_state.has_volatile_register(candidates) {
            return self.cache_state.take_volatile_register(candidates);
        }
        let spilled_reg = self.cache_state.get_next_spill_reg(candidates);
        self.spill_register(spilled_reg);
        spilled_reg
    }

    /// Spill one or two fp registers to get a pair of adjacent fp registers.
    pub unsafe fn spill_adjacent_fp_registers(&self, mut pinned: LiftoffRegList) -> LiftoffRegister {
        // We end up in this call only when:
        // [1] NEED_S128_REG_PAIR, and
        // [2] there are no pair of adjacent FP registers that are free
        rt::check!(NEED_S128_REG_PAIR, v8_fatal, c"kNeedS128RegPair");
        rt::dcheck!(
            !FP_CACHE_REG_LIST.mask_out(pinned).mask_out(self.cache_state.used_registers).has_adjacent_fp_regs_set()
        );
        // Special logic, if the top fp register is even, we might hit a case of an
        // invalid register in case 2.
        let last_fp = FP_CACHE_REG_LIST.get_last_reg_set();
        if last_fp.fp().code() as i32 % 2 == 0 {
            pinned.set_liftoff_register(last_fp);
        }
        // If half of an adjacent pair is pinned, consider the whole pair pinned.
        // Otherwise the code below would potentially spill the pinned register
        // (after first spilling the unpinned half of the pair).
        pinned = pinned.spread_set_bits_to_adjacent_fp_regs();
        // We can try to optimize the spilling here:
        // 1. Try to get a free fp register, either:
        //  a. This register is already free, or
        //  b. it had to be spilled.
        // 2. If 1a, the adjacent register is used (invariant [2]), spill it.
        // 3. If 1b, check the adjacent register:
        //  a. If free, done!
        //  b. If used, spill it.
        // We spill one register in 2 and 3a, and two registers in 3b.

        let first_reg = self.get_unused_register_reg_class(RegClass::FpReg, pinned);
        let mut low_reg = first_reg;
        let second_reg: LiftoffRegister;
        if first_reg.fp().code() as i32 % 2 == 0 {
            second_reg = LiftoffRegister::from_liftoff_code(first_reg.liftoff_code().wrapping_add(1));
        } else {
            second_reg = LiftoffRegister::from_liftoff_code(first_reg.liftoff_code().wrapping_sub(1));
            low_reg = second_reg;
        }
        if self.cache_state.is_used(second_reg) {
            self.spill_register(second_reg);
        }
        low_reg
    }

    #[inline(never)]
    pub unsafe fn spill_register(&self, reg: LiftoffRegister) {
        // DCHECK(!cache_state.frozen);
        if reg.is_gp() && self.cache_state.cached_instance_data.eq(reg.gp().base) {
            self.cache_state.clear_cached_instance_register();
            return;
        }
        if reg.is_gp() && self.cache_state.cached_mem_start.eq(reg.gp().base) {
            self.cache_state.clear_cached_mem_start_register();
            return;
        }
        let mut remaining_uses = self.cache_state.get_use_count(reg) as i32;
        rt::dcheck!(0 < remaining_uses);
        let mut idx = self.cache_state.stack_height().wrapping_sub(1);
        'outer: loop {
            'next: {
                rt::dcheck!(self.cache_state.stack_height() > idx);
                let slot = self.cache_state.stack_state.index_mut(idx as usize);
                if !slot.is_reg() || !slot.reg().overlaps(reg) {
                    break 'next;
                }
                if slot.reg().is_pair() {
                    // Make sure to decrement *both* registers in a pair, because the
                    // {clear_used} call below only clears one of them.
                    self.cache_state.dec_used(slot.reg().low());
                    self.cache_state.dec_used(slot.reg().high());
                    self.cache_state.last_spilled_regs.set_liftoff_register(slot.reg().low());
                    self.cache_state.last_spilled_regs.set_liftoff_register(slot.reg().high());
                }
                self.spill_i32_liftoff_register((*slot).offset(), slot.reg(), slot.kind());
                slot.make_stack();
                remaining_uses = remaining_uses.wrapping_sub(1);
                if remaining_uses == 0 {
                    break 'outer;
                }
            }
            idx = idx.wrapping_sub(1);
        }
        self.cache_state.clear_used(reg);
        self.cache_state.last_spilled_regs.set_liftoff_register(reg);
    }

    pub unsafe fn set_num_locals(&self, num_locals: u32) {
        rt::dcheck!(0 == self.num_locals); // only call this once.
        self.m().num_locals = num_locals;
        if num_locals > Self::INLINE_LOCAL_KINDS {
            *self.more_local_kinds().m() = malloc(num_locals as usize * size_of::<ValueKind>()).cast();
            rt::dcheck!(!(*self.more_local_kinds()).is_null());
        }
    }
}

pub unsafe fn print_liftoff_var_state(os: Ptr<ostream>, slot: LiftoffVarState) -> Ptr<ostream> {
    print_str(print_str(os, name(slot.kind())), c":".p());
    match slot.loc() {
        LiftoffVarStateLocation::Stack => {
            print_str(os, c"s0x".p()).shl_2(Some(hex_plain)).shl_i32(slot.offset()).shl_2(Some(dec_plain))
        }
        LiftoffVarStateLocation::Register => print_liftoff_register(os, slot.reg()),
        LiftoffVarStateLocation::IntConst => print_str(os, c"c".p()).shl_i32(slot.i32_const()),
    }
}
