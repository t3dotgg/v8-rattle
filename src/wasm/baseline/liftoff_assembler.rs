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
use crate::lib::ios::{dec, hex};
use crate::lib::iterator::{ne_2, reverse_iterator};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::variant::variant_2;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::platform::memory::{free, malloc};
use crate::src::base::small_vector::{SmallVector, SmallVectorZoneAllocator};
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::base::vector::{ConstVector, Vector, vector_of_with_size};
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
use crate::src::copies::base::iterator::reversed;
use crate::src::copies::base::macros::round_up_value_i32;
use crate::src::copies::base::small_vector::{INLINE_SIZE_16, INLINE_SIZE_8};
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle;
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
    pub unsafe fn new(assm: *mut LiftoffAssembler) -> Self { Self { _empty: 0 } }
}

rt::forward!(FreezeCacheState as NewWithZone<*mut LiftoffAssembler, (), false, (), (), false>: new(assm: *mut LiftoffAssembler) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffAssembler {
    pub base: Assembler,
    pub isolate: *mut Isolate,
    /// This handle will be patched with the code object on installation.
    pub code_object: Handle<HeapObject>,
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
    pub bailout_detail: *const i8,
}

impl LiftoffAssembler {
    #[inline(always)]
    pub unsafe fn more_local_kinds(&self) -> *mut *mut ValueKind { &raw const self.local_kinds as *mut *mut ValueKind }
}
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
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        SmallZoneVector::construct::<{ INLINE_SIZE_16 }>(&raw mut (*this).stack_state, zone);
        (*this).used_registers = LiftoffRegList::new();
        (*this).register_use_count = [0; AFTER_MAX_LIFTOFF_REG_CODE as usize];
        (*this).last_spilled_regs = LiftoffRegList::new();
        (*this).cached_instance_data = NO_REG;
        (*this).cached_mem_index = Self::NO_CACHED_MEM_INDEX;
        (*this).cached_mem_start = NO_REG;
    }

    /// Allow move construction and move assignment.
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        SmallZoneVector::construct_move::<{ INLINE_SIZE_16 }>(
            &raw mut (*this).stack_state,
            &raw mut (*other).stack_state,
        );
        (*this).used_registers = (*other).used_registers;
        (*this).register_use_count = (*other).register_use_count;
        (*this).last_spilled_regs = (*other).last_spilled_regs;
        (*this).cached_instance_data = (*other).cached_instance_data;
        (*this).cached_mem_index = (*other).cached_mem_index;
        (*this).cached_mem_start = (*other).cached_mem_start;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        SmallZoneVector::<LiftoffVarState, 16>::assign_move(
            &raw mut (*this).stack_state,
            &raw mut (*other).stack_state,
        );
        (*this).used_registers = (*other).used_registers;
        (*this).register_use_count = (*other).register_use_count;
        (*this).last_spilled_regs = (*other).last_spilled_regs;
        (*this).cached_instance_data = (*other).cached_instance_data;
        (*this).cached_mem_index = (*other).cached_mem_index;
        (*this).cached_mem_start = (*other).cached_mem_start;
        this
    }

    pub const NO_CACHED_MEM_INDEX: i32 = -1;

    #[inline]
    pub unsafe fn has_unused_register_reg_class(this: *const Self, rc: RegClass, pinned: LiftoffRegList) -> bool {
        if NEED_I64_REG_PAIR && matches!(rc, RegClass::GP_REG_PAIR) {
            let available_regs = GP_CACHE_REG_LIST.mask_out((*this).used_registers).mask_out(pinned);
            return available_regs.get_num_regs_set() >= 2;
        } else if NEED_S128_REG_PAIR && matches!(rc, RegClass::FP_REG_PAIR) {
            let available_regs = FP_CACHE_REG_LIST.mask_out((*this).used_registers).mask_out(pinned);
            return available_regs.has_adjacent_fp_regs_set();
        }
        let candidates = get_cache_reg_list(rc);
        Self::has_unused_register(this, candidates.mask_out(pinned))
    }

    #[inline]
    pub unsafe fn has_unused_register(this: *const Self, candidates: LiftoffRegList) -> bool {
        let available_regs = candidates.mask_out((*this).used_registers);
        !available_regs.is_empty()
    }

    #[inline]
    pub unsafe fn unused_register(this: *const Self, rc: RegClass, mut pinned: LiftoffRegList) -> LiftoffRegister {
        if NEED_I64_REG_PAIR && matches!(rc, RegClass::GP_REG_PAIR) {
            let low = LiftoffRegList::set_liftoff_register(
                &raw mut pinned,
                Self::unused_register(this, RegClass::GpReg, pinned),
            )
            .gp();
            let high = Self::unused_register(this, RegClass::GpReg, pinned).gp();
            return LiftoffRegister::for_pair(low, high);
        } else if NEED_S128_REG_PAIR && matches!(rc, RegClass::FP_REG_PAIR) {
            let available_regs = FP_CACHE_REG_LIST.mask_out((*this).used_registers).mask_out(pinned);
            let low = available_regs.get_adjacent_fp_regs_set().get_first_reg_set().fp();
            rt::dcheck!(Self::is_free(this, LiftoffRegister::for_fp_pair(low)));
            return LiftoffRegister::for_fp_pair(low);
        }
        let candidates = get_cache_reg_list(rc);
        Self::unused_register_liftoff_reg_list(this, candidates, pinned)
    }

    #[inline]
    pub unsafe fn unused_register_liftoff_reg_list(
        this: *const Self,
        candidates: LiftoffRegList,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        let available_regs = candidates.mask_out((*this).used_registers).mask_out(pinned);
        available_regs.get_first_reg_set()
    }

    /// Volatile registers are registers which are used for caching values that
    /// can easily be reloaded. Those are returned first if we run out of free
    /// registers.
    #[inline]
    pub unsafe fn has_volatile_register(this: *mut Self, candidates: LiftoffRegList) -> bool {
        ((*this).cached_instance_data.base.ne(NO_REG.base) && candidates.has_register((*this).cached_instance_data))
            || ((*this).cached_mem_start.base.ne(NO_REG.base) && candidates.has_register((*this).cached_mem_start))
    }

    #[inline]
    pub unsafe fn take_volatile_register(this: *mut Self, candidates: LiftoffRegList) -> LiftoffRegister {
        // DCHECK(!frozen);
        rt::dcheck!(Self::has_volatile_register(this, candidates));
        let reg: Register;
        if (*this).cached_instance_data.base.ne(NO_REG.base) && candidates.has_register((*this).cached_instance_data) {
            reg = (*this).cached_instance_data;
            (*this).cached_instance_data = NO_REG;
        } else {
            rt::dcheck!(candidates.has_register((*this).cached_mem_start));
            reg = (*this).cached_mem_start;
            (*this).cached_mem_start = NO_REG;
            (*this).cached_mem_index = Self::NO_CACHED_MEM_INDEX;
        }
        let ret_ = LiftoffRegister::new(reg);
        rt::dcheck!(1 == *(&raw mut (*this).register_use_count as *mut u32).offset(ret_.liftoff_code() as isize));
        *(&raw mut (*this).register_use_count as *mut u32).offset(ret_.liftoff_code() as isize) = 0;
        LiftoffRegList::clear(&raw mut (*this).used_registers, ret_);
        ret_
    }

    #[inline]
    pub unsafe fn set_cache_register(this: *mut Self, cache: *mut Register, reg: Register) {
        // DCHECK(!frozen);
        // DCHECK_EQ(no_reg, *cache);
        *cache = reg;
        let liftoff_code = LiftoffRegister::new(reg).liftoff_code();
        rt::dcheck!(0 == *(&raw mut (*this).register_use_count as *mut u32).offset(liftoff_code as isize));
        *(&raw mut (*this).register_use_count as *mut u32).offset(liftoff_code as isize) = 1;
        LiftoffRegList::set(&raw mut (*this).used_registers, reg);
    }

    #[inline]
    pub unsafe fn set_instance_cache_register(this: *mut Self, reg: Register) {
        Self::set_cache_register(this, &raw mut (*this).cached_instance_data, reg);
    }

    #[inline]
    pub unsafe fn set_mem_start_cache_register(this: *mut Self, reg: Register, memory_index: i32) {
        Self::set_cache_register(this, &raw mut (*this).cached_mem_start, reg);
        rt::dcheck!(Self::NO_CACHED_MEM_INDEX == (*this).cached_mem_index);
        (*this).cached_mem_index = memory_index;
    }

    #[inline]
    pub unsafe fn try_set_cached_instance_register(this: *mut Self, pinned: LiftoffRegList) -> Register {
        // DCHECK_EQ(no_reg, cached_instance_data);
        let available_regs = GP_CACHE_REG_LIST.mask_out(pinned).mask_out((*this).used_registers);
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
        Self::set_instance_cache_register(this, new_cache_reg);
        // DCHECK_EQ(new_cache_reg, cached_instance_data);
        new_cache_reg
    }

    #[inline(always)]
    pub unsafe fn clear_cache_register(this: *mut Self, cache: *mut Register) {
        // DCHECK(!frozen);
        if (*cache).base.eq(NO_REG.base) {
            return;
        }
        let liftoff_code = LiftoffRegister::new(*cache).liftoff_code();
        rt::dcheck!(1 == *(&raw mut (*this).register_use_count as *mut u32).offset(liftoff_code as isize));
        *(&raw mut (*this).register_use_count as *mut u32).offset(liftoff_code as isize) = 0;
        LiftoffRegList::clear_register(&raw mut (*this).used_registers, *cache);
        *cache = NO_REG;
    }

    #[inline]
    pub unsafe fn clear_cached_instance_register(this: *mut Self) {
        Self::clear_cache_register(this, &raw mut (*this).cached_instance_data);
    }

    #[inline]
    pub unsafe fn clear_cached_mem_start_register(this: *mut Self) {
        if (*this).cached_mem_index == Self::NO_CACHED_MEM_INDEX {
            return;
        }
        (*this).cached_mem_index = Self::NO_CACHED_MEM_INDEX;
        // DCHECK_NE(no_reg, cached_mem_start);
        Self::clear_cache_register(this, &raw mut (*this).cached_mem_start);
    }

    #[inline]
    pub unsafe fn clear_all_cache_registers(this: *mut Self) {
        Self::clear_cached_instance_register(this);
        Self::clear_cached_mem_start_register(this);
    }

    #[inline]
    pub unsafe fn inc_used(this: *mut Self, reg: LiftoffRegister) {
        // DCHECK(!frozen);
        if reg.is_pair() {
            Self::inc_used(this, reg.low());
            Self::inc_used(this, reg.high());
            return;
        }
        LiftoffRegList::set_liftoff_register(&raw mut (*this).used_registers, reg);
        rt::dcheck!(
            MAX_INT as u32 > *(&raw mut (*this).register_use_count as *mut u32).offset(reg.liftoff_code() as isize)
        );
        let p = (&raw mut (*this).register_use_count as *mut u32).offset(reg.liftoff_code() as isize);
        *p = (*p).wrapping_add(1);
    }

    /// Returns whether this was the last use.
    #[inline]
    pub unsafe fn dec_used(this: *mut Self, reg: LiftoffRegister) {
        // Note that we do not DCHECK(!frozen) here due to a special case: When
        // performign a call_indirect, we first create an OOL trap label (which
        // freezes the state to make sure that the safe point table remains valid)
        // and then we drop values (which doesn't invalidate safe point table, so
        // it is actually fine to do it.)
        rt::dcheck!(Self::is_used(this, reg));
        if reg.is_pair() {
            Self::dec_used(this, reg.low());
            Self::dec_used(this, reg.high());
            return;
        }
        let code = reg.liftoff_code();
        rt::dcheck!(0 < *(&raw mut (*this).register_use_count as *mut u32).offset(code as isize));
        let p = (&raw mut (*this).register_use_count as *mut u32).offset(code as isize);
        *p = (*p).wrapping_sub(1);
        if *p == 0 {
            LiftoffRegList::clear(&raw mut (*this).used_registers, reg);
        }
    }

    #[inline]
    pub unsafe fn is_used(this: *const Self, reg: LiftoffRegister) -> bool {
        if reg.is_pair() {
            return Self::is_used(this, reg.low()) || Self::is_used(this, reg.high());
        }
        let used = (*this).used_registers.has(reg);
        rt::dcheck!(
            used == (*(&raw const (*this).register_use_count as *const u32).offset(reg.liftoff_code() as isize) != 0)
        );
        used
    }

    #[inline]
    pub unsafe fn get_use_count(this: *const Self, mut reg: LiftoffRegister) -> u32 {
        if reg.is_pair() {
            rt::dcheck!(
                *(&raw const (*this).register_use_count as *const u32).offset(reg.low().liftoff_code() as isize)
                    == *(&raw const (*this).register_use_count as *const u32)
                        .offset(reg.high().liftoff_code() as isize)
            );
            reg = reg.low();
        }
        rt::dcheck!(rt::len(&raw const (*this).register_use_count) as i128 > reg.liftoff_code() as i128);
        *(&raw const (*this).register_use_count as *const u32).offset(reg.liftoff_code() as isize)
    }

    #[inline]
    pub unsafe fn clear_used(this: *mut Self, reg: LiftoffRegister) {
        // DCHECK(!frozen);
        if reg.is_pair() {
            Self::clear_used(this, reg.low());
            Self::clear_used(this, reg.high());
            return;
        }
        *(&raw mut (*this).register_use_count as *mut u32).offset(reg.liftoff_code() as isize) = 0;
        LiftoffRegList::clear(&raw mut (*this).used_registers, reg);
    }

    #[inline]
    pub unsafe fn is_free(this: *const Self, reg: LiftoffRegister) -> bool { !Self::is_used(this, reg) }

    #[inline]
    pub unsafe fn reset_used_registers(this: *mut Self) {
        // DCHECK(!frozen);
        (*this).used_registers = LiftoffRegList::new();
        rt::memset_inline(
            &raw mut (*this).register_use_count as *mut rt::c_void,
            0i32,
            size_of::<[u32; AFTER_MAX_LIFTOFF_REG_CODE as usize]>(),
        );
    }

    #[inline]
    pub unsafe fn get_next_spill_reg(this: *mut Self, candidates: LiftoffRegList) -> LiftoffRegister {
        // DCHECK(!frozen);
        rt::dcheck!(!candidates.is_empty());
        // This method should only be called if none of the candidates is free.
        rt::dcheck!(candidates.mask_out((*this).used_registers).is_empty());
        let mut unspilled = candidates.mask_out((*this).last_spilled_regs);
        if unspilled.is_empty() {
            unspilled = candidates;
            (*this).last_spilled_regs = LiftoffRegList::new();
        }
        let reg = unspilled.get_first_reg_set();
        reg
    }

    #[inline]
    pub unsafe fn stack_height(this: *const Self) -> u32 {
        SmallVectorZoneAllocator::size(&raw const (*this).stack_state.base) as u32
    }

    /// Make the copy assignment operator private (to be used from {split()}).
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        SmallZoneVector::<LiftoffVarState, 16>::assign(&raw mut (*this).stack_state, &raw const (*other).stack_state);
        (*this).used_registers = (*other).used_registers;
        (*this).register_use_count = (*other).register_use_count;
        (*this).last_spilled_regs = (*other).last_spilled_regs;
        (*this).cached_instance_data = (*other).cached_instance_data;
        (*this).cached_mem_index = (*other).cached_mem_index;
        (*this).cached_mem_start = (*other).cached_mem_start;
        this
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
    pub unsafe fn zone(this: *const Self) -> *mut Zone {
        SmallVectorZoneAllocator::<LiftoffVarState, 16>::get_allocator(&raw const (*this).cache_state.stack_state.base)
            .zone()
    }

    /// Load a cache slot to a free register.
    #[inline(always)]
    pub unsafe fn load_to_register(this: *mut Self, slot: LiftoffVarState, pinned: LiftoffRegList) -> LiftoffRegister {
        if slot.is_reg() {
            return slot.reg();
        }
        Self::load_to_register_slow(this, slot, pinned)
    }

    /// Load a cache slot to a register that has no other uses, so it can be
    /// modified.
    #[inline]
    pub unsafe fn load_to_modifiable_register(
        this: *mut Self,
        slot: LiftoffVarState,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        let reg = Self::load_to_register(this, slot, pinned);
        // TODO(jkummerow): The following line is overly optimistic, as long as
        // we don't pop the VarState, the register will never be considered free.
        if CacheState::is_free(Self::cache_state_mut(this), reg) && !pinned.has(reg) {
            return reg;
        }
        let new_reg = Self::get_unused_register_reg_class(this, reg.reg_class(), pinned);
        // {new_reg} could be equal to {reg}, but it's unused by the stack now.
        // Also, {reg} still holds the previous value, even if it was spilled.
        if !new_reg.eq(reg) {
            Self::move_liftoff_register(this, new_reg, reg, slot.kind());
        }
        new_reg
    }

    /// Pop a VarState from the stack, updating the register use count accordingly.
    #[inline(always)]
    pub unsafe fn pop_var_state(this: *mut Self) -> LiftoffVarState {
        // DCHECK(!cache_state.frozen);
        // DCHECK(!cache_state.stack_state.empty());
        let slot = *SmallVectorZoneAllocator::back_mut(&raw mut (*this).cache_state.stack_state.base);
        SmallVectorZoneAllocator::pop_back(&raw mut (*this).cache_state.stack_state.base, 1);
        if slot.is_reg() {
            CacheState::dec_used(&raw mut (*this).cache_state, slot.reg());
        }
        slot
    }

    #[inline(always)]
    pub unsafe fn pop_to_register(this: *mut Self, pinned: LiftoffRegList) -> LiftoffRegister {
        let slot = Self::pop_var_state(this);
        Self::load_to_register(this, slot, pinned)
    }

    /// Use this to pop a value into a register that has no other uses, so it
    /// can be modified.
    #[inline]
    pub unsafe fn pop_to_modifiable_register(this: *mut Self, pinned: LiftoffRegList) -> LiftoffRegister {
        let kind = (*SmallVectorZoneAllocator::back_mut(&raw mut (*this).cache_state.stack_state.base)).kind();
        let reg = Self::pop_to_register(this, pinned);
        if CacheState::is_free(Self::cache_state_mut(this), reg) && !pinned.has(reg) {
            return reg;
        }
        let new_reg = Self::get_unused_register_reg_class(this, reg.reg_class(), pinned);
        // {new_reg} could be equal to {reg}, but it's unused by the stack now.
        // Also, {reg} still holds the previous value, even if it was spilled.
        if !new_reg.eq(reg) {
            Self::move_liftoff_register(this, new_reg, reg, kind);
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
    pub unsafe fn peek_to_register(this: *mut Self, index: i32, pinned: LiftoffRegList) -> LiftoffRegister {
        // DCHECK_LT(index, cache_state.stack_state.size());
        let slot = SmallVectorZoneAllocator::end_mut(&raw mut (*this).cache_state.stack_state.base)
            .offset((-1 - index) as isize);
        if (*slot).is_reg() {
            return (*slot).reg();
        }
        let reg = Self::load_to_register(this, *slot, pinned);
        CacheState::inc_used(&raw mut (*this).cache_state, reg);
        LiftoffVarState::make_register(slot, reg);
        reg
    }

    #[inline]
    pub unsafe fn drop_values(this: *mut Self, count: i32) {
        // DCHECK(!cache_state.frozen);
        // DCHECK_GE(cache_state.stack_state.size(), count);
        let range = vector_of_with_size::<_, Vector<LiftoffVarState>>(
            SmallVectorZoneAllocator::end_mut(&raw mut (*this).cache_state.stack_state.base)
                .offset((count as isize).wrapping_neg()),
            count as usize,
        );
        for slot in rt::each(range.begin(), range.end()) {
            if (*slot).is_reg() {
                CacheState::dec_used(&raw mut (*this).cache_state, (*slot).reg());
            }
        }
        SmallVectorZoneAllocator::pop_back(&raw mut (*this).cache_state.stack_state.base, count as usize);
    }

    /// Get an unused register for class {rc}, reusing one of {try_first} if
    /// possible. May return a register from {pinned}.
    #[inline]
    pub unsafe fn get_unused_register_reg_class_liftoff_register(
        this: *mut Self,
        rc: RegClass,
        try_first: initializer_list<LiftoffRegister>,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        // DCHECK(!cache_state.frozen);
        for reg in rt::values(try_first.begin(), try_first.end()) {
            rt::dcheck!(reg.reg_class() == rc);
            if CacheState::is_free(&raw const (*this).cache_state, reg) {
                return reg;
            }
        }
        Self::get_unused_register_reg_class(this, rc, pinned)
    }

    /// Get an unused register for class {rc}, excluding registers from {pinned},
    /// potentially spilling to free one.
    #[inline]
    pub unsafe fn get_unused_register_reg_class(
        this: *mut Self,
        rc: RegClass,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        // DCHECK(!cache_state.frozen);
        if NEED_I64_REG_PAIR && matches!(rc, RegClass::GP_REG_PAIR) {
            let mut candidates = GP_CACHE_REG_LIST.mask_out(pinned);
            let low = LiftoffRegList::clear(&raw mut candidates, Self::get_unused_register(this, candidates)).gp();
            let high = Self::get_unused_register(this, candidates).gp();
            return LiftoffRegister::for_pair(low, high);
        } else if NEED_S128_REG_PAIR && matches!(rc, RegClass::FP_REG_PAIR) {
            // FP_REG_PAIR specific logic here because we need adjacent registers, not
            // just any two registers (like GP_REG_PAIR).
            if CacheState::has_unused_register_reg_class(&raw const (*this).cache_state, rc, pinned) {
                return CacheState::unused_register(&raw const (*this).cache_state, rc, pinned);
            }
            let low_fp = Self::spill_adjacent_fp_registers(this, pinned).fp();
            return LiftoffRegister::for_fp_pair(low_fp);
        }
        let mut candidates = get_cache_reg_list(rc).mask_out(pinned);
        Self::get_unused_register(this, candidates)
    }

    /// Get an unused register of {candidates}, potentially spilling to free one.
    #[inline]
    pub unsafe fn get_unused_register(this: *mut Self, candidates: LiftoffRegList) -> LiftoffRegister {
        // DCHECK(!cache_state.frozen);
        rt::dcheck!(!candidates.is_empty());
        if CacheState::has_unused_register(&raw const (*this).cache_state, candidates) {
            return CacheState::unused_register_liftoff_reg_list(
                &raw const (*this).cache_state,
                candidates,
                LiftoffRegList::new(),
            );
        }
        Self::spill_one_register(this, candidates)
    }

    /// Spills all passed registers.
    #[inline]
    pub unsafe fn spill_registers(this: *mut Self, regs: Register, regs_2: Register) {
        {
            let mut t = rt::room!([LiftoffRegister; 2]);
            *(&raw mut t as *mut LiftoffRegister) = LiftoffRegister::new(regs);
            *(&raw mut t as *mut LiftoffRegister).add(1) = LiftoffRegister::new(regs_2);
            let range = initializer_list::<LiftoffRegister>::of(&raw mut t);
            for r in rt::values(range.begin(), range.end()) {
                if CacheState::is_free(&raw const (*this).cache_state, r) {
                    continue;
                }
                Self::spill_register(this, r);
                // DCHECK(cache_state.is_free(r));
            }
        }
    }

    /// Call this method whenever spilling something, such that the number of used
    /// spill slot can be tracked and the stack frame will be allocated big enough.
    #[inline]
    pub unsafe fn record_used_spill_offset(this: *mut Self, offset: i32) {
        if offset >= (*this).max_used_spill_offset {
            (*this).max_used_spill_offset = offset;
        }
    }

    #[inline]
    pub unsafe fn record_ool_spill_space_size(this: *mut Self, size: i32) {
        if size > (*this).ool_spill_space_size {
            (*this).ool_spill_space_size = size;
        }
    }

    #[inline]
    pub unsafe fn record_pushed_call_args(this: *mut Self, slots: i32) {
        if slots > (*this).max_pushed_argument_slots {
            (*this).max_pushed_argument_slots = slots;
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
        Self::atomic_add(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            p7,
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
        Self::atomic_sub(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            p7,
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
        Self::atomic_and(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            p7,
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
        Self::atomic_or(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            p7,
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
        Self::atomic_xor(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            p7,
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
        Self::atomic_exchange(
            p0,
            rt::same_bytes(p1),
            rt::same_bytes(p2),
            p3,
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
            p7,
            p8,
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

    pub unsafe fn emit_i32_set_cond_plain(p0: *mut Self, p1: i32, p2: u8, p3: u8, p4: u8) {
        Self::emit_i32_set_cond(p0, Condition::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_i64_eqz_plain(p0: *mut Self, p1: u8, p2: u8) {
        Self::emit_i64_eqz(p0, rt::same_bytes(p1), rt::same_bytes(p2))
    }

    pub unsafe fn emit_i64_set_cond_plain(p0: *mut Self, p1: i32, p2: u8, p3: u8, p4: u8) {
        Self::emit_i64_set_cond(p0, Condition::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f32_set_cond_plain(p0: *mut Self, p1: i32, p2: u8, p3: u8, p4: u8) {
        Self::emit_f32_set_cond(p0, Condition::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    pub unsafe fn emit_f64_set_cond_plain(p0: *mut Self, p1: i32, p2: u8, p3: u8, p4: u8) {
        Self::emit_f64_set_cond(p0, Condition::from_raw(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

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

    #[inline]
    pub unsafe fn num_locals(this: *const Self) -> u32 { (*this).num_locals }

    #[inline]
    pub unsafe fn get_total_frame_size(this: *const Self) -> i32 { (*this).max_used_spill_offset }

    #[inline]
    pub unsafe fn local_kind(this: *mut Self, index: u32) -> ValueKind {
        rt::dcheck!((*this).num_locals > index);
        let locals: *mut ValueKind = if (*this).num_locals <= Self::INLINE_LOCAL_KINDS {
            &raw mut (*this).local_kinds as *mut ValueKind
        } else {
            *(*this).more_local_kinds()
        };
        *locals.offset(index as isize)
    }

    #[inline]
    pub unsafe fn set_local_kind(this: *mut Self, index: u32, kind: ValueKind) {
        let locals: *mut ValueKind = if (*this).num_locals <= Self::INLINE_LOCAL_KINDS {
            &raw mut (*this).local_kinds as *mut ValueKind
        } else {
            *(*this).more_local_kinds()
        };
        *locals.offset(index as isize) = kind;
    }

    #[inline]
    pub unsafe fn cache_state_mut(this: *mut Self) -> *mut CacheState { &raw mut (*this).cache_state }

    #[inline]
    pub unsafe fn cache_state(this: *const Self) -> *const CacheState { &raw const (*this).cache_state }

    #[inline]
    pub unsafe fn did_bailout(this: *mut Self) -> bool {
        !matches!((*this).bailout_reason, LiftoffBailoutReason::NoReason)
    }

    #[inline]
    pub unsafe fn bailout_reason(this: *const Self) -> LiftoffBailoutReason { (*this).bailout_reason }

    #[inline]
    pub unsafe fn bailout_detail(this: *const Self) -> *const i8 { (*this).bailout_detail }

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
    unsafe fn destroy(this: *mut LiftoffAssembler) { LiftoffAssembler::destroy(this) }
}

pub static LIFTOFF_ASSEMBLER_VTABLE: rt::Const<(rt::VTable<LiftoffAssemblerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LiftoffAssemblerVtable {
        destroy: LiftoffAssembler::destroy,
        delete: |p0| unsafe {
            LiftoffAssembler::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        aborted_code_generation: |p0| unsafe { AssemblerBase::aborted_code_generation(p0 as *mut AssemblerBase) },
        patch_in_heap_number_request: |p0, p1, p2| unsafe {
            Assembler::patch_in_heap_number_request(p0 as *mut Assembler, p1, rt::same_bytes(p2))
        },
        load_from_constants_table: |p0, p1, p2| unsafe {
            MacroAssembler::load_from_constants_table(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2)
        },
        load_root_register_offset: |p0, p1, p2| unsafe {
            MacroAssembler::load_root_register_offset(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2)
        },
        load_root_relative: |p0, p1, p2| unsafe {
            MacroAssembler::load_root_relative(p0 as *mut MacroAssembler, rt::same_bytes(p1), p2)
        },
        store_root_relative: |p0, p1, p2| unsafe {
            MacroAssembler::store_root_relative(p0 as *mut MacroAssembler, p1, rt::same_bytes(p2))
        },
        load_root: |p0, p1, p2| unsafe {
            MacroAssembler::load_root(p0 as *mut MacroAssembler, rt::same_bytes(p1), RootIndex::from_raw(p2))
        },
    },
},));

/// This is subtle. In situations where control flow in the compiled function
/// does not return, it is safe to modify a frozen cache state, so long as it
/// is restored to its previous state afterwards.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveAndUnfreezeCacheState {
    pub original: *mut CacheState,
    pub saved_state: CacheState,
}

impl SaveAndUnfreezeCacheState {
    #[inline]
    pub unsafe fn construct(this: *mut Self, original: *mut CacheState, zone: *mut Zone) {
        (*this).original = original;
        CacheState::construct(&raw mut (*this).saved_state, zone);
        CacheState::split(&raw mut (*this).saved_state, original);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CacheState::steal((*this).original, &raw mut (*this).saved_state); }
}

impl rt::Destroy for SaveAndUnfreezeCacheState {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveAndUnfreezeCacheState) { SaveAndUnfreezeCacheState::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffStackSlots {
    pub slots: SmallVector<LiftoffStackSlotsSlot, 8>,
    pub asm: *mut LiftoffAssembler,
}

impl LiftoffStackSlots {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SmallVector::destroy(&raw mut (*this).slots); }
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
    pub unsafe fn construct(this: *mut Self, wasm_asm: *mut LiftoffAssembler) {
        SmallVector::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).slots);
        (*this).asm = wasm_asm;
    }

    #[inline]
    pub unsafe fn add(
        this: *mut Self,
        src: *const LiftoffVarState,
        mut src_offset: u32,
        mut half: RegPairHalf,
        mut dst_slot: i32,
    ) {
        rt::dcheck!(0 <= dst_slot);
        <SmallVector<LiftoffStackSlotsSlot, 8>>::emplace_back_u32(
            &raw mut (*this).slots,
            src,
            &raw mut src_offset,
            &raw mut half,
            &raw mut dst_slot,
        );
    }

    #[inline]
    pub unsafe fn sort_in_push_order(this: *mut Self) {
        sort_with_comp_ptr_2(
            SmallVector::begin_mut(&raw mut (*this).slots),
            SmallVector::end_mut(&raw mut (*this).slots),
            |a: *const LiftoffStackSlotsSlot, b: *const LiftoffStackSlotsSlot| (*a).dst_slot > (*b).dst_slot,
        );
    }
}

impl rt::Destroy for LiftoffStackSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiftoffStackSlots) { LiftoffStackSlots::destroy(this) }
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
    pub unsafe fn next_spill_offset(this: *mut Self, kind: ValueKind) -> i32 {
        Self::next_spill_offset_with_top_spill_offset(kind, Self::top_spill_offset(this))
    }

    #[inline]
    pub unsafe fn top_spill_offset(this: *const Self) -> i32 {
        if SmallVectorZoneAllocator::empty(&raw const (*this).cache_state.stack_state.base) {
            Self::static_stack_frame_size()
        } else {
            (*SmallVectorZoneAllocator::back(&raw const (*this).cache_state.stack_state.base)).offset()
        }
    }

    #[inline]
    pub unsafe fn push_register(this: *mut Self, mut kind: ValueKind, mut reg: LiftoffRegister) {
        rt::dcheck!(reg_class_for(kind) == reg.reg_class());
        CacheState::inc_used(&raw mut (*this).cache_state, reg);
        SmallVectorZoneAllocator::emplace_back_ref(
            &raw mut (*this).cache_state.stack_state.base,
            &raw mut kind,
            &raw mut reg,
            &mut Self::next_spill_offset(this, kind),
        );
    }

    /// Assumes that the exception is in {RETURN_REGISTER0}. This is where the
    /// exception is stored by the unwinder after a throwing call.
    #[inline]
    pub unsafe fn push_exception(this: *mut Self) {
        let mut reg = LiftoffRegister::new(RETURN_REGISTER0);
        // This is used after a call, so {RETURN_REGISTER0} is not used yet.
        rt::dcheck!(CacheState::is_free(&raw const (*this).cache_state, reg));
        CacheState::inc_used(&raw mut (*this).cache_state, reg);
        SmallVectorZoneAllocator::emplace_back_ref(
            &raw mut (*this).cache_state.stack_state.base,
            &mut ValueKind::Ref,
            &raw mut reg,
            &mut Self::next_spill_offset(this, ValueKind::Ref),
        );
    }

    #[inline]
    pub unsafe fn push_constant(this: *mut Self, mut kind: ValueKind, mut i32_const: i32) {
        SmallVectorZoneAllocator::emplace_back_ref(
            &raw mut (*this).cache_state.stack_state.base,
            &raw mut kind,
            &raw mut i32_const,
            &mut Self::next_spill_offset(this, kind),
        );
    }

    #[inline]
    pub unsafe fn push_stack(this: *mut Self, mut kind: ValueKind) {
        SmallVectorZoneAllocator::emplace_back_i32(
            &raw mut (*this).cache_state.stack_state.base,
            &raw mut kind,
            &mut Self::next_spill_offset(this, kind),
        );
    }

    /// Load a non-register cache slot to a given (fixed) register.
    #[inline]
    pub unsafe fn load_to_fixed_register(this: *mut Self, slot: LiftoffVarState, reg: LiftoffRegister) {
        rt::dcheck!(slot.is_const() || slot.is_stack());
        if slot.is_const() {
            Self::load_constant(this, reg, LiftoffVarState::constant(&raw const slot));
        } else {
            Self::fill(this, reg, slot.offset(), slot.kind());
        }
    }

    #[inline]
    pub unsafe fn pop_to_fixed_register(this: *mut Self, reg: LiftoffRegister) {
        // DCHECK(!cache_state.stack_state.empty());
        let slot = *SmallVectorZoneAllocator::back_mut(&raw mut (*this).cache_state.stack_state.base);
        SmallVectorZoneAllocator::pop_back(&raw mut (*this).cache_state.stack_state.base, 1);
        if slot.is_reg() {
            CacheState::dec_used(&raw mut (*this).cache_state, slot.reg());
            if slot.reg().eq(reg) {
                return;
            }
            if CacheState::is_used(&raw const (*this).cache_state, reg) {
                Self::spill_register(this, reg);
            }
            Self::move_liftoff_register(this, reg, slot.reg(), slot.kind());
            return;
        }
        if CacheState::is_used(&raw const (*this).cache_state, reg) {
            Self::spill_register(this, reg);
        }
        Self::load_to_fixed_register(this, slot, reg);
    }

    #[inline]
    pub unsafe fn load_smi_as_int32(this: *mut Self, dst: LiftoffRegister, src_addr: Register, offset: i32) {
        rt::dcheck!(smi_values_are31_bits());
        Self::load(
            this,
            dst,
            src_addr,
            NO_REG,
            offset as usize,
            LoadType::new(LoadTypeValue::I32Load),
            ptr::null_mut(),
            false,
            false,
            false,
        );
        Self::emit_i32_sari(this, dst.gp(), dst.gp(), SMI_TAG_SIZE);
    }

    #[inline]
    pub unsafe fn load_code_pointer(this: *mut Self, dst: Register, src_addr: Register, field_offset: i32) {
        Self::load(
            this,
            LiftoffRegister::new(dst),
            src_addr,
            NO_REG,
            field_offset.wrapping_sub(HEAP_OBJECT_TAG) as usize,
            LoadType::new(LoadTypeValue::I32Load),
            ptr::null_mut(),
            false,
            false,
            false,
        );
    }

    #[inline]
    pub unsafe fn emit_ptrsize_add(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        Self::emit_i64_add(this, LiftoffRegister::new(dst), LiftoffRegister::new(lhs), LiftoffRegister::new(rhs));
    }

    #[inline]
    pub unsafe fn emit_ptrsize_sub(this: *mut Self, dst: Register, lhs: Register, rhs: Register) {
        Self::emit_i64_sub(this, LiftoffRegister::new(dst), LiftoffRegister::new(lhs), LiftoffRegister::new(rhs));
    }

    #[inline]
    pub unsafe fn emit_ptrsize_shri(this: *mut Self, dst: Register, src: Register, amount: i32) {
        Self::emit_i64_shri(this, LiftoffRegister::new(dst), LiftoffRegister::new(src), amount);
    }

    #[inline]
    pub unsafe fn emit_ptrsize_addi(this: *mut Self, dst: Register, lhs: Register, imm: isize) {
        Self::emit_i64_addi(this, LiftoffRegister::new(dst), LiftoffRegister::new(lhs), imm);
    }

    #[inline]
    pub unsafe fn emit_ptrsize_muli(this: *mut Self, dst: Register, lhs: Register, imm: i32) {
        Self::emit_i64_muli(this, LiftoffRegister::new(dst), LiftoffRegister::new(lhs), imm);
    }

    #[inline]
    pub unsafe fn bailout(this: *mut Self, reason: LiftoffBailoutReason, detail: *const i8) {
        rt::dcheck!(!matches!(reason, LiftoffBailoutReason::NoReason));
        if !matches!((*this).bailout_reason, LiftoffBailoutReason::NoReason) {
            return;
        }
        (*this).bailout_reason = reason;
        (*this).bailout_detail = detail;
    }

    #[inline]
    pub unsafe fn load_memory_start(this: *mut Self, dst: Register, instance_data: Register, mem_index: i32) {
        if mem_index == 0 {
            Self::load_from_instance(
                this,
                dst,
                instance_data,
                WasmTrustedInstanceData::MEMORY0_START_OFFSET as i32,
                size_of::<usize>() as i32,
            );
        } else {
            Self::load_protected_pointer(
                this,
                dst,
                instance_data,
                WasmTrustedInstanceData::PROTECTED_MEMORY_BASES_AND_SIZES_OFFSET as i32,
            );
            let buffer_offset = TrustedByteArray::offset_of_data_start_trusted_fixed_address_array()
                .wrapping_sub(HEAP_OBJECT_TAG)
                .wrapping_add(SYSTEM_POINTER_SIZE.wrapping_mul(mem_index).wrapping_mul(2));
            Self::load_full_pointer(this, dst, dst, buffer_offset);
        }
    }

    #[inline]
    pub unsafe fn restore_cached_registers(
        this: *mut Self,
        mut instance_data: Register,
        mut reload_instance_data: bool,
        mem_start: Register,
        reload_mem_start: bool,
        mem_index: i32,
    ) {
        if reload_mem_start && instance_data.base.eq(NO_REG.base) {
            // If there is no instance data available, load it first into the mem_start
            // register.
            rt::dcheck!(!reload_instance_data);
            instance_data = mem_start;
            reload_instance_data = true;
        }
        if reload_instance_data {
            // DCHECK_NE(no_reg, instance_data);
            Self::load_instance_data_from_frame(this, instance_data);
        }
        if reload_mem_start {
            // DCHECK_NE(no_reg, mem_start);
            Self::load_memory_start(this, mem_start, instance_data, mem_index);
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
    pub unsafe fn construct(this: *mut Self) { SmallVector::construct::<{ INLINE_SIZE_8 }>(&raw mut (*this).map); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SmallVector::destroy(&raw mut (*this).map); }

    #[inline]
    pub unsafe fn add(this: *mut Self, mut src: LiftoffRegister, mut dst: LiftoffRegister) {
        let previous = Self::lookup(this, src);
        if previous.to_bool() {
            // DCHECK_EQ(previous, dst);
            return;
        }
        SmallVector::emplace_back(&raw mut (*this).map, &raw mut src);
        SmallVector::emplace_back(&raw mut (*this).map, &raw mut dst);
    }

    #[inline]
    pub unsafe fn lookup(this: *mut Self, src: LiftoffRegister) -> optional<LiftoffRegister> {
        let mut it = SmallVector::begin_mut(&raw mut (*this).map);
        let end = SmallVector::end_mut(&raw mut (*this).map);
        while it != end {
            if (*it).is_gp_pair() == src.is_gp_pair() && (*it).is_fp_pair() == src.is_fp_pair() && (*it).eq(src) {
                return optional::from_value_ref(*it.add(1));
            }
            it = it.add(2);
        }
        optional::new()
    }
}

impl rt::Destroy for RegisterReuseMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegisterReuseMap) { RegisterReuseMap::destroy(this) }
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
    target_state: *mut CacheState,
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
    rt::object!(register_reuse_map = RegisterReuseMap::construct());
    let source_end = source.offset(count as isize);
    while source < source_end {
        'next: {
            if (*source).is_stack() && !matches!(keep_stack_slots, MergeKeepStackSlots::TurnStackSlotsIntoRegisters) {
                *target = *source;
                // If {new_stack_offset} is set, we want to recompute stack offsets for
                // the region we are initializing such that they are contiguous. If
                // {new_stack_offset} is zero (which is an illegal stack offset), we just
                // keep the source offsets.
                if new_stack_offset != 0 {
                    new_stack_offset =
                        LiftoffAssembler::next_spill_offset_with_top_spill_offset((*source).kind(), new_stack_offset);
                    if new_stack_offset != (*source).offset() {
                        LiftoffVarState::set_offset(target, new_stack_offset);
                        ParallelMove::transfer_to_stack(parallel_move, new_stack_offset, source);
                    }
                }
                break 'next;
            }
            if (*source).is_const() && !matches!(allow_constants, MergeAllowConstants::ConstantsNotAllowed) {
                *target = *source;
                rt::dcheck!(new_stack_offset == 0);
                break 'next;
            }
            let mut reg = optional::<LiftoffRegister>::new();
            let mut needs_reg_transfer = true;
            if !matches!(allow_registers, MergeAllowRegisters::RegistersNotAllowed) {
                // First try: Keep the same register, if it's free.
                if (*source).is_reg() && CacheState::is_free(target_state, (*source).reg()) {
                    optional::assign_value(&raw mut reg, (*source).reg());
                    needs_reg_transfer = false;
                }
                // Second try: Use the same register we used before (if we reuse
                // registers).
                if !reg.to_bool() && !matches!(reuse_registers, ReuseRegisters::NoReuseRegisters) {
                    reg = RegisterReuseMap::lookup(register_reuse_map, (*source).reg());
                }
                // Third try: Use any free register.
                let rc = reg_class_for((*source).kind());
                if !reg.to_bool() && CacheState::has_unused_register_reg_class(target_state, rc, used_regs) {
                    optional::assign_value(&raw mut reg, CacheState::unused_register(target_state, rc, used_regs));
                }
            }
            // See above: Recompute the stack offset if requested.
            let mut target_offset = (*source).offset();
            if new_stack_offset != 0 {
                new_stack_offset =
                    LiftoffAssembler::next_spill_offset_with_top_spill_offset((*source).kind(), new_stack_offset);
                target_offset = new_stack_offset;
            }
            if reg.to_bool() {
                if needs_reg_transfer {
                    ParallelMove::load_into_register(parallel_move, *optional::deref_mut(&raw mut reg), *source);
                }
                if !matches!(reuse_registers, ReuseRegisters::NoReuseRegisters) {
                    RegisterReuseMap::add(register_reuse_map, (*source).reg(), *optional::deref_mut(&raw mut reg));
                }
                CacheState::inc_used(target_state, *optional::deref_mut(&raw mut reg));
                *target =
                    LiftoffVarState::with_value((*source).kind(), *optional::deref_mut(&raw mut reg), target_offset);
            } else {
                // No free register; make this a stack slot.
                *target = LiftoffVarState::new((*source).kind(), target_offset);
                ParallelMove::transfer_to_stack(parallel_move, target_offset, source);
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
        ret: *mut CacheState,
        this: *mut Self,
        num_locals: u32,
        arity: u32,
        stack_depth: u32,
        ignore_locals: IgnoreLocals,
    ) {
        CacheState::construct(ret, Self::zone(this));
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

        if (*this).cache_state.cached_instance_data.base.ne(NO_REG.base) {
            CacheState::set_instance_cache_register(ret, (*this).cache_state.cached_instance_data);
        }
        // DCHECK_EQ(cache_state.cached_mem_start == no_reg, cache_state.cached_mem_index ==
        //     CacheState::NO_CACHED_MEM_INDEX);
        if (*this).cache_state.cached_mem_start.base.ne(NO_REG.base) {
            CacheState::set_mem_start_cache_register(
                ret,
                (*this).cache_state.cached_mem_start,
                (*this).cache_state.cached_mem_index,
            );
        }
        let effective_num_locals: u32 =
            if matches!(ignore_locals, IgnoreLocals::IgnoreLocals) { 0 } else { num_locals };
        let target_height = effective_num_locals.wrapping_add(stack_depth).wrapping_add(arity);
        // Can't copy more values than we have. If this fails, you may have passed
        // a {stack_depth} that includes locals.
        rt::dcheck!(target_height <= CacheState::stack_height(&raw const (*this).cache_state));
        SmallVectorZoneAllocator::resize_no_init(&raw mut (*ret).stack_state.base, target_height as usize);
        let source_begin =
            SmallVectorZoneAllocator::data(&raw mut (*this).cache_state.stack_state.base) as *const LiftoffVarState;
        let target_begin = SmallVectorZoneAllocator::data(&raw mut (*ret).stack_state.base);
        // Compute the starts of the different regions, for source and target (see
        // pictograms above).
        let locals_source = source_begin;
        let stack_prefix_source = source_begin.offset(num_locals as isize);
        let discarded_source = stack_prefix_source.offset(stack_depth as isize);
        let merge_source = SmallVectorZoneAllocator::end_mut(&raw mut (*this).cache_state.stack_state.base)
            .offset((arity as isize).wrapping_neg()) as *const LiftoffVarState;
        let locals_target = target_begin;
        let stack_prefix_target = target_begin.offset(effective_num_locals as isize);
        let merge_target = target_begin.offset(effective_num_locals as isize).offset(stack_depth as isize);
        // Try to keep locals and the merge region in their registers. Registers used
        // multiple times need to be copied to another free register. Compute the list
        // of used registers.
        let mut used_regs = LiftoffRegList::new();
        let range =
            vector_of_with_size::<_, ConstVector<LiftoffVarState>>(locals_source, effective_num_locals as usize);
        for src in rt::each(range.begin(), range.end()) {
            if (*src).is_reg() {
                LiftoffRegList::set_liftoff_register(&raw mut used_regs, (*src).reg());
            }
        }
        // If there is more than one operand in the merge region, a stack-to-stack
        // move can interfere with a register reload, which would not be handled
        // correctly by the ParallelMove. To avoid this, spill all registers in
        // this region.
        let allow_registers: MergeAllowRegisters =
            if arity <= 1 { MergeAllowRegisters::RegistersAllowed } else { MergeAllowRegisters::RegistersNotAllowed };
        if !matches!(allow_registers, MergeAllowRegisters::RegistersNotAllowed) {
            let range_2 = vector_of_with_size::<_, ConstVector<LiftoffVarState>>(merge_source, arity as usize);
            for src in rt::each(range_2.begin(), range_2.end()) {
                if (*src).is_reg() {
                    LiftoffRegList::set_liftoff_register(&raw mut used_regs, (*src).reg());
                }
            }
        }
        rt::object!(parallel_move = ParallelMove::construct(this));
        // The merge region is often empty, hence check for this before doing any
        // work (even though not needed for correctness).
        if arity != 0 {
            // Initialize the merge region. If this region moves, try to turn stack
            // slots into registers since we need to load the value anyways.
            let keep_merge_stack_slots: MergeKeepStackSlots =
                if target_height == CacheState::stack_height(&raw const (*this).cache_state) {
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
    pub unsafe fn steal(this: *mut Self, source: *mut Self) {
        // Just use the move assignment operator.
        Self::assign_move(this, source);
    }

    pub unsafe fn split(this: *mut Self, source: *const Self) {
        // Call the private copy assignment operator.
        Self::assign(this, source);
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
        this: *mut Self,
        slots: *mut IntVector,
        spills: *mut LiftoffRegList,
        spill_location: SpillLocation,
    ) {
        for slot in rt::each(
            SmallVectorZoneAllocator::begin_mut(&raw mut (*this).stack_state.base),
            SmallVectorZoneAllocator::end_mut(&raw mut (*this).stack_state.base),
        ) {
            if !is_reference((*slot).kind()) {
                continue;
            }
            if matches!(spill_location, SpillLocation::TopOfStack) && (*slot).is_reg() {
                // Registers get spilled just before the call to the runtime. In {spills}
                // we store which of the spilled registers contain references, so that we
                // can add the spill slots to the safepoint.
                LiftoffRegList::set_liftoff_register(spills, (*slot).reg());
                continue;
            }
            rt::dcheck!(!(*slot).is_reg() || matches!(spill_location, SpillLocation::StackSlots));
            IntVector::push_back(slots, &mut get_safepoint_index_for_stack_slot(*slot));
        }
        if matches!(spill_location, SpillLocation::TopOfStack) && (*this).cached_instance_data.base.ne(NO_REG.base) {
            LiftoffRegList::set_liftoff_register(spills, LiftoffRegister::new((*this).cached_instance_data));
        }
    }

    pub unsafe fn define_safepoint(this: *mut Self, safepoint: *mut SafepointTableBuilderSafepoint) {
        // Go in reversed order to set the higher bits first; this avoids cost for
        // growing the underlying bitvector.
        let range = reversed(&raw mut (*this).stack_state);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            'next: {
                let slot = begin.deref() as *const LiftoffVarState;
                if is_reference((*slot).kind()) {
                    // TODO(v8:14422): References that are not on the stack now will get lost
                    // at the moment. Once v8:14422 is resolved, this `continue` should be
                    // revisited and potentially updated to a DCHECK.
                    if !(*slot).is_stack() {
                        break 'next;
                    }
                    SafepointTableBuilderSafepoint::define_tagged_stack_slot(
                        safepoint,
                        get_safepoint_index_for_stack_slot(*slot),
                    );
                }
            }
            reverse_iterator::<*mut LiftoffVarState>::inc_2(&raw mut begin);
        }
    }

    pub unsafe fn define_safepoint_with_callee_saved_registers(
        this: *mut Self,
        safepoint: *mut SafepointTableBuilderSafepoint,
    ) {
        for slot in rt::each(
            SmallVectorZoneAllocator::begin_mut(&raw mut (*this).stack_state.base),
            SmallVectorZoneAllocator::end_mut(&raw mut (*this).stack_state.base),
        ) {
            if !is_reference((*slot).kind()) {
                continue;
            }
            if (*slot).is_stack() {
                SafepointTableBuilderSafepoint::define_tagged_stack_slot(
                    safepoint,
                    get_safepoint_index_for_stack_slot(*slot),
                );
            } else {
                rt::dcheck!((*slot).is_reg());
                SafepointTableBuilderSafepoint::define_tagged_register(
                    safepoint,
                    (*slot).reg().gp().base.code() as i32,
                );
            }
        }
        if (*this).cached_instance_data.base.ne(NO_REG.base) {
            SafepointTableBuilderSafepoint::define_tagged_register(
                safepoint,
                (*this).cached_instance_data.base.code() as i32,
            );
        }
    }
}

impl LiftoffAssembler {
    pub unsafe fn get_total_frame_slot_count_for_gc(this: *const Self) -> i32 {
        // The GC does not care about the actual number of spill slots, just about
        // the number of references that could be there in the spilling area. Note
        // that the offset of the first spill slot is SYSTEM_POINTER_SIZE and not
        // '0'. Therefore we don't have to add '+1' here.
        (*this)
            .max_used_spill_offset
            .wrapping_add(CommonFrameConstants::FIXED_FRAME_SIZE_ABOVE_FP)
            .wrapping_add((*this).ool_spill_space_size)
            / SYSTEM_POINTER_SIZE
    }

    pub unsafe fn ool_spill_count(this: *const Self) -> i32 { (*this).ool_spill_space_size / SYSTEM_POINTER_SIZE }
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
        this: *mut Self,
        zone: *mut Zone,
        mut buffer: unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>,
    ) {
        let _buffer = rt::guard(&raw mut buffer);
        MacroAssembler::construct_zone_zone(
            this as *mut MacroAssembler,
            variant_2::from_0::<_, *mut *mut Zone>(zone),
            default_liftoff_options(),
            CodeObjectRequired::new(false),
            unique_ptr::new_move(&raw mut buffer),
        );
        (*this).base.base.vptr = rt::table!(LIFTOFF_ASSEMBLER_VTABLE);
        (*this).num_locals = 0;
        CacheState::construct(&raw mut (*this).cache_state, zone);
        (*this).max_used_spill_offset = Self::static_stack_frame_size();
        (*this).ool_spill_space_size = 0;
        (*this).max_pushed_argument_slots = 0;
        (*this).bailout_reason = LiftoffBailoutReason::NoReason;
        (*this).bailout_detail = ptr::null();
        MacroAssemblerBase::set_abort_hard(this as *mut MacroAssemblerBase, true); // Avoid calls to Abort.
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(LIFTOFF_ASSEMBLER_VTABLE);
        if (*this).num_locals > Self::INLINE_LOCAL_KINDS {
            free(*(*this).more_local_kinds() as *mut rt::c_void);
        }
        MacroAssembler::destroy(this as *mut MacroAssembler);
    }

    /// Slow path called for the method above.
    #[inline(never)]
    pub unsafe fn load_to_register_slow(
        this: *mut Self,
        slot: LiftoffVarState,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        rt::dcheck!(!slot.is_reg());
        let reg = Self::get_unused_register_reg_class(this, reg_class_for(slot.kind()), pinned);
        Self::load_to_fixed_register(this, slot, reg);
        reg
    }

    pub unsafe fn load_i64_half_into_register(
        this: *mut Self,
        slot: LiftoffVarState,
        half: RegPairHalf,
        pinned: LiftoffRegList,
    ) -> LiftoffRegister {
        if slot.is_reg() {
            return if matches!(half, RegPairHalf::LowWord) { slot.reg().low() } else { slot.reg().high() };
        }
        let dst = Self::get_unused_register_reg_class(this, RegClass::GpReg, pinned);
        if slot.is_stack() {
            Self::fill_i64_half(this, dst.gp(), slot.offset(), half);
            return dst;
        }
        rt::dcheck!(slot.is_const());
        let half_word = if matches!(half, RegPairHalf::LowWord) {
            WasmValue::to_i64(&LiftoffVarState::constant(&raw const slot))
        } else {
            WasmValue::to_i64(&LiftoffVarState::constant(&raw const slot)) >> 32
        } as i32;
        Self::load_constant(this, dst, {
            rt::local!(v = WasmValue::construct_from_i32(half_word));
            *v
        });
        dst
    }

    /// Drop a specific value from the stack; this is an expensive operation which
    /// is currently only used for exceptions.
    /// Careful: this indexes "from the other end", i.e. offset=0 is the value at
    /// the bottom of the stack.
    pub unsafe fn drop_exception_value_at_offset(this: *mut Self, offset: i32) {
        let dropped =
            SmallVectorZoneAllocator::begin_mut(&raw mut (*this).cache_state.stack_state.base).offset(offset as isize);
        if (*dropped).is_reg() {
            CacheState::dec_used(&raw mut (*this).cache_state, (*dropped).reg());
        }
        // Compute the stack offset that the remaining slots are based on.
        let mut stack_offset: i32 =
            if offset == 0 { Self::static_stack_frame_size() } else { (*dropped.offset(-1)).offset() };
        // Move remaining slots down.
        let mut slot = dropped;
        let end = SmallVectorZoneAllocator::end_mut(&raw mut (*this).cache_state.stack_state.base).sub(1);
        while slot != end {
            *slot = *slot.add(1);
            stack_offset = Self::next_spill_offset_with_top_spill_offset((*slot).kind(), stack_offset);
            // Padding could cause some spill offsets to remain the same.
            if (*slot).offset() != stack_offset {
                if (*slot).is_stack() {
                    Self::move_stack_value(this, stack_offset as u32, (*slot).offset() as u32, (*slot).kind());
                }
                LiftoffVarState::set_offset(slot, stack_offset);
            }
            slot = slot.add(1);
        }
        SmallVectorZoneAllocator::pop_back(&raw mut (*this).cache_state.stack_state.base, 1);
    }

    /// Spill all loop inputs to the stack to free registers and to ensure that we
    /// can merge different values on the back-edge.
    pub unsafe fn spill_loop_args(this: *mut Self, num: i32) {
        let range = vector_of_with_size::<_, Vector<LiftoffVarState>>(
            SmallVectorZoneAllocator::end_mut(&raw mut (*this).cache_state.stack_state.base)
                .offset((num as isize).wrapping_neg()),
            num as usize,
        );
        for slot in rt::each(range.begin(), range.end()) {
            Self::spill(this, slot);
        }
    }

    pub unsafe fn prepare_for_branch(this: *mut Self, arity: u32, pinned: LiftoffRegList, ignore_locals: IgnoreLocals) {
        let stack_base = SmallVectorZoneAllocator::data(&raw mut (*this).cache_state.stack_state.base);
        let mut seen_regs = LiftoffRegList::new();
        let mut vectors: [Vector<LiftoffVarState>; 2] = [
            vector_of_with_size::<_, Vector<LiftoffVarState>>(
                stack_base
                    .add(SmallVectorZoneAllocator::size(&raw const (*this).cache_state.stack_state.base))
                    .offset((arity as isize).wrapping_neg()),
                arity as usize,
            ),
            vector_of_with_size::<_, Vector<LiftoffVarState>>(stack_base, Self::num_locals(this) as usize),
        ];
        let num_vectors = if !matches!(ignore_locals, IgnoreLocals::IncludeLocals) { 1i32 } else { 2i32 } as usize;
        for i in 0..num_vectors {
            let range = (&raw mut vectors as *mut Vector<LiftoffVarState>).add(i);
            for slot in rt::each((*range).begin(), (*range).end()) {
                if (*slot).is_reg() {
                    // Registers used more than once can't be used for merges.
                    if !seen_regs.has((*slot).reg()) {
                        LiftoffRegList::set_liftoff_register(&raw mut seen_regs, (*slot).reg());
                        continue;
                    }
                    let rc = reg_class_for((*slot).kind());
                    if CacheState::has_unused_register_reg_class(&raw const (*this).cache_state, rc, pinned) {
                        let dst_reg = CacheState::unused_register(&raw const (*this).cache_state, rc, pinned);
                        Self::move_liftoff_register(this, dst_reg, (*slot).reg(), (*slot).kind());
                        CacheState::inc_used(&raw mut (*this).cache_state, dst_reg);
                        CacheState::dec_used(&raw mut (*this).cache_state, (*slot).reg());
                        LiftoffVarState::make_register(slot, dst_reg);
                    } else {
                        Self::spill_i32_liftoff_register(this, (*slot).offset(), (*slot).reg(), (*slot).kind());
                        CacheState::dec_used(&raw mut (*this).cache_state, (*slot).reg());
                        LiftoffVarState::make_stack(slot);
                    }
                } else if (*slot).is_const() {
                    // Materialize constants.
                    let rc = reg_class_for((*slot).kind());
                    if CacheState::has_unused_register_reg_class(&raw const (*this).cache_state, rc, pinned) {
                        let reg = CacheState::unused_register(&raw const (*this).cache_state, rc, pinned);
                        Self::load_constant(this, reg, LiftoffVarState::constant(slot));
                        CacheState::inc_used(&raw mut (*this).cache_state, reg);
                        LiftoffVarState::make_register(slot, reg);
                    } else {
                        Self::spill_i32(this, (*slot).offset(), LiftoffVarState::constant(slot));
                        LiftoffVarState::make_stack(slot);
                    }
                }
            }
        }
    }

    pub unsafe fn merge_full_stack_with(this: *mut Self, target: *mut CacheState) {
        rt::dcheck!(CacheState::stack_height(&raw const (*this).cache_state) == CacheState::stack_height(target));
        // TODO(clemensb): Reuse the same ParallelMove object to save some
        // allocations.
        rt::object!(parallel_move = ParallelMove::construct(this));
        let mut i: u32 = 0;
        let e = CacheState::stack_height(&raw const (*this).cache_state);
        while i < e {
            ParallelMove::transfer(
                parallel_move,
                *SmallVectorZoneAllocator::index_mut(&raw mut (*target).stack_state.base, i as usize),
                SmallVectorZoneAllocator::index_mut(&raw mut (*this).cache_state.stack_state.base, i as usize),
            );
            // DCHECK(!SlotInterference(target.stack_state[i], base::vector_of(cache_state.stack_state) + i + 1));
            i += 1;
        }
        // Full stack merging is only done for forward jumps, so we can just clear the
        // cache registers at the target in case of mismatch.
        if (*this).cache_state.cached_instance_data.base.ne((*target).cached_instance_data.base) {
            CacheState::clear_cached_instance_register(target);
        }
        if (*this).cache_state.cached_mem_index != (*target).cached_mem_index
            || (*this).cache_state.cached_mem_start.base.ne((*target).cached_mem_start.base)
        {
            CacheState::clear_cached_mem_start_register(target);
        }
    }

    pub unsafe fn merge_stack_with(
        this: *mut Self,
        target: *mut CacheState,
        arity: u32,
        jump_direction: JumpDirection,
    ) {
        // Before: ----------------|----- (discarded) ----|--- arity ---|
        //                         ^target_stack_height   ^stack_base   ^stack_height
        // After:  ----|-- arity --|
        //             ^           ^target_stack_height
        //             ^target_stack_base
        let stack_height = CacheState::stack_height(&raw const (*this).cache_state);
        let target_stack_height = CacheState::stack_height(target);
        rt::dcheck!(target_stack_height <= stack_height);
        rt::dcheck!(arity <= target_stack_height);
        let stack_base = stack_height.wrapping_sub(arity);
        let target_stack_base = target_stack_height.wrapping_sub(arity);
        rt::object!(parallel_move = ParallelMove::construct(this));
        for i in 0..target_stack_base {
            ParallelMove::transfer(
                parallel_move,
                *SmallVectorZoneAllocator::index_mut(&raw mut (*target).stack_state.base, i as usize),
                SmallVectorZoneAllocator::index_mut(&raw mut (*this).cache_state.stack_state.base, i as usize),
            );
            // DCHECK(!SlotInterference(target.stack_state[i], base::vector_of(cache_state.stack_state.data() + i + 1,
            //     target_stack_base - i - 1)));
            // DCHECK(!SlotInterference(target.stack_state[i], base::vector_of(cache_state.stack_state.data() + stack_base,
            //     arity)));
        }
        for i in 0..arity {
            ParallelMove::transfer(
                parallel_move,
                *SmallVectorZoneAllocator::index_mut(
                    &raw mut (*target).stack_state.base,
                    target_stack_base.wrapping_add(i) as usize,
                ),
                SmallVectorZoneAllocator::index_mut(
                    &raw mut (*this).cache_state.stack_state.base,
                    stack_base.wrapping_add(i) as usize,
                ),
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
        if (*this).cache_state.cached_instance_data.base.ne((*target).cached_instance_data.base)
            && (*target).cached_instance_data.base.ne(NO_REG.base)
        {
            // On forward jumps, just reset the cached register in the target state.
            if matches!(jump_direction, JumpDirection::ForwardJump) {
                CacheState::clear_cached_instance_register(target);
            } else if (*this).cache_state.cached_instance_data.base.ne(NO_REG.base) {
                // If the source has the instance cached but in the wrong register,
                // execute a register move as part of the stack transfer.
                ParallelMove::move_register(
                    parallel_move,
                    LiftoffRegister::new((*target).cached_instance_data),
                    LiftoffRegister::new((*this).cache_state.cached_instance_data),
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
        if ((*this).cache_state.cached_mem_start.base.ne((*target).cached_mem_start.base)
            || (*this).cache_state.cached_mem_index != (*target).cached_mem_index)
            && (*target).cached_mem_start.base.ne(NO_REG.base)
        {
            // On forward jumps, just reset the cached register in the target state.
            if matches!(jump_direction, JumpDirection::ForwardJump) {
                CacheState::clear_cached_mem_start_register(target);
            } else if (*this).cache_state.cached_mem_index == (*target).cached_mem_index {
                // DCHECK_NE(no_reg, cache_state.cached_mem_start);
                // If the source has the content but in the wrong register, execute a
                // register move as part of the stack transfer.
                ParallelMove::move_register(
                    parallel_move,
                    LiftoffRegister::new((*target).cached_mem_start),
                    LiftoffRegister::new((*this).cache_state.cached_mem_start),
                    Self::INT_PTR_KIND,
                );
            } else {
                // Otherwise (the source state has no cached content), we reload later.
                reload_mem_start = true;
            }
        }
        // Now execute stack transfers and register moves/loads.
        ParallelMove::execute(parallel_move);
        Self::restore_cached_registers(
            this,
            (*target).cached_instance_data,
            reload_instance_data,
            (*target).cached_mem_start,
            reload_mem_start,
            (*target).cached_mem_index,
        );
    }

    pub unsafe fn spill(this: *mut Self, slot: *mut LiftoffVarState) {
        match (*slot).loc() {
            LiftoffVarStateLocation::Stack => return,
            LiftoffVarStateLocation::Register => {
                Self::spill_i32_liftoff_register(this, (*slot).offset(), (*slot).reg(), (*slot).kind());
                CacheState::dec_used(&raw mut (*this).cache_state, (*slot).reg());
            }
            LiftoffVarStateLocation::IntConst => {
                Self::spill_i32(this, (*slot).offset(), LiftoffVarState::constant(slot));
            }
        }
        LiftoffVarState::make_stack(slot);
    }

    pub unsafe fn spill_locals(this: *mut Self) {
        let range = vector_of_with_size::<_, Vector<LiftoffVarState>>(
            SmallVectorZoneAllocator::data(&raw mut (*this).cache_state.stack_state.base),
            (*this).num_locals as usize,
        );
        for local_slot in rt::each(range.begin(), range.end()) {
            Self::spill(this, local_slot);
        }
    }

    pub unsafe fn spill_all_registers(this: *mut Self) {
        for slot in rt::each(
            SmallVectorZoneAllocator::begin_mut(&raw mut (*this).cache_state.stack_state.base),
            SmallVectorZoneAllocator::end_mut(&raw mut (*this).cache_state.stack_state.base),
        ) {
            if !(*slot).is_reg() {
                continue;
            }
            Self::spill_i32_liftoff_register(this, (*slot).offset(), (*slot).reg(), (*slot).kind());
            LiftoffVarState::make_stack(slot);
        }
        CacheState::clear_all_cache_registers(&raw mut (*this).cache_state);
        CacheState::reset_used_registers(&raw mut (*this).cache_state);
    }

    /// Clear any uses of {reg} in both the cache and in {possible_uses}.
    /// Any use in the stack is spilled. If any register in {possible_uses} matches
    /// {reg}, then the content of {reg} is moved to a new temporary register, and
    /// all matches in {possible_uses} are rewritten to that temporary register.
    pub unsafe fn clear_register(
        this: *mut Self,
        reg: Register,
        possible_uses: initializer_list<*mut Register>,
        pinned: *mut LiftoffRegList,
    ) {
        if reg.base.eq((*Self::cache_state_mut(this)).cached_instance_data.base) {
            CacheState::clear_cached_instance_register(Self::cache_state_mut(this));
            return;
        } else if reg.base.eq((*Self::cache_state_mut(this)).cached_mem_start.base) {
            CacheState::clear_cached_mem_start_register(Self::cache_state_mut(this));
            // The memory start may be among the {possible_uses}, e.g. for an atomic
            // compare exchange. Therefore it is necessary to iterate over the
            // {possible_uses} below, and we cannot return early.
        } else if CacheState::is_used(Self::cache_state_mut(this), LiftoffRegister::new(reg)) {
            Self::spill_register(this, LiftoffRegister::new(reg));
        }
        let mut replacement = NO_REG;
        for use_ in rt::values(possible_uses.begin(), possible_uses.end()) {
            if reg.base.ne((*use_).base) {
                continue;
            }
            if replacement.base.eq(NO_REG.base) {
                replacement = LiftoffRegList::set(
                    pinned,
                    Self::get_unused_register_reg_class(this, RegClass::GpReg, *pinned).gp(),
                );
                Self::move_(this, replacement, reg, Self::INT_PTR_KIND);
            }
            // We cannot leave this loop early. There may be multiple uses of {reg}.
            *use_ = replacement;
        }
    }
}

pub unsafe fn prepare_stack_transfers(
    sig: *const Signature<ValueKind>,
    call_descriptor: *mut CallDescriptor,
    slots: *const LiftoffVarState,
    stack_slots: *mut LiftoffStackSlots,
    parallel_move: *mut ParallelMove,
    param_regs: *mut LiftoffRegList,
) {
    // Process parameters backwards, to reduce the amount of Slot sorting for
    // the most common case - a normal Wasm Call. Slots will be mostly unsorted
    // in the Builtin call case.
    let mut call_desc_input_idx = CallDescriptor::input_count(call_descriptor) as u32;
    let num_params = Signature::parameter_count(sig) as u32;
    let mut i = num_params;
    while i > 0 {
        let param = i - 1;
        let kind = Signature::get_param(sig, param as usize);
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
            let loc = CallDescriptor::get_input_location(call_descriptor, call_desc_input_idx as usize);
            if loc.is_register() {
                rt::dcheck!(!loc.is_any_register());
                let rc: RegClass = if is_gp_pair { RegClass::GpReg } else { reg_class_for(kind) };
                let reg_code = loc.as_register();
                let reg = LiftoffRegister::from_external_code(rc, kind, reg_code);
                LiftoffRegList::set_liftoff_register(param_regs, reg);
                if is_gp_pair {
                    ParallelMove::load_i64_half_into_register(parallel_move, reg, slot, half);
                } else {
                    ParallelMove::load_into_register(parallel_move, reg, *slot);
                }
            } else {
                rt::dcheck!(loc.is_caller_frame_slot());
                let param_offset = loc.get_location().wrapping_neg().wrapping_sub(1);
                LiftoffStackSlots::add(stack_slots, slot, (*slot).offset() as u32, half, param_offset);
            }
        }
        i -= 1;
    }
}

impl LiftoffAssembler {
    /// Load parameters into the right registers / stack slots for the call.
    pub unsafe fn prepare_builtin_call(
        this: *mut Self,
        sig: *const Signature<ValueKind>,
        call_descriptor: *mut CallDescriptor,
        params: initializer_list<LiftoffVarState>,
    ) {
        rt::object!(stack_slots = LiftoffStackSlots::construct(this));
        rt::object!(parallel_move = ParallelMove::construct(this));
        let mut param_regs = LiftoffRegList::new();
        prepare_stack_transfers(sig, call_descriptor, params.begin(), stack_slots, parallel_move, &raw mut param_regs);
        Self::spill_all_registers(this);
        let param_slots = CallDescriptor::parameter_slot_count(call_descriptor) as i32;
        if param_slots > 0 {
            Self::record_pushed_call_args(this, add_argument_padding_slots(param_slots));
            LiftoffStackSlots::construct_i32(stack_slots, param_slots);
        }
        // Execute the stack transfers before filling the instance register.
        ParallelMove::execute(parallel_move);
        // Reset register use counters.
        CacheState::reset_used_registers(&raw mut (*this).cache_state);
    }

    /// Load parameters into the right registers / stack slots for the call.
    /// Move {*target} into another register if needed and update {*target} to that
    /// register, or {no_reg} if target was spilled to the stack.
    pub unsafe fn prepare_call(
        this: *mut Self,
        sig: *const Signature<ValueKind>,
        call_descriptor: *mut CallDescriptor,
        target: *mut Register,
        mut target_instance_data: Register,
    ) {
        let num_params = Signature::parameter_count(sig) as u32;
        rt::object!(stack_slots = LiftoffStackSlots::construct(this));
        rt::object!(parallel_move = ParallelMove::construct(this));
        let mut param_regs = LiftoffRegList::new();
        // Move the target instance (if supplied) into the correct instance register.
        let instance_reg = (*GP_PARAM_REGISTERS.p())[0];
        // Check that the call descriptor agrees. Input 0 is the call target, 1 is the
        // instance.
        // DCHECK_EQ(instance_reg, Register::from_code(call_descriptor->get_input_location(1).as_register()));
        LiftoffRegList::set(&raw mut param_regs, instance_reg);
        if target_instance_data.base.eq(NO_REG.base) {
            target_instance_data = (*this).cache_state.cached_instance_data;
        }
        if target_instance_data.base.ne(NO_REG.base) && target_instance_data.base.ne(instance_reg.base) {
            ParallelMove::move_register(
                parallel_move,
                LiftoffRegister::new(instance_reg),
                LiftoffRegister::new(target_instance_data),
                Self::INT_PTR_KIND,
            );
        }
        let param_slots = CallDescriptor::parameter_slot_count(call_descriptor) as i32;
        if num_params != 0 {
            let param_base = CacheState::stack_height(&raw const (*this).cache_state).wrapping_sub(num_params);
            prepare_stack_transfers(
                sig,
                call_descriptor,
                SmallVectorZoneAllocator::index_mut(&raw mut (*this).cache_state.stack_state.base, param_base as usize),
                stack_slots,
                parallel_move,
                &raw mut param_regs,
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
            ParallelMove::move_register(parallel_move, new_target, LiftoffRegister::new(*target), ValueKind::I32);
            *target = new_target.gp();
        }
        // After figuring out all register and stack moves, drop the parameter slots
        // from the stack.
        Self::drop_values(this, num_params as i32);
        // Spill all remaining cache slots.
        CacheState::clear_all_cache_registers(&raw mut (*this).cache_state);
        // Iterate backwards, spilling register slots until all registers are free.
        if !(*this).cache_state.used_registers.is_empty() {
            let mut slot = SmallVectorZoneAllocator::end_mut(&raw mut (*this).cache_state.stack_state.base).sub(1);
            'outer: loop {
                'next: {
                    // DCHECK_LE(cache_state.stack_state.begin(), slot);
                    if !(*slot).is_reg() {
                        break 'next;
                    }
                    Self::spill_i32_liftoff_register(this, (*slot).offset(), (*slot).reg(), (*slot).kind());
                    CacheState::dec_used(&raw mut (*this).cache_state, (*slot).reg());
                    LiftoffVarState::make_stack(slot);
                    if (*this).cache_state.used_registers.is_empty() {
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
            Self::record_pushed_call_args(this, param_slots);
            LiftoffStackSlots::construct_i32(stack_slots, param_slots);
        }
        // Execute the stack transfers before filling the instance register.
        ParallelMove::execute(parallel_move);
        // Reload the instance from the stack if we do not have it in a register.
        if target_instance_data.base.eq(NO_REG.base) {
            Self::load_instance_data_from_frame(this, instance_reg);
        }
    }
}

#[inline]
pub unsafe fn all_return_regs() -> LiftoffRegList {
    let mut result = LiftoffRegList::new();
    for r in rt::values_in(GP_RETURN_REGISTERS.p()) {
        LiftoffRegList::set(&raw mut result, r);
    }
    for r in rt::values_in(FP_RETURN_REGISTERS.p()) {
        LiftoffRegList::set_xmm_register(&raw mut result, r);
    }
    for r in rt::values((*SIMD128_RETURN_REGISTERS.p()).begin().__i, (*SIMD128_RETURN_REGISTERS.p()).end().__i) {
        LiftoffRegList::set_xmm_register(&raw mut result, r);
    }
    result
}

impl LiftoffAssembler {
    /// Process return values of the call.
    pub unsafe fn finish_call(this: *mut Self, sig: *const Signature<ValueKind>, call_descriptor: *mut CallDescriptor) {
        let mut call_desc_return_idx: i32 = 0;
        let range = Signature::returns(sig);
        for return_kind in rt::values(range.begin(), range.end()) {
            rt::dcheck!((call_desc_return_idx as i128) < CallDescriptor::return_count(call_descriptor) as i128);
            let needs_gp_pair = needs_gp_reg_pair(return_kind);
            let num_lowered_params: i32 = 1 + needs_gp_pair as i32;
            let lowered_kind: ValueKind = if needs_gp_pair { ValueKind::I32 } else { return_kind };
            let rc = reg_class_for(lowered_kind);
            // Initialize to anything, will be set in the loop and used afterwards.
            let mut reg_pair: [LiftoffRegister; 2] =
                [GP_CACHE_REG_LIST.get_first_reg_set(), GP_CACHE_REG_LIST.get_first_reg_set()];
            // Make sure not to clobber results in registers (which might not be the
            // first values to be processed) prematurely.
            let mut pinned = all_return_regs();
            for pair_idx in 0..num_lowered_params {
                let loc = CallDescriptor::get_return_location(call_descriptor, call_desc_return_idx as usize);
                call_desc_return_idx = call_desc_return_idx.wrapping_add(1);
                if loc.is_register() {
                    rt::dcheck!(!loc.is_any_register());
                    *(&raw mut reg_pair as *mut LiftoffRegister).offset(pair_idx as isize) =
                        LiftoffRegister::from_external_code(rc, lowered_kind, loc.as_register());
                    // See explanation in `LiftoffCompiler::ParameterProcessor`.
                    if matches!(return_kind, ValueKind::I32) {
                        rt::dcheck!(!needs_gp_pair);
                        Self::clear_i32_upper_half(this, reg_pair[0].gp());
                    }
                } else {
                    rt::dcheck!(loc.is_caller_frame_slot());
                    *(&raw mut reg_pair as *mut LiftoffRegister).offset(pair_idx as isize) =
                        Self::get_unused_register_reg_class(this, rc, pinned);
                    // Get slot offset relative to the stack pointer.
                    let offset = CallDescriptor::get_offset_to_returns(call_descriptor);
                    let return_slot = loc.get_location().wrapping_neg().wrapping_sub(offset).wrapping_sub(1);
                    Self::load_return_stack_slot(
                        this,
                        *(&raw mut reg_pair as *mut LiftoffRegister).offset(pair_idx as isize),
                        return_slot.wrapping_mul(SYSTEM_POINTER_SIZE),
                        lowered_kind,
                    );
                }
                if pair_idx == 0 {
                    LiftoffRegList::set_liftoff_register(&raw mut pinned, reg_pair[0]);
                }
            }
            if num_lowered_params == 1 {
                // For sandbox hardening, treat tagged return values from Wasm calls as
                // compressed values and re-apply the pointer compression cage base.
                if is_reference(return_kind) && CallDescriptor::is_any_wasm_function_call(call_descriptor) {
                    MacroAssembler::decompress_tagged_register(
                        this as *mut MacroAssembler,
                        reg_pair[0].gp(),
                        reg_pair[0].gp(),
                    );
                }
                Self::push_register(this, return_kind, reg_pair[0]);
            } else {
                Self::push_register(this, return_kind, LiftoffRegister::for_pair(reg_pair[0].gp(), reg_pair[1].gp()));
            }
        }
        let return_slots = CallDescriptor::return_slot_count(call_descriptor) as i32;
        Self::record_used_spill_offset(
            this,
            Self::top_spill_offset(this).wrapping_add(return_slots.wrapping_mul(SYSTEM_POINTER_SIZE)),
        );
    }

    /// Move {src} into {dst}. {src} and {dst} must be different.
    pub unsafe fn move_liftoff_register(this: *mut Self, dst: LiftoffRegister, src: LiftoffRegister, kind: ValueKind) {
        rt::dcheck!(dst.reg_class() == src.reg_class());
        rt::dcheck!(!dst.eq(src));
        if NEED_I64_REG_PAIR && dst.is_gp_pair() {
            // Use the {ParallelMove} to move pairs, as the registers in the
            // pairs might overlap.
            {
                rt::temp!(t, ParallelMove);
                ParallelMove::construct(t.p(), this);
                ParallelMove::move_register(t.live(), dst, src, kind);
            }
        } else if NEED_S128_REG_PAIR && dst.is_fp_pair() {
            // Calling low_fp is fine, Move will automatically check the kind and
            // convert this FP to its SIMD register, and use a SIMD move.
            Self::move_xmm_register(this, dst.low_fp(), src.low_fp(), kind);
        } else if dst.is_gp() {
            Self::move_(this, dst.gp(), src.gp(), kind);
        } else if HAS_INDEPENDENT_SIMD128_REGS && dst.is_simd128() {
            Self::move_xmm_register(this, dst.simd128(), src.simd128(), kind);
        } else {
            rt::dcheck!(dst.is_fp());
            Self::move_xmm_register(this, dst.fp(), src.fp(), kind);
        }
    }

    pub unsafe fn parallel_register_move(this: *mut Self, tuples: ConstVector<ParallelRegisterMoveTuple>) {
        rt::object!(parallel_move = ParallelMove::construct(this));
        for tuple in rt::values(tuples.begin(), tuples.end()) {
            if tuple.dst.eq(tuple.src) {
                continue;
            }
            ParallelMove::move_register(parallel_move, tuple.dst, tuple.src, tuple.kind);
        }
    }

    /// Move the top stack values into the expected return locations specified by
    /// the given call descriptor.
    pub unsafe fn move_to_return_locations(this: *mut Self, sig: *const FunctionSig, descriptor: *mut CallDescriptor) {
        // DCHECK_LT(0, sig->return_count());
        if FunctionSig::return_count(sig) > 1 {
            Self::move_to_return_locations_multi_return(this, sig, descriptor);
            return;
        }
        let return_kind = FunctionSig::get_return(sig, 0).base.kind();
        // Defaults to a gp reg, will be set below if return kind is not gp.
        let mut return_reg = LiftoffRegister::new((*GP_RETURN_REGISTERS.p())[0]);
        if needs_gp_reg_pair(return_kind) {
            return_reg = LiftoffRegister::for_pair((*GP_RETURN_REGISTERS.p())[0], (*GP_RETURN_REGISTERS.p())[1]);
        } else if needs_fp_reg_pair(return_kind) {
            return_reg = LiftoffRegister::for_fp_pair((*FP_RETURN_REGISTERS.p())[0]);
        } else if matches!(reg_class_for(return_kind), RegClass::FpReg) {
            return_reg = LiftoffRegister::from_xmm_register((*FP_RETURN_REGISTERS.p())[0]);
        } else if matches!(reg_class_for(return_kind), RegClass::SIMD128_REG) {
            return_reg = LiftoffRegister::from_xmm_register(*(*SIMD128_RETURN_REGISTERS.p()).index(0));
            // DCHECK_EQ(GpReg, reg_class_for(return_kind));
        }
        let slot = SmallVectorZoneAllocator::back_mut(&raw mut (*this).cache_state.stack_state.base);
        if (*slot).is_reg() {
            if !(*slot).reg().eq(return_reg) {
                Self::move_liftoff_register(this, return_reg, (*slot).reg(), (*slot).kind());
            }
        } else {
            Self::load_to_fixed_register(
                this,
                *SmallVectorZoneAllocator::back_mut(&raw mut (*this).cache_state.stack_state.base),
                return_reg,
            );
        }
    }

    /// Slow path for multi-return, called from {move_to_return_locations}.
    #[inline(never)]
    pub unsafe fn move_to_return_locations_multi_return(
        this: *mut Self,
        sig: *const FunctionSig,
        descriptor: *mut CallDescriptor,
    ) {
        // DCHECK_LT(1, sig->return_count());
        rt::object!(parallel_move = ParallelMove::construct(this));
        // We sometimes allocate a register to perform stack-to-stack moves, which can
        // cause a spill in the cache state. Conservatively save and restore the
        // original state in case it is needed after the current instruction
        // (conditional branch).
        rt::object!(saved_state = SaveAndUnfreezeCacheState::construct(&raw mut (*this).cache_state, Self::zone(this)));
        let mut call_desc_return_idx: i32 = 0;
        // DCHECK_LE(sig->return_count(), cache_state.stack_height());
        let slots = SmallVectorZoneAllocator::end_mut(&raw mut (*this).cache_state.stack_state.base)
            .offset((FunctionSig::return_count(sig) as isize).wrapping_neg());
        let pinned = LiftoffRegList::new();
        // Fill return frame slots first to ensure that all potential spills happen
        // before we prepare the stack transfers.
        let mut i: usize = 0;
        while i < FunctionSig::return_count(sig) {
            let return_kind = FunctionSig::get_return(sig, i).base.kind();
            let needs_gp_pair = needs_gp_reg_pair(return_kind);
            let num_lowered_params: i32 = 1 + needs_gp_pair as i32;
            for pair_idx in 0..num_lowered_params {
                let loc = CallDescriptor::get_return_location(descriptor, call_desc_return_idx as usize);
                call_desc_return_idx = call_desc_return_idx.wrapping_add(1);
                if loc.is_caller_frame_slot() {
                    let half: RegPairHalf = if pair_idx == 0 { RegPairHalf::LowWord } else { RegPairHalf::HighWord };
                    let slot = slots.add(i);
                    let reg: LiftoffRegister = if needs_gp_pair {
                        Self::load_i64_half_into_register(this, *slot, half, pinned)
                    } else {
                        Self::load_to_register(this, *slot, pinned)
                    };
                    let lowered_kind: ValueKind = if needs_gp_pair { ValueKind::I32 } else { return_kind };
                    Self::store_caller_frame_slot(
                        this,
                        reg,
                        loc.as_caller_frame_slot().wrapping_neg() as u32,
                        lowered_kind,
                    );
                }
            }
            i += 1;
        }
        // Prepare and execute stack transfers.
        call_desc_return_idx = 0;
        let mut i: usize = 0;
        while i < FunctionSig::return_count(sig) {
            let return_kind = FunctionSig::get_return(sig, i).base.kind();
            let needs_gp_pair = needs_gp_reg_pair(return_kind);
            let num_lowered_params: i32 = 1 + needs_gp_pair as i32;
            for pair_idx in 0..num_lowered_params {
                let half: RegPairHalf = if pair_idx == 0 { RegPairHalf::LowWord } else { RegPairHalf::HighWord };
                let loc = CallDescriptor::get_return_location(descriptor, call_desc_return_idx as usize);
                call_desc_return_idx = call_desc_return_idx.wrapping_add(1);
                if loc.is_register() {
                    rt::dcheck!(!loc.is_any_register());
                    let reg_code = loc.as_register();
                    let lowered_kind: ValueKind = if needs_gp_pair { ValueKind::I32 } else { return_kind };
                    let rc = reg_class_for(lowered_kind);
                    let reg = LiftoffRegister::from_external_code(rc, return_kind, reg_code);
                    let slot = slots.add(i);
                    if needs_gp_pair {
                        ParallelMove::load_i64_half_into_register(parallel_move, reg, slot, half);
                    } else {
                        ParallelMove::load_into_register(parallel_move, reg, *slot);
                    }
                }
            }
            i += 1;
        }
    }

    /// Spill one of the candidate registers.
    #[inline(never)]
    pub unsafe fn spill_one_register(this: *mut Self, candidates: LiftoffRegList) -> LiftoffRegister {
        // Before spilling a regular stack slot, try to drop a "volatile" register
        // (used for caching the memory start or the instance itself). Those can be
        // reloaded without requiring a spill here.
        if CacheState::has_volatile_register(&raw mut (*this).cache_state, candidates) {
            return CacheState::take_volatile_register(&raw mut (*this).cache_state, candidates);
        }
        let spilled_reg = CacheState::get_next_spill_reg(&raw mut (*this).cache_state, candidates);
        Self::spill_register(this, spilled_reg);
        spilled_reg
    }

    /// Spill one or two fp registers to get a pair of adjacent fp registers.
    pub unsafe fn spill_adjacent_fp_registers(this: *mut Self, mut pinned: LiftoffRegList) -> LiftoffRegister {
        // We end up in this call only when:
        // [1] NEED_S128_REG_PAIR, and
        // [2] there are no pair of adjacent FP registers that are free
        rt::check!(NEED_S128_REG_PAIR, v8_fatal, c"kNeedS128RegPair");
        rt::dcheck!(
            !FP_CACHE_REG_LIST.mask_out(pinned).mask_out((*this).cache_state.used_registers).has_adjacent_fp_regs_set()
        );
        // Special logic, if the top fp register is even, we might hit a case of an
        // invalid register in case 2.
        let last_fp = FP_CACHE_REG_LIST.get_last_reg_set();
        if last_fp.fp().base.code() as i32 % 2 == 0 {
            LiftoffRegList::set_liftoff_register(&raw mut pinned, last_fp);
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

        let first_reg = Self::get_unused_register_reg_class(this, RegClass::FpReg, pinned);
        let mut low_reg = first_reg;
        let second_reg: LiftoffRegister;
        if first_reg.fp().base.code() as i32 % 2 == 0 {
            second_reg = LiftoffRegister::from_liftoff_code(first_reg.liftoff_code().wrapping_add(1));
        } else {
            second_reg = LiftoffRegister::from_liftoff_code(first_reg.liftoff_code().wrapping_sub(1));
            low_reg = second_reg;
        }
        if CacheState::is_used(&raw const (*this).cache_state, second_reg) {
            Self::spill_register(this, second_reg);
        }
        low_reg
    }

    #[inline(never)]
    pub unsafe fn spill_register(this: *mut Self, reg: LiftoffRegister) {
        // DCHECK(!cache_state.frozen);
        if reg.is_gp() && (*this).cache_state.cached_instance_data.base.eq(reg.gp().base) {
            CacheState::clear_cached_instance_register(&raw mut (*this).cache_state);
            return;
        }
        if reg.is_gp() && (*this).cache_state.cached_mem_start.base.eq(reg.gp().base) {
            CacheState::clear_cached_mem_start_register(&raw mut (*this).cache_state);
            return;
        }
        let mut remaining_uses = CacheState::get_use_count(&raw const (*this).cache_state, reg) as i32;
        rt::dcheck!(0 < remaining_uses);
        let mut idx = CacheState::stack_height(&raw const (*this).cache_state).wrapping_sub(1);
        'outer: loop {
            'next: {
                rt::dcheck!(CacheState::stack_height(&raw const (*this).cache_state) > idx);
                let slot =
                    SmallVectorZoneAllocator::index_mut(&raw mut (*this).cache_state.stack_state.base, idx as usize);
                if !(*slot).is_reg() || !LiftoffRegister::overlaps(&(*slot).reg(), reg) {
                    break 'next;
                }
                if (*slot).reg().is_pair() {
                    // Make sure to decrement *both* registers in a pair, because the
                    // {clear_used} call below only clears one of them.
                    CacheState::dec_used(&raw mut (*this).cache_state, (*slot).reg().low());
                    CacheState::dec_used(&raw mut (*this).cache_state, (*slot).reg().high());
                    LiftoffRegList::set_liftoff_register(
                        &raw mut (*this).cache_state.last_spilled_regs,
                        (*slot).reg().low(),
                    );
                    LiftoffRegList::set_liftoff_register(
                        &raw mut (*this).cache_state.last_spilled_regs,
                        (*slot).reg().high(),
                    );
                }
                Self::spill_i32_liftoff_register(this, (*slot).offset(), (*slot).reg(), (*slot).kind());
                LiftoffVarState::make_stack(slot);
                remaining_uses = remaining_uses.wrapping_sub(1);
                if remaining_uses == 0 {
                    break 'outer;
                }
            }
            idx = idx.wrapping_sub(1);
        }
        CacheState::clear_used(&raw mut (*this).cache_state, reg);
        LiftoffRegList::set_liftoff_register(&raw mut (*this).cache_state.last_spilled_regs, reg);
    }

    pub unsafe fn set_num_locals(this: *mut Self, num_locals: u32) {
        rt::dcheck!(0 == (*this).num_locals); // only call this once.
        (*this).num_locals = num_locals;
        if num_locals > Self::INLINE_LOCAL_KINDS {
            *(*this).more_local_kinds() = malloc(num_locals as usize * size_of::<ValueKind>()) as *mut ValueKind;
            rt::dcheck!(!(*(*this).more_local_kinds()).is_null());
        }
    }
}

pub unsafe fn print_liftoff_var_state(os: *mut ostream, slot: LiftoffVarState) -> *mut ostream {
    print_str(print_str(os, name(slot.kind())), c":".as_ptr());
    match slot.loc() {
        LiftoffVarStateLocation::Stack => ostream::shl_2(
            ostream::shl_i32(ostream::shl_2(print_str(os, c"s0x".as_ptr()), Some(hex)), slot.offset()),
            Some(dec),
        ),
        LiftoffVarStateLocation::Register => print_liftoff_register(os, slot.reg()),
        LiftoffVarStateLocation::IntConst => ostream::shl_i32(print_str(os, c"c".as_ptr()), slot.i32_const()),
    }
}
