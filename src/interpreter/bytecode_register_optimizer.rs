// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-register-optimizer.cc, src/interpreter/bytecode-register-optimizer.h

use crate::src::ast::variables::Variable;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kMaxUInt32;
use crate::src::copies::base::logging::CmpNEImpl_u32_u32;
use crate::src::copies::lib::deque::{
    __deque_iterator_RegisterInfo_ptr_a931, deque_RegisterInfo_ptr_b783,
    op_eq___deque_iterator_RegisterInfo_ptr_a931_ref,
};
use crate::src::interpreter::bytecode_generator::{BytecodeGenerator, BytecodeGenerator_TypeHint};
use crate::src::interpreter::bytecode_operands::BytecodeOperands;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_allocator::{BytecodeRegisterAllocator, BytecodeRegisterAllocator_Observer};
use crate::src::interpreter::bytecodes::{Bytecodes, bytecode};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneDeque_RegisterInfo_ptr, ZoneVector_RegisterInfo_ptr};

pub static BytecodeRegisterOptimizer_kInvalidEquivalenceId: rt::Const<u32> = rt::Const::new(kMaxUInt32);

// kDefinitelyHasVariable means that the variable is definitely in the register.
// kMightHaveVariable means that the variable might be in the register.
pub type VariableHintMode = i32;
pub mod variable_hint_mode {
    pub const kDefinitelyHasVariable: i32 = 0;
    pub const kMightHaveVariable: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableHint {
    pub variable: *mut Variable,
    pub mode: VariableHintMode,
}

pub type MaterializedInfo = i32;
pub mod materialized_info {
    pub const kNotMaterialized: i32 = 0;
    pub const kMaterialized: i32 = 1;
}

pub type ResetVariableHint = i32;
pub mod reset_variable_hint {
    pub const kDontReset: i32 = 0;
    pub const kReset: i32 = 1;
}

// A class for tracking the state of a register. This class tracks
// which equivalence set a register is a member of and also whether a
// register is materialized in the bytecode stream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizer_RegisterInfo {
    pub register_: Register,
    pub equivalence_id_: u32,
    pub materialized_: bool,
    pub allocated_: bool,
    pub needs_flush_: bool,
    pub type_hint_: BytecodeGenerator_TypeHint,
    pub variable_hint_: VariableHint,
    // Equivalence set pointers.
    pub next_: *mut BytecodeRegisterOptimizer_RegisterInfo,
    pub prev_: *mut BytecodeRegisterOptimizer_RegisterInfo,
}

impl BytecodeRegisterOptimizer_RegisterInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, reg: Register, equivalence_id: u32, materialized: bool, allocated: bool) {
        (*this).register_ = reg;
        (*this).equivalence_id_ = equivalence_id;
        (*this).materialized_ = materialized;
        (*this).allocated_ = allocated;
        (*this).needs_flush_ = false;
        (*this).type_hint_ = BytecodeGenerator::kAny;
        (*this).variable_hint_ = VariableHint {
            variable: std::ptr::null_mut::<Variable>(),
            mode: variable_hint_mode::kDefinitelyHasVariable,
        };
        (*this).next_ = this;
        (*this).prev_ = this;
    }

    #[inline]
    pub unsafe fn register_value(this: *const Self) -> Register { (*this).register_ }

    #[inline]
    pub unsafe fn materialized(this: *const Self) -> bool { (*this).materialized_ }

    #[inline]
    pub unsafe fn set_materialized(this: *mut Self, materialized: bool) { (*this).materialized_ = materialized; }

    #[inline]
    pub unsafe fn allocated(this: *const Self) -> bool { (*this).allocated_ }

    #[inline]
    pub unsafe fn set_allocated(this: *mut Self, allocated: bool) { (*this).allocated_ = allocated; }

    #[inline]
    pub unsafe fn set_equivalence_id(this: *mut Self, equivalence_id: u32) { (*this).equivalence_id_ = equivalence_id; }

    #[inline]
    pub unsafe fn equivalence_id(this: *const Self) -> u32 { (*this).equivalence_id_ }

    // Indicates if a register should be processed when calling Flush().
    #[inline]
    pub unsafe fn needs_flush(this: *const Self) -> bool { (*this).needs_flush_ }

    #[inline]
    pub unsafe fn set_needs_flush(this: *mut Self, needs_flush: bool) { (*this).needs_flush_ = needs_flush; }

    #[inline]
    pub unsafe fn type_hint(this: *const Self) -> BytecodeGenerator_TypeHint { (*this).type_hint_ }

    #[inline]
    pub unsafe fn set_type_hint(this: *mut Self, hint: BytecodeGenerator_TypeHint) { (*this).type_hint_ = hint; }

    #[inline]
    pub unsafe fn variable_hint(this: *const Self) -> VariableHint { (*this).variable_hint_ }

    #[inline]
    pub unsafe fn set_variable_hint(this: *mut Self, hint: VariableHint) { (*this).variable_hint_ = hint; }

    #[inline]
    pub unsafe fn flush_variable_hint(this: *mut Self, reset_variable_hint: bool) {
        if reset_variable_hint {
            (*this).variable_hint_ = VariableHint {
                variable: std::ptr::null_mut::<Variable>(),
                mode: variable_hint_mode::kDefinitelyHasVariable,
            };
        } else if !(*this).variable_hint_.variable.is_null() {
            (*this).variable_hint_.mode = variable_hint_mode::kMightHaveVariable;
        }
    }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next_ }

    pub unsafe fn AddToEquivalenceSetOf(this: *mut Self, info: *mut Self) {
        // Fix old list
        (*(*this).next_).prev_ = (*this).prev_;
        (*(*this).prev_).next_ = (*this).next_;
        // Add to new list.
        (*this).next_ = (*info).next_;
        (*this).prev_ = info;
        (*(*this).prev_).next_ = this;
        (*(*this).next_).prev_ = this;
        Self::set_equivalence_id(this, Self::equivalence_id(info));
        Self::set_materialized(this, false);
        Self::set_variable_hint(this, Self::variable_hint(info));
        (*this).type_hint_ = Self::type_hint(info);
    }

    pub unsafe fn MoveToNewEquivalenceSet(
        this: *mut Self,
        equivalence_id: u32,
        materialized: MaterializedInfo,
        reset: ResetVariableHint,
    ) {
        (*(*this).next_).prev_ = (*this).prev_;
        (*(*this).prev_).next_ = (*this).next_;
        (*this).prev_ = this;
        (*this).next_ = (*this).prev_;
        (*this).equivalence_id_ = equivalence_id;
        (*this).materialized_ = materialized == materialized_info::kMaterialized;
        Self::flush_variable_hint(this, reset == reset_variable_hint::kReset);
        (*this).type_hint_ = BytecodeGenerator::kAny;
    }

    pub unsafe fn IsOnlyMemberOfEquivalenceSet(this: *const Self) -> bool { (*this).next_ as *const Self == this }
}

impl BytecodeRegisterOptimizer {
    pub unsafe fn SetVariableInRegister(this: *mut Self, var: *mut Variable, reg: Register) {
        let info = Self::GetRegisterInfo(this, reg);
        let mut it = info;
        loop {
            Self::PushToRegistersNeedingFlush(this, it);
            BytecodeRegisterOptimizer_RegisterInfo::set_variable_hint(
                it,
                VariableHint { variable: var, mode: variable_hint_mode::kDefinitelyHasVariable },
            );
            it = BytecodeRegisterOptimizer_RegisterInfo::next(it);
            if it == info {
                break;
            }
        }
    }

    pub unsafe fn GetPotentialVariableInRegister(this: *mut Self, reg: Register) -> *mut Variable {
        let info = Self::GetRegisterInfo(this, reg);
        BytecodeRegisterOptimizer_RegisterInfo::variable_hint(info).variable
    }

    pub unsafe fn IsVariableInRegister(this: *mut Self, var: *mut Variable, reg: Register) -> bool {
        let info = Self::GetRegisterInfo(this, reg);
        let hint = BytecodeRegisterOptimizer_RegisterInfo::variable_hint(info);
        hint.mode == variable_hint_mode::kDefinitelyHasVariable && hint.variable == var
    }

    pub unsafe fn GetTypeHint(this: *mut Self, reg: Register) -> BytecodeGenerator_TypeHint {
        let info = Self::GetRegisterInfo(this, reg);
        BytecodeRegisterOptimizer_RegisterInfo::type_hint(info)
    }

    pub unsafe fn SetTypeHintForAccumulator(this: *mut Self, hint: BytecodeGenerator_TypeHint) {
        if BytecodeRegisterOptimizer_RegisterInfo::type_hint((*this).accumulator_info_) != hint {
            BytecodeRegisterOptimizer_RegisterInfo::set_type_hint((*this).accumulator_info_, hint);
        }
    }

    pub unsafe fn ResetTypeHintForAccumulator(this: *mut Self) {
        BytecodeRegisterOptimizer_RegisterInfo::set_type_hint((*this).accumulator_info_, BytecodeGenerator::kAny);
    }

    pub unsafe fn IsAccumulatorReset(this: *mut Self) -> bool {
        BytecodeRegisterOptimizer_RegisterInfo::type_hint((*this).accumulator_info_) == BytecodeGenerator::kAny
    }
}

impl BytecodeRegisterOptimizer_RegisterInfo {
    pub unsafe fn IsInSameEquivalenceSet(this: *const Self, info: *mut Self) -> bool {
        Self::equivalence_id(this) == Self::equivalence_id(info)
    }

    pub unsafe fn GetAllocatedEquivalent(this: *mut Self) -> *mut Self {
        let mut visitor = this;
        loop {
            if Self::allocated(visitor) {
                return visitor;
            }
            visitor = (*visitor).next_;
            if visitor == this {
                break;
            }
        }
        std::ptr::null_mut::<Self>()
    }

    pub unsafe fn GetMaterializedEquivalent(this: *mut Self) -> *mut Self {
        let mut visitor = this;
        loop {
            if Self::materialized(visitor) {
                return visitor;
            }
            visitor = (*visitor).next_;
            if visitor == this {
                break;
            }
        }
        std::ptr::null_mut::<Self>()
    }

    pub unsafe fn GetMaterializedEquivalentOtherThan(this: *mut Self, reg: Register) -> *mut Self {
        let mut visitor = this;
        loop {
            if Self::materialized(visitor) && Self::register_value(visitor).op_ne(reg) {
                return visitor;
            }
            visitor = (*visitor).next_;
            if visitor == this {
                break;
            }
        }
        std::ptr::null_mut::<Self>()
    }

    pub unsafe fn GetEquivalentToMaterialize(this: *mut Self) -> *mut Self {
        let mut visitor = (*this).next_;
        let mut best_info: *mut Self = std::ptr::null_mut::<Self>();
        while visitor != this {
            if Self::materialized(visitor) {
                return std::ptr::null_mut::<Self>();
            }
            if Self::allocated(visitor)
                && (best_info.is_null() || Self::register_value(visitor).op_lt(Self::register_value(best_info)))
            {
                best_info = visitor;
            }
            visitor = (*visitor).next_;
        }
        best_info
    }

    pub unsafe fn MarkTemporariesAsUnmaterialized(this: *mut Self, temporary_base: Register) {
        let mut visitor = (*this).next_;
        while visitor != this {
            if Self::register_value(visitor).op_ge(temporary_base) {
                Self::set_materialized(visitor, false);
            }
            visitor = (*visitor).next_;
        }
    }

    pub unsafe fn GetEquivalent(this: *mut Self) -> *mut Self { (*this).next_ }
}

impl BytecodeRegisterOptimizer {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        register_allocator: *mut BytecodeRegisterAllocator,
        fixed_registers_count: i32,
        parameter_count: i32,
        bytecode_writer: *mut BytecodeRegisterOptimizer_BytecodeWriter,
    ) {
        *(this as *mut BytecodeRegisterAllocator_Observer) = BytecodeRegisterAllocator_Observer::new();
        (*this).base.vptr = &raw const BytecodeRegisterOptimizer_VTABLE.0.0.slots as *const rt::Table;
        (*this).accumulator_ = Register::virtual_accumulator();
        (*this).temporary_base_ = Register::new(fixed_registers_count);
        (*this).max_register_index_ = fixed_registers_count.wrapping_sub(1);
        (*this).register_info_table_ = ZoneVector_RegisterInfo_ptr::new(zone);
        (*this).registers_needing_flushed_ = ZoneDeque_RegisterInfo_ptr::new(zone);
        (*this).equivalence_id_ = 0;
        (*this).bytecode_writer_ = bytecode_writer;
        (*this).flush_required_ = false;
        (*this).zone_ = zone;
        BytecodeRegisterAllocator::set_observer(register_allocator, this as *mut BytecodeRegisterAllocator_Observer);
        let first_slot_index: i32 = parameter_count.wrapping_sub(1);
        (*this).register_info_table_offset_ = Register::FromParameterIndex(first_slot_index).index().wrapping_neg();
        // Initialize register map for parameters, locals, and the
        // accumulator.
        ZoneVector_RegisterInfo_ptr::resize(
            &raw mut (*this).register_info_table_,
            ((*this).register_info_table_offset_ as usize).wrapping_add((*this).temporary_base_.index() as usize),
        );
        let mut i: usize = 0;
        while i < ZoneVector_RegisterInfo_ptr::size(&raw const (*this).register_info_table_) {
            *ZoneVector_RegisterInfo_ptr::op_index(&raw mut (*this).register_info_table_, i) =
                Zone::New_RegisterInfo_eab0(
                    zone,
                    &mut Self::RegisterFromRegisterInfoTableIndex(this, i),
                    &mut Self::NextEquivalenceId(this),
                    &mut true,
                    &mut true,
                );
            i = i.wrapping_add(1);
        }
        (*this).accumulator_info_ = Self::GetRegisterInfo(this, (*this).accumulator_);
    }

    pub unsafe fn PushToRegistersNeedingFlush(this: *mut Self, reg: *mut BytecodeRegisterOptimizer_RegisterInfo) {
        // Flushing is required in two cases:
        // 1) Two or more registers in the same equivalence set.
        // 2) Binding a variable to a register.
        (*this).flush_required_ = true;
        if !BytecodeRegisterOptimizer_RegisterInfo::needs_flush(reg) {
            BytecodeRegisterOptimizer_RegisterInfo::set_needs_flush(reg, true);
            deque_RegisterInfo_ptr_b783::push_back(&raw mut (*this).registers_needing_flushed_.base, &raw const reg);
        }
    }

    pub unsafe fn EnsureAllRegistersAreFlushed(this: *const Self) -> bool {
        for reg_info in rt::values(
            ZoneVector_RegisterInfo_ptr::begin(&raw const (*this).register_info_table_),
            ZoneVector_RegisterInfo_ptr::end(&raw const (*this).register_info_table_),
        ) {
            if BytecodeRegisterOptimizer_RegisterInfo::needs_flush(reg_info) {
                return false;
            } else if !BytecodeRegisterOptimizer_RegisterInfo::IsOnlyMemberOfEquivalenceSet(reg_info) {
                return false;
            } else if BytecodeRegisterOptimizer_RegisterInfo::allocated(reg_info)
                && !BytecodeRegisterOptimizer_RegisterInfo::materialized(reg_info)
            {
                return false;
            }
        }
        true
    }

    pub unsafe fn Flush(this: *mut Self) {
        if !(*this).flush_required_ {
            return;
        }
        // Materialize all live registers and break equivalences.
        let mut begin_1 = deque_RegisterInfo_ptr_b783::begin(&raw mut (*this).registers_needing_flushed_.base);
        let end_1 = deque_RegisterInfo_ptr_b783::end(&raw mut (*this).registers_needing_flushed_.base);
        while !op_eq___deque_iterator_RegisterInfo_ptr_a931_ref(begin_1, end_1) {
            'next: {
                let reg_info = *begin_1.op_deref();
                if !BytecodeRegisterOptimizer_RegisterInfo::needs_flush(reg_info) {
                    break 'next;
                }
                BytecodeRegisterOptimizer_RegisterInfo::set_needs_flush(reg_info, false);
                BytecodeRegisterOptimizer_RegisterInfo::flush_variable_hint(reg_info, false);
                BytecodeRegisterOptimizer_RegisterInfo::set_type_hint(reg_info, BytecodeGenerator::kAny);
                let materialized: *mut BytecodeRegisterOptimizer_RegisterInfo =
                    if BytecodeRegisterOptimizer_RegisterInfo::materialized(reg_info) {
                        reg_info
                    } else {
                        BytecodeRegisterOptimizer_RegisterInfo::GetMaterializedEquivalent(reg_info)
                    };
                if !materialized.is_null() {
                    // Walk equivalents of materialized registers, materializing
                    // each equivalent register as necessary and placing in their
                    // own equivalence set.
                    let mut equivalent = std::ptr::null_mut::<BytecodeRegisterOptimizer_RegisterInfo>();
                    while {
                        equivalent = BytecodeRegisterOptimizer_RegisterInfo::GetEquivalent(materialized);
                        equivalent
                    } != materialized
                    {
                        if BytecodeRegisterOptimizer_RegisterInfo::allocated(equivalent)
                            && !BytecodeRegisterOptimizer_RegisterInfo::materialized(equivalent)
                        {
                            Self::OutputRegisterTransfer(this, materialized, equivalent);
                        }
                        BytecodeRegisterOptimizer_RegisterInfo::MoveToNewEquivalenceSet(
                            equivalent,
                            Self::NextEquivalenceId(this),
                            materialized_info::kMaterialized,
                            reset_variable_hint::kDontReset,
                        );
                        BytecodeRegisterOptimizer_RegisterInfo::set_needs_flush(equivalent, false);
                    }
                } else {
                    BytecodeRegisterOptimizer_RegisterInfo::MoveToNewEquivalenceSet(
                        reg_info,
                        Self::NextEquivalenceId(this),
                        materialized_info::kNotMaterialized,
                        reset_variable_hint::kDontReset,
                    );
                }
            }
            __deque_iterator_RegisterInfo_ptr_a931::op_inc(&raw mut begin_1);
        }
        deque_RegisterInfo_ptr_b783::clear(&raw mut (*this).registers_needing_flushed_.base);
        (*this).flush_required_ = false;
    }

    pub unsafe fn OutputRegisterTransfer(
        this: *mut Self,
        input_info: *mut BytecodeRegisterOptimizer_RegisterInfo,
        output_info: *mut BytecodeRegisterOptimizer_RegisterInfo,
    ) {
        let input = BytecodeRegisterOptimizer_RegisterInfo::register_value(input_info);
        let output = BytecodeRegisterOptimizer_RegisterInfo::register_value(output_info);
        if input.op_eq((*this).accumulator_) {
            ((**((*this).bytecode_writer_ as *const *const BytecodeRegisterOptimizer_BytecodeWriter_vtable)).EmitStar)(
                (*this).bytecode_writer_,
                rt::same_bytes(output),
            );
        } else if output.op_eq((*this).accumulator_) {
            ((**((*this).bytecode_writer_ as *const *const BytecodeRegisterOptimizer_BytecodeWriter_vtable)).EmitLdar)(
                (*this).bytecode_writer_,
                rt::same_bytes(input),
            );
        } else {
            ((**((*this).bytecode_writer_ as *const *const BytecodeRegisterOptimizer_BytecodeWriter_vtable)).EmitMov)(
                (*this).bytecode_writer_,
                rt::same_bytes(input),
                rt::same_bytes(output),
            );
        }
        if output.op_ne((*this).accumulator_) {
            (*this).max_register_index_ = (*this).max_register_index_.max(output.index());
        }
        BytecodeRegisterOptimizer_RegisterInfo::set_materialized(output_info, true);
    }

    pub unsafe fn CreateMaterializedEquivalent(this: *mut Self, info: *mut BytecodeRegisterOptimizer_RegisterInfo) {
        let unmaterialized = BytecodeRegisterOptimizer_RegisterInfo::GetEquivalentToMaterialize(info);
        if !unmaterialized.is_null() {
            Self::OutputRegisterTransfer(this, info, unmaterialized);
        }
    }

    pub unsafe fn GetMaterializedEquivalentNotAccumulator(
        this: *mut Self,
        info: *mut BytecodeRegisterOptimizer_RegisterInfo,
    ) -> *mut BytecodeRegisterOptimizer_RegisterInfo {
        if BytecodeRegisterOptimizer_RegisterInfo::materialized(info) {
            return info;
        }
        let mut result =
            BytecodeRegisterOptimizer_RegisterInfo::GetMaterializedEquivalentOtherThan(info, (*this).accumulator_);
        if result.is_null() {
            Self::Materialize(this, info);
            result = info;
        }
        result
    }

    pub unsafe fn Materialize(this: *mut Self, info: *mut BytecodeRegisterOptimizer_RegisterInfo) {
        if !BytecodeRegisterOptimizer_RegisterInfo::materialized(info) {
            let materialized = BytecodeRegisterOptimizer_RegisterInfo::GetMaterializedEquivalent(info);
            Self::OutputRegisterTransfer(this, materialized, info);
        }
    }

    pub unsafe fn AddToEquivalenceSet(
        this: *mut Self,
        set_member: *mut BytecodeRegisterOptimizer_RegisterInfo,
        non_set_member: *mut BytecodeRegisterOptimizer_RegisterInfo,
    ) {
        // Equivalence class is now of size >= 2, so we make sure it will be flushed.
        Self::PushToRegistersNeedingFlush(this, non_set_member);
        BytecodeRegisterOptimizer_RegisterInfo::AddToEquivalenceSetOf(non_set_member, set_member);
    }

    pub unsafe fn RegisterTransfer(
        this: *mut Self,
        input_info: *mut BytecodeRegisterOptimizer_RegisterInfo,
        output_info: *mut BytecodeRegisterOptimizer_RegisterInfo,
    ) {
        let output_is_observable =
            Self::RegisterIsObservable(this, BytecodeRegisterOptimizer_RegisterInfo::register_value(output_info));
        let in_same_equivalence_set =
            BytecodeRegisterOptimizer_RegisterInfo::IsInSameEquivalenceSet(output_info, input_info);
        if in_same_equivalence_set
            && (!output_is_observable || BytecodeRegisterOptimizer_RegisterInfo::materialized(output_info))
        {
            return;
        }
        // Materialize an alternate in the equivalence set that
        // |output_info| is leaving.
        if BytecodeRegisterOptimizer_RegisterInfo::materialized(output_info) {
            Self::CreateMaterializedEquivalent(this, output_info);
        }
        // Add |output_info| to new equivalence set.
        if !in_same_equivalence_set {
            Self::AddToEquivalenceSet(this, input_info, output_info);
        }
        if output_is_observable {
            // Force store to be emitted when register is observable.
            BytecodeRegisterOptimizer_RegisterInfo::set_materialized(output_info, false);
            let materialized_info = BytecodeRegisterOptimizer_RegisterInfo::GetMaterializedEquivalent(input_info);
            Self::OutputRegisterTransfer(this, materialized_info, output_info);
        }
        let input_is_observable =
            Self::RegisterIsObservable(this, BytecodeRegisterOptimizer_RegisterInfo::register_value(input_info));
        if input_is_observable {
            // If input is observable by the debugger, mark all other temporaries
            // registers as unmaterialized so that this register is used in preference.
            BytecodeRegisterOptimizer_RegisterInfo::MarkTemporariesAsUnmaterialized(
                input_info,
                (*this).temporary_base_,
            );
        }
    }

    pub unsafe fn PrepareOutputRegister(this: *mut Self, reg: Register) {
        let reg_info = Self::GetRegisterInfo(this, reg);
        if BytecodeRegisterOptimizer_RegisterInfo::materialized(reg_info) {
            Self::CreateMaterializedEquivalent(this, reg_info);
        }
        BytecodeRegisterOptimizer_RegisterInfo::MoveToNewEquivalenceSet(
            reg_info,
            Self::NextEquivalenceId(this),
            materialized_info::kMaterialized,
            reset_variable_hint::kReset,
        );
        (*this).max_register_index_ =
            (*this).max_register_index_.max(BytecodeRegisterOptimizer_RegisterInfo::register_value(reg_info).index());
    }

    pub unsafe fn PrepareOutputRegisterList(this: *mut Self, reg_list: RegisterList) {
        let start_index: i32 = reg_list.first_register().index();
        for i in 0..reg_list.register_count() {
            let current = Register::new(start_index.wrapping_add(i));
            Self::PrepareOutputRegister(this, current);
        }
    }

    pub unsafe fn GetInputRegister(this: *mut Self, reg: Register) -> Register {
        let reg_info = Self::GetRegisterInfo(this, reg);
        if BytecodeRegisterOptimizer_RegisterInfo::materialized(reg_info) {
            reg
        } else {
            let equivalent_info = Self::GetMaterializedEquivalentNotAccumulator(this, reg_info);
            BytecodeRegisterOptimizer_RegisterInfo::register_value(equivalent_info)
        }
    }

    pub unsafe fn GetInputRegisterList(this: *mut Self, reg_list: RegisterList) -> RegisterList {
        if reg_list.register_count() == 1 {
            // If there is only a single register, treat it as a normal input register.
            let reg = Self::GetInputRegister(this, reg_list.first_register());
            RegisterList::new_Register(reg)
        } else {
            let start_index: i32 = reg_list.first_register().index();
            for i in 0..reg_list.register_count() {
                let current = Register::new(start_index.wrapping_add(i));
                let input_info = Self::GetRegisterInfo(this, current);
                Self::Materialize(this, input_info);
            }
            reg_list
        }
    }

    pub unsafe fn GrowRegisterMap(this: *mut Self, reg: Register) {
        let index = Self::GetRegisterInfoTableIndex(this, reg);
        if index >= ZoneVector_RegisterInfo_ptr::size(&raw const (*this).register_info_table_) {
            let new_size: usize = index.wrapping_add(1);
            let old_size = ZoneVector_RegisterInfo_ptr::size(&raw const (*this).register_info_table_);
            ZoneVector_RegisterInfo_ptr::resize(&raw mut (*this).register_info_table_, new_size);
            for i in old_size..new_size {
                *ZoneVector_RegisterInfo_ptr::op_index(&raw mut (*this).register_info_table_, i) =
                    Zone::New_RegisterInfo_eab0(
                        Self::zone(this),
                        &mut Self::RegisterFromRegisterInfoTableIndex(this, i),
                        &mut Self::NextEquivalenceId(this),
                        &mut true,
                        &mut false,
                    );
            }
        }
    }

    pub unsafe fn AllocateRegister(this: *mut Self, info: *mut BytecodeRegisterOptimizer_RegisterInfo) {
        BytecodeRegisterOptimizer_RegisterInfo::set_allocated(info, true);
        if !BytecodeRegisterOptimizer_RegisterInfo::materialized(info) {
            BytecodeRegisterOptimizer_RegisterInfo::MoveToNewEquivalenceSet(
                info,
                Self::NextEquivalenceId(this),
                materialized_info::kMaterialized,
                reset_variable_hint::kReset,
            );
        }
    }

    pub unsafe fn RegisterAllocateEvent(this: *mut Self, reg: Register) {
        Self::AllocateRegister(this, Self::GetOrCreateRegisterInfo(this, reg));
    }

    pub unsafe fn RegisterListAllocateEvent(this: *mut Self, reg_list: RegisterList) {
        if reg_list.register_count() != 0 {
            let first_index: i32 = reg_list.first_register().index();
            Self::GrowRegisterMap(
                this,
                Register::new(first_index.wrapping_add(reg_list.register_count()).wrapping_sub(1)),
            );
            for i in 0..reg_list.register_count() {
                Self::AllocateRegister(this, Self::GetRegisterInfo(this, Register::new(first_index.wrapping_add(i))));
            }
        }
    }

    pub unsafe fn RegisterListFreeEvent(this: *mut Self, reg_list: RegisterList) {
        let first_index: i32 = reg_list.first_register().index();
        for i in 0..reg_list.register_count() {
            BytecodeRegisterOptimizer_RegisterInfo::set_allocated(
                Self::GetRegisterInfo(this, Register::new(first_index.wrapping_add(i))),
                false,
            );
        }
    }

    pub unsafe fn RegisterFreeEvent(this: *mut Self, reg: Register) {
        BytecodeRegisterOptimizer_RegisterInfo::set_allocated(Self::GetRegisterInfo(this, reg), false);
    }
}

// An optimization stage for eliminating unnecessary transfers between
// registers. The bytecode generator uses temporary registers
// liberally for correctness and convenience and this stage removes
// transfers that are not required and preserves correctness.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizer {
    pub base: BytecodeRegisterAllocator_Observer,
    pub accumulator_: Register,
    pub accumulator_info_: *mut BytecodeRegisterOptimizer_RegisterInfo,
    pub temporary_base_: Register,
    pub max_register_index_: i32,
    // Direct mapping to register info.
    pub register_info_table_: ZoneVector_RegisterInfo_ptr,
    pub register_info_table_offset_: i32,
    pub registers_needing_flushed_: ZoneDeque_RegisterInfo_ptr,
    // Counter for equivalence sets identifiers.
    pub equivalence_id_: u32,
    pub bytecode_writer_: *mut BytecodeRegisterOptimizer_BytecodeWriter,
    pub flush_required_: bool,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizer_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizer),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizer),
    pub RegisterAllocateEvent: unsafe fn(*mut BytecodeRegisterOptimizer, u32),
    pub RegisterListAllocateEvent: unsafe fn(*mut BytecodeRegisterOptimizer, usize),
    pub RegisterListFreeEvent: unsafe fn(*mut BytecodeRegisterOptimizer, usize),
    pub RegisterFreeEvent: unsafe fn(*mut BytecodeRegisterOptimizer, u32),
}

pub static BytecodeRegisterOptimizer_VTABLE: rt::Const<(rt::VTable<BytecodeRegisterOptimizer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeRegisterOptimizer_vtable {
            destroy: BytecodeRegisterOptimizer::dtor,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizer::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<BytecodeRegisterOptimizer>());
            },
            RegisterAllocateEvent: |p0, p1| unsafe {
                BytecodeRegisterOptimizer::RegisterAllocateEvent(p0, rt::same_bytes(p1))
            },
            RegisterListAllocateEvent: |p0, p1| unsafe {
                BytecodeRegisterOptimizer::RegisterListAllocateEvent(p0, rt::same_bytes(p1))
            },
            RegisterListFreeEvent: |p0, p1| unsafe {
                BytecodeRegisterOptimizer::RegisterListFreeEvent(p0, rt::same_bytes(p1))
            },
            RegisterFreeEvent: |p0, p1| unsafe { BytecodeRegisterOptimizer::RegisterFreeEvent(p0, rt::same_bytes(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizer_BytecodeWriter_vtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizer_BytecodeWriter),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizer_BytecodeWriter),
    pub EmitLdar: unsafe fn(*mut BytecodeRegisterOptimizer_BytecodeWriter, u32),
    pub EmitStar: unsafe fn(*mut BytecodeRegisterOptimizer_BytecodeWriter, u32),
    pub EmitMov: unsafe fn(*mut BytecodeRegisterOptimizer_BytecodeWriter, u32, u32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizer_BytecodeWriter {
    pub vptr: *const rt::Table,
}

pub static BytecodeRegisterOptimizer_BytecodeWriter_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizer_BytecodeWriter_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeRegisterOptimizer_BytecodeWriter_vtable {
        destroy: BytecodeRegisterOptimizer_BytecodeWriter::dtor,
        delete: |p0| unsafe {
            BytecodeRegisterOptimizer_BytecodeWriter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        EmitLdar: |p0, p1| rt::pure_virtual(),
        EmitStar: |p0, p1| rt::pure_virtual(),
        EmitMov: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl BytecodeRegisterOptimizer_BytecodeWriter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const BytecodeRegisterOptimizer_BytecodeWriter_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl BytecodeRegisterOptimizer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneDeque_RegisterInfo_ptr::dtor(&raw mut (*this).registers_needing_flushed_);
        BytecodeRegisterAllocator_Observer::dtor(this as *mut BytecodeRegisterAllocator_Observer);
    }

    // Perform explicit register transfer operations.
    #[inline]
    pub unsafe fn DoLdar(this: *mut Self, input: Register) {
        // TODO(rmcilroy): Avoid treating accumulator loads as clobbering the
        // accumulator until the value is actually materialized in the accumulator.
        let input_info = Self::GetRegisterInfo(this, input);
        Self::RegisterTransfer(this, input_info, (*this).accumulator_info_);
    }

    #[inline]
    pub unsafe fn DoStar(this: *mut Self, output: Register) {
        let output_info = Self::GetRegisterInfo(this, output);
        Self::RegisterTransfer(this, (*this).accumulator_info_, output_info);
    }

    #[inline]
    pub unsafe fn DoMov(this: *mut Self, input: Register, output: Register) {
        let input_info = Self::GetRegisterInfo(this, input);
        let output_info = Self::GetRegisterInfo(this, output);
        Self::RegisterTransfer(this, input_info, output_info);
    }

    // Prepares for |bytecode|.
    #[inline(always)]
    pub unsafe fn PrepareForBytecode_199_0(this: *mut Self) {
        if Bytecodes::IsJump(199)
            || Bytecodes::IsSwitch(199)
            || 199 == bytecode::kDebugger
            || 199 == bytecode::kSuspendGenerator
            || 199 == bytecode::kResumeGenerator
            || 199 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(0) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(0) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_68_3(this: *mut Self) {
        if Bytecodes::IsJump(68)
            || Bytecodes::IsSwitch(68)
            || 68 == bytecode::kDebugger
            || 68 == bytecode::kSuspendGenerator
            || 68 == bytecode::kResumeGenerator
            || 68 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_81_3(this: *mut Self) {
        if Bytecodes::IsJump(81)
            || Bytecodes::IsSwitch(81)
            || 81 == bytecode::kDebugger
            || 81 == bytecode::kSuspendGenerator
            || 81 == bytecode::kResumeGenerator
            || 81 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_80_3(this: *mut Self) {
        if Bytecodes::IsJump(80)
            || Bytecodes::IsSwitch(80)
            || 80 == bytecode::kDebugger
            || 80 == bytecode::kSuspendGenerator
            || 80 == bytecode::kResumeGenerator
            || 80 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_196_5(this: *mut Self) {
        if Bytecodes::IsJump(196)
            || Bytecodes::IsSwitch(196)
            || 196 == bytecode::kDebugger
            || 196 == bytecode::kSuspendGenerator
            || 196 == bytecode::kResumeGenerator
            || 196 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(5) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(5) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_76_3(this: *mut Self) {
        if Bytecodes::IsJump(76)
            || Bytecodes::IsSwitch(76)
            || 76 == bytecode::kDebugger
            || 76 == bytecode::kSuspendGenerator
            || 76 == bytecode::kResumeGenerator
            || 76 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_89_3(this: *mut Self) {
        if Bytecodes::IsJump(89)
            || Bytecodes::IsSwitch(89)
            || 89 == bytecode::kDebugger
            || 89 == bytecode::kSuspendGenerator
            || 89 == bytecode::kResumeGenerator
            || 89 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_96_3(this: *mut Self) {
        if Bytecodes::IsJump(96)
            || Bytecodes::IsSwitch(96)
            || 96 == bytecode::kDebugger
            || 96 == bytecode::kSuspendGenerator
            || 96 == bytecode::kResumeGenerator
            || 96 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_74_3(this: *mut Self) {
        if Bytecodes::IsJump(74)
            || Bytecodes::IsSwitch(74)
            || 74 == bytecode::kDebugger
            || 74 == bytecode::kSuspendGenerator
            || 74 == bytecode::kResumeGenerator
            || 74 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_87_3(this: *mut Self) {
        if Bytecodes::IsJump(87)
            || Bytecodes::IsSwitch(87)
            || 87 == bytecode::kDebugger
            || 87 == bytecode::kSuspendGenerator
            || 87 == bytecode::kResumeGenerator
            || 87 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_75_3(this: *mut Self) {
        if Bytecodes::IsJump(75)
            || Bytecodes::IsSwitch(75)
            || 75 == bytecode::kDebugger
            || 75 == bytecode::kSuspendGenerator
            || 75 == bytecode::kResumeGenerator
            || 75 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_88_3(this: *mut Self) {
        if Bytecodes::IsJump(88)
            || Bytecodes::IsSwitch(88)
            || 88 == bytecode::kDebugger
            || 88 == bytecode::kSuspendGenerator
            || 88 == bytecode::kResumeGenerator
            || 88 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_104_2(this: *mut Self) {
        if Bytecodes::IsJump(104)
            || Bytecodes::IsSwitch(104)
            || 104 == bytecode::kDebugger
            || 104 == bytecode::kSuspendGenerator
            || 104 == bytecode::kResumeGenerator
            || 104 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_116_2(this: *mut Self) {
        if Bytecodes::IsJump(116)
            || Bytecodes::IsSwitch(116)
            || 116 == bytecode::kDebugger
            || 116 == bytecode::kSuspendGenerator
            || 116 == bytecode::kResumeGenerator
            || 116 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_105_2(this: *mut Self) {
        if Bytecodes::IsJump(105)
            || Bytecodes::IsSwitch(105)
            || 105 == bytecode::kDebugger
            || 105 == bytecode::kSuspendGenerator
            || 105 == bytecode::kResumeGenerator
            || 105 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_106_2(this: *mut Self) {
        if Bytecodes::IsJump(106)
            || Bytecodes::IsSwitch(106)
            || 106 == bytecode::kDebugger
            || 106 == bytecode::kSuspendGenerator
            || 106 == bytecode::kResumeGenerator
            || 106 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_107_2(this: *mut Self) {
        if Bytecodes::IsJump(107)
            || Bytecodes::IsSwitch(107)
            || 107 == bytecode::kDebugger
            || 107 == bytecode::kSuspendGenerator
            || 107 == bytecode::kResumeGenerator
            || 107 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_108_2(this: *mut Self) {
        if Bytecodes::IsJump(108)
            || Bytecodes::IsSwitch(108)
            || 108 == bytecode::kDebugger
            || 108 == bytecode::kSuspendGenerator
            || 108 == bytecode::kResumeGenerator
            || 108 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_114_2(this: *mut Self) {
        if Bytecodes::IsJump(114)
            || Bytecodes::IsSwitch(114)
            || 114 == bytecode::kDebugger
            || 114 == bytecode::kSuspendGenerator
            || 114 == bytecode::kResumeGenerator
            || 114 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_115_4(this: *mut Self) {
        if Bytecodes::IsJump(115)
            || Bytecodes::IsSwitch(115)
            || 115 == bytecode::kDebugger
            || 115 == bytecode::kSuspendGenerator
            || 115 == bytecode::kResumeGenerator
            || 115 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(4) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(4) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_109_2(this: *mut Self) {
        if Bytecodes::IsJump(109)
            || Bytecodes::IsSwitch(109)
            || 109 == bytecode::kDebugger
            || 109 == bytecode::kSuspendGenerator
            || 109 == bytecode::kResumeGenerator
            || 109 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_110_2(this: *mut Self) {
        if Bytecodes::IsJump(110)
            || Bytecodes::IsSwitch(110)
            || 110 == bytecode::kDebugger
            || 110 == bytecode::kSuspendGenerator
            || 110 == bytecode::kResumeGenerator
            || 110 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_111_2(this: *mut Self) {
        if Bytecodes::IsJump(111)
            || Bytecodes::IsSwitch(111)
            || 111 == bytecode::kDebugger
            || 111 == bytecode::kSuspendGenerator
            || 111 == bytecode::kResumeGenerator
            || 111 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_112_2(this: *mut Self) {
        if Bytecodes::IsJump(112)
            || Bytecodes::IsSwitch(112)
            || 112 == bytecode::kDebugger
            || 112 == bytecode::kSuspendGenerator
            || 112 == bytecode::kResumeGenerator
            || 112 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_113_2(this: *mut Self) {
        if Bytecodes::IsJump(113)
            || Bytecodes::IsSwitch(113)
            || 113 == bytecode::kDebugger
            || 113 == bytecode::kSuspendGenerator
            || 113 == bytecode::kResumeGenerator
            || 113 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_141_2(this: *mut Self) {
        if Bytecodes::IsJump(141)
            || Bytecodes::IsSwitch(141)
            || 141 == bytecode::kDebugger
            || 141 == bytecode::kSuspendGenerator
            || 141 == bytecode::kResumeGenerator
            || 141 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_118_3(this: *mut Self) {
        if Bytecodes::IsJump(118)
            || Bytecodes::IsSwitch(118)
            || 118 == bytecode::kDebugger
            || 118 == bytecode::kSuspendGenerator
            || 118 == bytecode::kResumeGenerator
            || 118 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_120_3(this: *mut Self) {
        if Bytecodes::IsJump(120)
            || Bytecodes::IsSwitch(120)
            || 120 == bytecode::kDebugger
            || 120 == bytecode::kSuspendGenerator
            || 120 == bytecode::kResumeGenerator
            || 120 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_119_3(this: *mut Self) {
        if Bytecodes::IsJump(119)
            || Bytecodes::IsSwitch(119)
            || 119 == bytecode::kDebugger
            || 119 == bytecode::kSuspendGenerator
            || 119 == bytecode::kResumeGenerator
            || 119 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_137_3(this: *mut Self) {
        if Bytecodes::IsJump(137)
            || Bytecodes::IsSwitch(137)
            || 137 == bytecode::kDebugger
            || 137 == bytecode::kSuspendGenerator
            || 137 == bytecode::kResumeGenerator
            || 137 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_136_2(this: *mut Self) {
        if Bytecodes::IsJump(136)
            || Bytecodes::IsSwitch(136)
            || 136 == bytecode::kDebugger
            || 136 == bytecode::kSuspendGenerator
            || 136 == bytecode::kResumeGenerator
            || 136 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_144_2(this: *mut Self) {
        if Bytecodes::IsJump(144)
            || Bytecodes::IsSwitch(144)
            || 144 == bytecode::kDebugger
            || 144 == bytecode::kSuspendGenerator
            || 144 == bytecode::kResumeGenerator
            || 144 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_145_2(this: *mut Self) {
        if Bytecodes::IsJump(145)
            || Bytecodes::IsSwitch(145)
            || 145 == bytecode::kDebugger
            || 145 == bytecode::kSuspendGenerator
            || 145 == bytecode::kResumeGenerator
            || 145 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_143_2(this: *mut Self) {
        if Bytecodes::IsJump(143)
            || Bytecodes::IsSwitch(143)
            || 143 == bytecode::kDebugger
            || 143 == bytecode::kSuspendGenerator
            || 143 == bytecode::kResumeGenerator
            || 143 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_138_2(this: *mut Self) {
        if Bytecodes::IsJump(138)
            || Bytecodes::IsSwitch(138)
            || 138 == bytecode::kDebugger
            || 138 == bytecode::kSuspendGenerator
            || 138 == bytecode::kResumeGenerator
            || 138 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_140_2(this: *mut Self) {
        if Bytecodes::IsJump(140)
            || Bytecodes::IsSwitch(140)
            || 140 == bytecode::kDebugger
            || 140 == bytecode::kSuspendGenerator
            || 140 == bytecode::kResumeGenerator
            || 140 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_148_2(this: *mut Self) {
        if Bytecodes::IsJump(148)
            || Bytecodes::IsSwitch(148)
            || 148 == bytecode::kDebugger
            || 148 == bytecode::kSuspendGenerator
            || 148 == bytecode::kResumeGenerator
            || 148 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_146_2(this: *mut Self) {
        if Bytecodes::IsJump(146)
            || Bytecodes::IsSwitch(146)
            || 146 == bytecode::kDebugger
            || 146 == bytecode::kSuspendGenerator
            || 146 == bytecode::kResumeGenerator
            || 146 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_147_2(this: *mut Self) {
        if Bytecodes::IsJump(147)
            || Bytecodes::IsSwitch(147)
            || 147 == bytecode::kDebugger
            || 147 == bytecode::kSuspendGenerator
            || 147 == bytecode::kResumeGenerator
            || 147 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_150_2(this: *mut Self) {
        if Bytecodes::IsJump(150)
            || Bytecodes::IsSwitch(150)
            || 150 == bytecode::kDebugger
            || 150 == bytecode::kSuspendGenerator
            || 150 == bytecode::kResumeGenerator
            || 150 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_139_2(this: *mut Self) {
        if Bytecodes::IsJump(139)
            || Bytecodes::IsSwitch(139)
            || 139 == bytecode::kDebugger
            || 139 == bytecode::kSuspendGenerator
            || 139 == bytecode::kResumeGenerator
            || 139 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_135_2(this: *mut Self) {
        if Bytecodes::IsJump(135)
            || Bytecodes::IsSwitch(135)
            || 135 == bytecode::kDebugger
            || 135 == bytecode::kSuspendGenerator
            || 135 == bytecode::kResumeGenerator
            || 135 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_152_2(this: *mut Self) {
        if Bytecodes::IsJump(152)
            || Bytecodes::IsSwitch(152)
            || 152 == bytecode::kDebugger
            || 152 == bytecode::kSuspendGenerator
            || 152 == bytecode::kResumeGenerator
            || 152 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_151_2(this: *mut Self) {
        if Bytecodes::IsJump(151)
            || Bytecodes::IsSwitch(151)
            || 151 == bytecode::kDebugger
            || 151 == bytecode::kSuspendGenerator
            || 151 == bytecode::kResumeGenerator
            || 151 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_149_2(this: *mut Self) {
        if Bytecodes::IsJump(149)
            || Bytecodes::IsSwitch(149)
            || 149 == bytecode::kDebugger
            || 149 == bytecode::kSuspendGenerator
            || 149 == bytecode::kResumeGenerator
            || 149 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_197_4(this: *mut Self) {
        if Bytecodes::IsJump(197)
            || Bytecodes::IsSwitch(197)
            || 197 == bytecode::kDebugger
            || 197 == bytecode::kSuspendGenerator
            || 197 == bytecode::kResumeGenerator
            || 197 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(4) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(4) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_94_3(this: *mut Self) {
        if Bytecodes::IsJump(94)
            || Bytecodes::IsSwitch(94)
            || 94 == bytecode::kDebugger
            || 94 == bytecode::kSuspendGenerator
            || 94 == bytecode::kResumeGenerator
            || 94 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_63_5(this: *mut Self) {
        if Bytecodes::IsJump(63)
            || Bytecodes::IsSwitch(63)
            || 63 == bytecode::kDebugger
            || 63 == bytecode::kSuspendGenerator
            || 63 == bytecode::kResumeGenerator
            || 63 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(5) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(5) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_65_1(this: *mut Self) {
        if Bytecodes::IsJump(65)
            || Bytecodes::IsSwitch(65)
            || 65 == bytecode::kDebugger
            || 65 == bytecode::kSuspendGenerator
            || 65 == bytecode::kResumeGenerator
            || 65 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_60_5(this: *mut Self) {
        if Bytecodes::IsJump(60)
            || Bytecodes::IsSwitch(60)
            || 60 == bytecode::kDebugger
            || 60 == bytecode::kSuspendGenerator
            || 60 == bytecode::kResumeGenerator
            || 60 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(5) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(5) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_61_5(this: *mut Self) {
        if Bytecodes::IsJump(61)
            || Bytecodes::IsSwitch(61)
            || 61 == bytecode::kDebugger
            || 61 == bytecode::kSuspendGenerator
            || 61 == bytecode::kResumeGenerator
            || 61 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(5) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(5) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_101_3(this: *mut Self) {
        if Bytecodes::IsJump(101)
            || Bytecodes::IsSwitch(101)
            || 101 == bytecode::kDebugger
            || 101 == bytecode::kSuspendGenerator
            || 101 == bytecode::kResumeGenerator
            || 101 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_100_3(this: *mut Self) {
        if Bytecodes::IsJump(100)
            || Bytecodes::IsSwitch(100)
            || 100 == bytecode::kDebugger
            || 100 == bytecode::kSuspendGenerator
            || 100 == bytecode::kResumeGenerator
            || 100 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_71_3(this: *mut Self) {
        if Bytecodes::IsJump(71)
            || Bytecodes::IsSwitch(71)
            || 71 == bytecode::kDebugger
            || 71 == bytecode::kSuspendGenerator
            || 71 == bytecode::kResumeGenerator
            || 71 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_84_3(this: *mut Self) {
        if Bytecodes::IsJump(84)
            || Bytecodes::IsSwitch(84)
            || 84 == bytecode::kDebugger
            || 84 == bytecode::kSuspendGenerator
            || 84 == bytecode::kResumeGenerator
            || 84 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_73_3(this: *mut Self) {
        if Bytecodes::IsJump(73)
            || Bytecodes::IsSwitch(73)
            || 73 == bytecode::kDebugger
            || 73 == bytecode::kSuspendGenerator
            || 73 == bytecode::kResumeGenerator
            || 73 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_86_3(this: *mut Self) {
        if Bytecodes::IsJump(86)
            || Bytecodes::IsSwitch(86)
            || 86 == bytecode::kDebugger
            || 86 == bytecode::kSuspendGenerator
            || 86 == bytecode::kResumeGenerator
            || 86 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_103_0(this: *mut Self) {
        if Bytecodes::IsJump(103)
            || Bytecodes::IsSwitch(103)
            || 103 == bytecode::kDebugger
            || 103 == bytecode::kSuspendGenerator
            || 103 == bytecode::kResumeGenerator
            || 103 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(0) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(0) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_179_2(this: *mut Self) {
        if Bytecodes::IsJump(179)
            || Bytecodes::IsSwitch(179)
            || 179 == bytecode::kDebugger
            || 179 == bytecode::kSuspendGenerator
            || 179 == bytecode::kResumeGenerator
            || 179 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_181_2(this: *mut Self) {
        if Bytecodes::IsJump(181)
            || Bytecodes::IsSwitch(181)
            || 181 == bytecode::kDebugger
            || 181 == bytecode::kSuspendGenerator
            || 181 == bytecode::kResumeGenerator
            || 181 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_180_5(this: *mut Self) {
        if Bytecodes::IsJump(180)
            || Bytecodes::IsSwitch(180)
            || 180 == bytecode::kDebugger
            || 180 == bytecode::kSuspendGenerator
            || 180 == bytecode::kResumeGenerator
            || 180 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(5) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(5) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_182_0(this: *mut Self) {
        if Bytecodes::IsJump(182)
            || Bytecodes::IsSwitch(182)
            || 182 == bytecode::kDebugger
            || 182 == bytecode::kSuspendGenerator
            || 182 == bytecode::kResumeGenerator
            || 182 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(0) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(0) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_183_2(this: *mut Self) {
        if Bytecodes::IsJump(183)
            || Bytecodes::IsSwitch(183)
            || 183 == bytecode::kDebugger
            || 183 == bytecode::kSuspendGenerator
            || 183 == bytecode::kResumeGenerator
            || 183 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_55_3(this: *mut Self) {
        if Bytecodes::IsJump(55)
            || Bytecodes::IsSwitch(55)
            || 55 == bytecode::kDebugger
            || 55 == bytecode::kSuspendGenerator
            || 55 == bytecode::kResumeGenerator
            || 55 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_195_2(this: *mut Self) {
        if Bytecodes::IsJump(195)
            || Bytecodes::IsSwitch(195)
            || 195 == bytecode::kDebugger
            || 195 == bytecode::kSuspendGenerator
            || 195 == bytecode::kResumeGenerator
            || 195 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_54_3(this: *mut Self) {
        if Bytecodes::IsJump(54)
            || Bytecodes::IsSwitch(54)
            || 54 == bytecode::kDebugger
            || 54 == bytecode::kSuspendGenerator
            || 54 == bytecode::kResumeGenerator
            || 54 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_52_2(this: *mut Self) {
        if Bytecodes::IsJump(52)
            || Bytecodes::IsSwitch(52)
            || 52 == bytecode::kDebugger
            || 52 == bytecode::kSuspendGenerator
            || 52 == bytecode::kResumeGenerator
            || 52 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_53_3(this: *mut Self) {
        if Bytecodes::IsJump(53)
            || Bytecodes::IsSwitch(53)
            || 53 == bytecode::kDebugger
            || 53 == bytecode::kSuspendGenerator
            || 53 == bytecode::kResumeGenerator
            || 53 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_56_2(this: *mut Self) {
        if Bytecodes::IsJump(56)
            || Bytecodes::IsSwitch(56)
            || 56 == bytecode::kDebugger
            || 56 == bytecode::kSuspendGenerator
            || 56 == bytecode::kResumeGenerator
            || 56 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_102_1(this: *mut Self) {
        if Bytecodes::IsJump(102)
            || Bytecodes::IsSwitch(102)
            || 102 == bytecode::kDebugger
            || 102 == bytecode::kSuspendGenerator
            || 102 == bytecode::kResumeGenerator
            || 102 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_142_2(this: *mut Self) {
        if Bytecodes::IsJump(142)
            || Bytecodes::IsSwitch(142)
            || 142 == bytecode::kDebugger
            || 142 == bytecode::kSuspendGenerator
            || 142 == bytecode::kResumeGenerator
            || 142 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_93_3(this: *mut Self) {
        if Bytecodes::IsJump(93)
            || Bytecodes::IsSwitch(93)
            || 93 == bytecode::kDebugger
            || 93 == bytecode::kSuspendGenerator
            || 93 == bytecode::kResumeGenerator
            || 93 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_198_0(this: *mut Self) {
        if Bytecodes::IsJump(198)
            || Bytecodes::IsSwitch(198)
            || 198 == bytecode::kDebugger
            || 198 == bytecode::kSuspendGenerator
            || 198 == bytecode::kResumeGenerator
            || 198 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(0) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(0) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_117_2(this: *mut Self) {
        if Bytecodes::IsJump(117)
            || Bytecodes::IsSwitch(117)
            || 117 == bytecode::kDebugger
            || 117 == bytecode::kSuspendGenerator
            || 117 == bytecode::kResumeGenerator
            || 117 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_154_0(this: *mut Self) {
        if Bytecodes::IsJump(154)
            || Bytecodes::IsSwitch(154)
            || 154 == bytecode::kDebugger
            || 154 == bytecode::kSuspendGenerator
            || 154 == bytecode::kResumeGenerator
            || 154 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(0) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(0) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_170_1(this: *mut Self) {
        if Bytecodes::IsJump(170)
            || Bytecodes::IsSwitch(170)
            || 170 == bytecode::kDebugger
            || 170 == bytecode::kSuspendGenerator
            || 170 == bytecode::kResumeGenerator
            || 170 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_177_0(this: *mut Self) {
        if Bytecodes::IsJump(177)
            || Bytecodes::IsSwitch(177)
            || 177 == bytecode::kDebugger
            || 177 == bytecode::kSuspendGenerator
            || 177 == bytecode::kResumeGenerator
            || 177 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(0) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(0) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_176_1(this: *mut Self) {
        if Bytecodes::IsJump(176)
            || Bytecodes::IsSwitch(176)
            || 176 == bytecode::kDebugger
            || 176 == bytecode::kSuspendGenerator
            || 176 == bytecode::kResumeGenerator
            || 176 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_172_1(this: *mut Self) {
        if Bytecodes::IsJump(172)
            || Bytecodes::IsSwitch(172)
            || 172 == bytecode::kDebugger
            || 172 == bytecode::kSuspendGenerator
            || 172 == bytecode::kResumeGenerator
            || 172 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_174_1(this: *mut Self) {
        if Bytecodes::IsJump(174)
            || Bytecodes::IsSwitch(174)
            || 174 == bytecode::kDebugger
            || 174 == bytecode::kSuspendGenerator
            || 174 == bytecode::kResumeGenerator
            || 174 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_171_1(this: *mut Self) {
        if Bytecodes::IsJump(171)
            || Bytecodes::IsSwitch(171)
            || 171 == bytecode::kDebugger
            || 171 == bytecode::kSuspendGenerator
            || 171 == bytecode::kResumeGenerator
            || 171 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_168_1(this: *mut Self) {
        if Bytecodes::IsJump(168)
            || Bytecodes::IsSwitch(168)
            || 168 == bytecode::kDebugger
            || 168 == bytecode::kSuspendGenerator
            || 168 == bytecode::kResumeGenerator
            || 168 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_167_1(this: *mut Self) {
        if Bytecodes::IsJump(167)
            || Bytecodes::IsSwitch(167)
            || 167 == bytecode::kDebugger
            || 167 == bytecode::kSuspendGenerator
            || 167 == bytecode::kResumeGenerator
            || 167 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_169_1(this: *mut Self) {
        if Bytecodes::IsJump(169)
            || Bytecodes::IsSwitch(169)
            || 169 == bytecode::kDebugger
            || 169 == bytecode::kSuspendGenerator
            || 169 == bytecode::kResumeGenerator
            || 169 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_173_1(this: *mut Self) {
        if Bytecodes::IsJump(173)
            || Bytecodes::IsSwitch(173)
            || 173 == bytecode::kDebugger
            || 173 == bytecode::kSuspendGenerator
            || 173 == bytecode::kResumeGenerator
            || 173 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_175_1(this: *mut Self) {
        if Bytecodes::IsJump(175)
            || Bytecodes::IsSwitch(175)
            || 175 == bytecode::kDebugger
            || 175 == bytecode::kSuspendGenerator
            || 175 == bytecode::kResumeGenerator
            || 175 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_153_4(this: *mut Self) {
        if Bytecodes::IsJump(153)
            || Bytecodes::IsSwitch(153)
            || 153 == bytecode::kDebugger
            || 153 == bytecode::kSuspendGenerator
            || 153 == bytecode::kResumeGenerator
            || 153 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(4) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(4) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_20_2(this: *mut Self) {
        if Bytecodes::IsJump(20)
            || Bytecodes::IsSwitch(20)
            || 20 == bytecode::kDebugger
            || 20 == bytecode::kSuspendGenerator
            || 20 == bytecode::kResumeGenerator
            || 20 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_22_2(this: *mut Self) {
        if Bytecodes::IsJump(22)
            || Bytecodes::IsSwitch(22)
            || 22 == bytecode::kDebugger
            || 22 == bytecode::kSuspendGenerator
            || 22 == bytecode::kResumeGenerator
            || 22 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_21_2(this: *mut Self) {
        if Bytecodes::IsJump(21)
            || Bytecodes::IsSwitch(21)
            || 21 == bytecode::kDebugger
            || 21 == bytecode::kSuspendGenerator
            || 21 == bytecode::kResumeGenerator
            || 21 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_25_2(this: *mut Self) {
        if Bytecodes::IsJump(25)
            || Bytecodes::IsSwitch(25)
            || 25 == bytecode::kDebugger
            || 25 == bytecode::kSuspendGenerator
            || 25 == bytecode::kResumeGenerator
            || 25 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_24_2(this: *mut Self) {
        if Bytecodes::IsJump(24)
            || Bytecodes::IsSwitch(24)
            || 24 == bytecode::kDebugger
            || 24 == bytecode::kSuspendGenerator
            || 24 == bytecode::kResumeGenerator
            || 24 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_19_2(this: *mut Self) {
        if Bytecodes::IsJump(19)
            || Bytecodes::IsSwitch(19)
            || 19 == bytecode::kDebugger
            || 19 == bytecode::kSuspendGenerator
            || 19 == bytecode::kResumeGenerator
            || 19 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_36_2(this: *mut Self) {
        if Bytecodes::IsJump(36)
            || Bytecodes::IsSwitch(36)
            || 36 == bytecode::kDebugger
            || 36 == bytecode::kSuspendGenerator
            || 36 == bytecode::kResumeGenerator
            || 36 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_37_2(this: *mut Self) {
        if Bytecodes::IsJump(37)
            || Bytecodes::IsSwitch(37)
            || 37 == bytecode::kDebugger
            || 37 == bytecode::kSuspendGenerator
            || 37 == bytecode::kResumeGenerator
            || 37 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_23_2(this: *mut Self) {
        if Bytecodes::IsJump(23)
            || Bytecodes::IsSwitch(23)
            || 23 == bytecode::kDebugger
            || 23 == bytecode::kSuspendGenerator
            || 23 == bytecode::kResumeGenerator
            || 23 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_26_2(this: *mut Self) {
        if Bytecodes::IsJump(26)
            || Bytecodes::IsSwitch(26)
            || 26 == bytecode::kDebugger
            || 26 == bytecode::kSuspendGenerator
            || 26 == bytecode::kResumeGenerator
            || 26 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_45_2(this: *mut Self) {
        if Bytecodes::IsJump(45)
            || Bytecodes::IsSwitch(45)
            || 45 == bytecode::kDebugger
            || 45 == bytecode::kSuspendGenerator
            || 45 == bytecode::kResumeGenerator
            || 45 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_49_2(this: *mut Self) {
        if Bytecodes::IsJump(49)
            || Bytecodes::IsSwitch(49)
            || 49 == bytecode::kDebugger
            || 49 == bytecode::kSuspendGenerator
            || 49 == bytecode::kResumeGenerator
            || 49 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_44_2(this: *mut Self) {
        if Bytecodes::IsJump(44)
            || Bytecodes::IsSwitch(44)
            || 44 == bytecode::kDebugger
            || 44 == bytecode::kSuspendGenerator
            || 44 == bytecode::kResumeGenerator
            || 44 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_48_2(this: *mut Self) {
        if Bytecodes::IsJump(48)
            || Bytecodes::IsSwitch(48)
            || 48 == bytecode::kDebugger
            || 48 == bytecode::kSuspendGenerator
            || 48 == bytecode::kResumeGenerator
            || 48 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_46_2(this: *mut Self) {
        if Bytecodes::IsJump(46)
            || Bytecodes::IsSwitch(46)
            || 46 == bytecode::kDebugger
            || 46 == bytecode::kSuspendGenerator
            || 46 == bytecode::kResumeGenerator
            || 46 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_50_2(this: *mut Self) {
        if Bytecodes::IsJump(50)
            || Bytecodes::IsSwitch(50)
            || 50 == bytecode::kDebugger
            || 50 == bytecode::kSuspendGenerator
            || 50 == bytecode::kResumeGenerator
            || 50 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_43_2(this: *mut Self) {
        if Bytecodes::IsJump(43)
            || Bytecodes::IsSwitch(43)
            || 43 == bytecode::kDebugger
            || 43 == bytecode::kSuspendGenerator
            || 43 == bytecode::kResumeGenerator
            || 43 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_47_2(this: *mut Self) {
        if Bytecodes::IsJump(47)
            || Bytecodes::IsSwitch(47)
            || 47 == bytecode::kDebugger
            || 47 == bytecode::kSuspendGenerator
            || 47 == bytecode::kResumeGenerator
            || 47 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_57_2(this: *mut Self) {
        if Bytecodes::IsJump(57)
            || Bytecodes::IsSwitch(57)
            || 57 == bytecode::kDebugger
            || 57 == bytecode::kSuspendGenerator
            || 57 == bytecode::kResumeGenerator
            || 57 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_15_2(this: *mut Self) {
        if Bytecodes::IsJump(15)
            || Bytecodes::IsSwitch(15)
            || 15 == bytecode::kDebugger
            || 15 == bytecode::kSuspendGenerator
            || 15 == bytecode::kResumeGenerator
            || 15 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_13_2(this: *mut Self) {
        if Bytecodes::IsJump(13)
            || Bytecodes::IsSwitch(13)
            || 13 == bytecode::kDebugger
            || 13 == bytecode::kSuspendGenerator
            || 13 == bytecode::kResumeGenerator
            || 13 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_17_2(this: *mut Self) {
        if Bytecodes::IsJump(17)
            || Bytecodes::IsSwitch(17)
            || 17 == bytecode::kDebugger
            || 17 == bytecode::kSuspendGenerator
            || 17 == bytecode::kResumeGenerator
            || 17 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_16_2(this: *mut Self) {
        if Bytecodes::IsJump(16)
            || Bytecodes::IsSwitch(16)
            || 16 == bytecode::kDebugger
            || 16 == bytecode::kSuspendGenerator
            || 16 == bytecode::kResumeGenerator
            || 16 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_18_2(this: *mut Self) {
        if Bytecodes::IsJump(18)
            || Bytecodes::IsSwitch(18)
            || 18 == bytecode::kDebugger
            || 18 == bytecode::kSuspendGenerator
            || 18 == bytecode::kResumeGenerator
            || 18 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_14_2(this: *mut Self) {
        if Bytecodes::IsJump(14)
            || Bytecodes::IsSwitch(14)
            || 14 == bytecode::kDebugger
            || 14 == bytecode::kSuspendGenerator
            || 14 == bytecode::kResumeGenerator
            || 14 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_12_2(this: *mut Self) {
        if Bytecodes::IsJump(12)
            || Bytecodes::IsSwitch(12)
            || 12 == bytecode::kDebugger
            || 12 == bytecode::kSuspendGenerator
            || 12 == bytecode::kResumeGenerator
            || 12 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_11_2(this: *mut Self) {
        if Bytecodes::IsJump(11)
            || Bytecodes::IsSwitch(11)
            || 11 == bytecode::kDebugger
            || 11 == bytecode::kSuspendGenerator
            || 11 == bytecode::kResumeGenerator
            || 11 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_98_3(this: *mut Self) {
        if Bytecodes::IsJump(98)
            || Bytecodes::IsSwitch(98)
            || 98 == bytecode::kDebugger
            || 98 == bytecode::kSuspendGenerator
            || 98 == bytecode::kResumeGenerator
            || 98 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_72_3(this: *mut Self) {
        if Bytecodes::IsJump(72)
            || Bytecodes::IsSwitch(72)
            || 72 == bytecode::kDebugger
            || 72 == bytecode::kSuspendGenerator
            || 72 == bytecode::kResumeGenerator
            || 72 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_85_3(this: *mut Self) {
        if Bytecodes::IsJump(85)
            || Bytecodes::IsSwitch(85)
            || 85 == bytecode::kDebugger
            || 85 == bytecode::kSuspendGenerator
            || 85 == bytecode::kResumeGenerator
            || 85 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_28_0(this: *mut Self) {
        if Bytecodes::IsJump(28)
            || Bytecodes::IsSwitch(28)
            || 28 == bytecode::kDebugger
            || 28 == bytecode::kSuspendGenerator
            || 28 == bytecode::kResumeGenerator
            || 28 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(0) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(0) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_70_3(this: *mut Self) {
        if Bytecodes::IsJump(70)
            || Bytecodes::IsSwitch(70)
            || 70 == bytecode::kDebugger
            || 70 == bytecode::kSuspendGenerator
            || 70 == bytecode::kResumeGenerator
            || 70 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_83_3(this: *mut Self) {
        if Bytecodes::IsJump(83)
            || Bytecodes::IsSwitch(83)
            || 83 == bytecode::kDebugger
            || 83 == bytecode::kSuspendGenerator
            || 83 == bytecode::kResumeGenerator
            || 83 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_95_3(this: *mut Self) {
        if Bytecodes::IsJump(95)
            || Bytecodes::IsSwitch(95)
            || 95 == bytecode::kDebugger
            || 95 == bytecode::kSuspendGenerator
            || 95 == bytecode::kResumeGenerator
            || 95 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_30_0(this: *mut Self) {
        if Bytecodes::IsJump(30)
            || Bytecodes::IsSwitch(30)
            || 30 == bytecode::kDebugger
            || 30 == bytecode::kSuspendGenerator
            || 30 == bytecode::kResumeGenerator
            || 30 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(0) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(0) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_29_1(this: *mut Self) {
        if Bytecodes::IsJump(29)
            || Bytecodes::IsSwitch(29)
            || 29 == bytecode::kDebugger
            || 29 == bytecode::kSuspendGenerator
            || 29 == bytecode::kResumeGenerator
            || 29 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_186_1(this: *mut Self) {
        if Bytecodes::IsJump(186)
            || Bytecodes::IsSwitch(186)
            || 186 == bytecode::kDebugger
            || 186 == bytecode::kSuspendGenerator
            || 186 == bytecode::kResumeGenerator
            || 186 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_194_2(this: *mut Self) {
        if Bytecodes::IsJump(194)
            || Bytecodes::IsSwitch(194)
            || 194 == bytecode::kDebugger
            || 194 == bytecode::kSuspendGenerator
            || 194 == bytecode::kResumeGenerator
            || 194 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(2) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(2) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_187_1(this: *mut Self) {
        if Bytecodes::IsJump(187)
            || Bytecodes::IsSwitch(187)
            || 187 == bytecode::kDebugger
            || 187 == bytecode::kSuspendGenerator
            || 187 == bytecode::kResumeGenerator
            || 187 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_62_5(this: *mut Self) {
        if Bytecodes::IsJump(62)
            || Bytecodes::IsSwitch(62)
            || 62 == bytecode::kDebugger
            || 62 == bytecode::kSuspendGenerator
            || 62 == bytecode::kResumeGenerator
            || 62 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(5) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(5) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_59_5(this: *mut Self) {
        if Bytecodes::IsJump(59)
            || Bytecodes::IsSwitch(59)
            || 59 == bytecode::kDebugger
            || 59 == bytecode::kSuspendGenerator
            || 59 == bytecode::kResumeGenerator
            || 59 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(5) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(5) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_184_3(this: *mut Self) {
        if Bytecodes::IsJump(184)
            || Bytecodes::IsSwitch(184)
            || 184 == bytecode::kDebugger
            || 184 == bytecode::kSuspendGenerator
            || 184 == bytecode::kResumeGenerator
            || 184 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_67_5(this: *mut Self) {
        if Bytecodes::IsJump(67)
            || Bytecodes::IsSwitch(67)
            || 67 == bytecode::kDebugger
            || 67 == bytecode::kSuspendGenerator
            || 67 == bytecode::kResumeGenerator
            || 67 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(5) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(5) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_66_5(this: *mut Self) {
        if Bytecodes::IsJump(66)
            || Bytecodes::IsSwitch(66)
            || 66 == bytecode::kDebugger
            || 66 == bytecode::kSuspendGenerator
            || 66 == bytecode::kResumeGenerator
            || 66 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(5) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(5) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_77_3(this: *mut Self) {
        if Bytecodes::IsJump(77)
            || Bytecodes::IsSwitch(77)
            || 77 == bytecode::kDebugger
            || 77 == bytecode::kSuspendGenerator
            || 77 == bytecode::kResumeGenerator
            || 77 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_90_3(this: *mut Self) {
        if Bytecodes::IsJump(90)
            || Bytecodes::IsSwitch(90)
            || 90 == bytecode::kDebugger
            || 90 == bytecode::kSuspendGenerator
            || 90 == bytecode::kResumeGenerator
            || 90 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_78_3(this: *mut Self) {
        if Bytecodes::IsJump(78)
            || Bytecodes::IsSwitch(78)
            || 78 == bytecode::kDebugger
            || 78 == bytecode::kSuspendGenerator
            || 78 == bytecode::kResumeGenerator
            || 78 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_79_3(this: *mut Self) {
        if Bytecodes::IsJump(79)
            || Bytecodes::IsSwitch(79)
            || 79 == bytecode::kDebugger
            || 79 == bytecode::kSuspendGenerator
            || 79 == bytecode::kResumeGenerator
            || 79 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_92_3(this: *mut Self) {
        if Bytecodes::IsJump(92)
            || Bytecodes::IsSwitch(92)
            || 92 == bytecode::kDebugger
            || 92 == bytecode::kSuspendGenerator
            || 92 == bytecode::kResumeGenerator
            || 92 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_91_3(this: *mut Self) {
        if Bytecodes::IsJump(91)
            || Bytecodes::IsSwitch(91)
            || 91 == bytecode::kDebugger
            || 91 == bytecode::kSuspendGenerator
            || 91 == bytecode::kResumeGenerator
            || 91 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_41_1(this: *mut Self) {
        if Bytecodes::IsJump(41)
            || Bytecodes::IsSwitch(41)
            || 41 == bytecode::kDebugger
            || 41 == bytecode::kSuspendGenerator
            || 41 == bytecode::kResumeGenerator
            || 41 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_39_1(this: *mut Self) {
        if Bytecodes::IsJump(39)
            || Bytecodes::IsSwitch(39)
            || 39 == bytecode::kDebugger
            || 39 == bytecode::kSuspendGenerator
            || 39 == bytecode::kResumeGenerator
            || 39 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_42_1(this: *mut Self) {
        if Bytecodes::IsJump(42)
            || Bytecodes::IsSwitch(42)
            || 42 == bytecode::kDebugger
            || 42 == bytecode::kSuspendGenerator
            || 42 == bytecode::kResumeGenerator
            || 42 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_40_1(this: *mut Self) {
        if Bytecodes::IsJump(40)
            || Bytecodes::IsSwitch(40)
            || 40 == bytecode::kDebugger
            || 40 == bytecode::kSuspendGenerator
            || 40 == bytecode::kResumeGenerator
            || 40 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_38_5(this: *mut Self) {
        if Bytecodes::IsJump(38)
            || Bytecodes::IsSwitch(38)
            || 38 == bytecode::kDebugger
            || 38 == bytecode::kSuspendGenerator
            || 38 == bytecode::kResumeGenerator
            || 38 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(5) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(5) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_64_5(this: *mut Self) {
        if Bytecodes::IsJump(64)
            || Bytecodes::IsSwitch(64)
            || 64 == bytecode::kDebugger
            || 64 == bytecode::kSuspendGenerator
            || 64 == bytecode::kResumeGenerator
            || 64 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(5) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(5) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_51_3(this: *mut Self) {
        if Bytecodes::IsJump(51)
            || Bytecodes::IsSwitch(51)
            || 51 == bytecode::kDebugger
            || 51 == bytecode::kSuspendGenerator
            || 51 == bytecode::kResumeGenerator
            || 51 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_58_1(this: *mut Self) {
        if Bytecodes::IsJump(58)
            || Bytecodes::IsSwitch(58)
            || 58 == bytecode::kDebugger
            || 58 == bytecode::kSuspendGenerator
            || 58 == bytecode::kResumeGenerator
            || 58 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_69_3(this: *mut Self) {
        if Bytecodes::IsJump(69)
            || Bytecodes::IsSwitch(69)
            || 69 == bytecode::kDebugger
            || 69 == bytecode::kSuspendGenerator
            || 69 == bytecode::kResumeGenerator
            || 69 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_82_3(this: *mut Self) {
        if Bytecodes::IsJump(82)
            || Bytecodes::IsSwitch(82)
            || 82 == bytecode::kDebugger
            || 82 == bytecode::kSuspendGenerator
            || 82 == bytecode::kResumeGenerator
            || 82 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_193_1(this: *mut Self) {
        if Bytecodes::IsJump(193)
            || Bytecodes::IsSwitch(193)
            || 193 == bytecode::kDebugger
            || 193 == bytecode::kSuspendGenerator
            || 193 == bytecode::kResumeGenerator
            || 193 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_192_0(this: *mut Self) {
        if Bytecodes::IsJump(192)
            || Bytecodes::IsSwitch(192)
            || 192 == bytecode::kDebugger
            || 192 == bytecode::kSuspendGenerator
            || 192 == bytecode::kResumeGenerator
            || 192 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(0) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(0) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_178_1(this: *mut Self) {
        if Bytecodes::IsJump(178)
            || Bytecodes::IsSwitch(178)
            || 178 == bytecode::kDebugger
            || 178 == bytecode::kSuspendGenerator
            || 178 == bytecode::kResumeGenerator
            || 178 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_121_3(this: *mut Self) {
        if Bytecodes::IsJump(121)
            || Bytecodes::IsSwitch(121)
            || 121 == bytecode::kDebugger
            || 121 == bytecode::kSuspendGenerator
            || 121 == bytecode::kResumeGenerator
            || 121 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_122_3(this: *mut Self) {
        if Bytecodes::IsJump(122)
            || Bytecodes::IsSwitch(122)
            || 122 == bytecode::kDebugger
            || 122 == bytecode::kSuspendGenerator
            || 122 == bytecode::kResumeGenerator
            || 122 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_124_3(this: *mut Self) {
        if Bytecodes::IsJump(124)
            || Bytecodes::IsSwitch(124)
            || 124 == bytecode::kDebugger
            || 124 == bytecode::kSuspendGenerator
            || 124 == bytecode::kResumeGenerator
            || 124 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_126_3(this: *mut Self) {
        if Bytecodes::IsJump(126)
            || Bytecodes::IsSwitch(126)
            || 126 == bytecode::kDebugger
            || 126 == bytecode::kSuspendGenerator
            || 126 == bytecode::kResumeGenerator
            || 126 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_128_3(this: *mut Self) {
        if Bytecodes::IsJump(128)
            || Bytecodes::IsSwitch(128)
            || 128 == bytecode::kDebugger
            || 128 == bytecode::kSuspendGenerator
            || 128 == bytecode::kResumeGenerator
            || 128 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_127_3(this: *mut Self) {
        if Bytecodes::IsJump(127)
            || Bytecodes::IsSwitch(127)
            || 127 == bytecode::kDebugger
            || 127 == bytecode::kSuspendGenerator
            || 127 == bytecode::kResumeGenerator
            || 127 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_123_3(this: *mut Self) {
        if Bytecodes::IsJump(123)
            || Bytecodes::IsSwitch(123)
            || 123 == bytecode::kDebugger
            || 123 == bytecode::kSuspendGenerator
            || 123 == bytecode::kResumeGenerator
            || 123 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_125_3(this: *mut Self) {
        if Bytecodes::IsJump(125)
            || Bytecodes::IsSwitch(125)
            || 125 == bytecode::kDebugger
            || 125 == bytecode::kSuspendGenerator
            || 125 == bytecode::kResumeGenerator
            || 125 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_33_3(this: *mut Self) {
        if Bytecodes::IsJump(33)
            || Bytecodes::IsSwitch(33)
            || 33 == bytecode::kDebugger
            || 33 == bytecode::kSuspendGenerator
            || 33 == bytecode::kResumeGenerator
            || 33 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_31_3(this: *mut Self) {
        if Bytecodes::IsJump(31)
            || Bytecodes::IsSwitch(31)
            || 31 == bytecode::kDebugger
            || 31 == bytecode::kSuspendGenerator
            || 31 == bytecode::kResumeGenerator
            || 31 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_35_3(this: *mut Self) {
        if Bytecodes::IsJump(35)
            || Bytecodes::IsSwitch(35)
            || 35 == bytecode::kDebugger
            || 35 == bytecode::kSuspendGenerator
            || 35 == bytecode::kResumeGenerator
            || 35 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_34_3(this: *mut Self) {
        if Bytecodes::IsJump(34)
            || Bytecodes::IsSwitch(34)
            || 34 == bytecode::kDebugger
            || 34 == bytecode::kSuspendGenerator
            || 34 == bytecode::kResumeGenerator
            || 34 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_32_3(this: *mut Self) {
        if Bytecodes::IsJump(32)
            || Bytecodes::IsSwitch(32)
            || 32 == bytecode::kDebugger
            || 32 == bytecode::kSuspendGenerator
            || 32 == bytecode::kResumeGenerator
            || 32 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_185_1(this: *mut Self) {
        if Bytecodes::IsJump(185)
            || Bytecodes::IsSwitch(185)
            || 185 == bytecode::kDebugger
            || 185 == bytecode::kSuspendGenerator
            || 185 == bytecode::kResumeGenerator
            || 185 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_191_0(this: *mut Self) {
        if Bytecodes::IsJump(191)
            || Bytecodes::IsSwitch(191)
            || 191 == bytecode::kDebugger
            || 191 == bytecode::kSuspendGenerator
            || 191 == bytecode::kResumeGenerator
            || 191 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(0) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(0) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_188_1(this: *mut Self) {
        if Bytecodes::IsJump(188)
            || Bytecodes::IsSwitch(188)
            || 188 == bytecode::kDebugger
            || 188 == bytecode::kSuspendGenerator
            || 188 == bytecode::kResumeGenerator
            || 188 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_190_1(this: *mut Self) {
        if Bytecodes::IsJump(190)
            || Bytecodes::IsSwitch(190)
            || 190 == bytecode::kDebugger
            || 190 == bytecode::kSuspendGenerator
            || 190 == bytecode::kResumeGenerator
            || 190 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_189_1(this: *mut Self) {
        if Bytecodes::IsJump(189)
            || Bytecodes::IsSwitch(189)
            || 189 == bytecode::kDebugger
            || 189 == bytecode::kSuspendGenerator
            || 189 == bytecode::kResumeGenerator
            || 189 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_134_3(this: *mut Self) {
        if Bytecodes::IsJump(134)
            || Bytecodes::IsSwitch(134)
            || 134 == bytecode::kDebugger
            || 134 == bytecode::kSuspendGenerator
            || 134 == bytecode::kResumeGenerator
            || 134 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_97_3(this: *mut Self) {
        if Bytecodes::IsJump(97)
            || Bytecodes::IsSwitch(97)
            || 97 == bytecode::kDebugger
            || 97 == bytecode::kSuspendGenerator
            || 97 == bytecode::kResumeGenerator
            || 97 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_129_3(this: *mut Self) {
        if Bytecodes::IsJump(129)
            || Bytecodes::IsSwitch(129)
            || 129 == bytecode::kDebugger
            || 129 == bytecode::kSuspendGenerator
            || 129 == bytecode::kResumeGenerator
            || 129 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_130_3(this: *mut Self) {
        if Bytecodes::IsJump(130)
            || Bytecodes::IsSwitch(130)
            || 130 == bytecode::kDebugger
            || 130 == bytecode::kSuspendGenerator
            || 130 == bytecode::kResumeGenerator
            || 130 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_131_3(this: *mut Self) {
        if Bytecodes::IsJump(131)
            || Bytecodes::IsSwitch(131)
            || 131 == bytecode::kDebugger
            || 131 == bytecode::kSuspendGenerator
            || 131 == bytecode::kResumeGenerator
            || 131 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_132_1(this: *mut Self) {
        if Bytecodes::IsJump(132)
            || Bytecodes::IsSwitch(132)
            || 132 == bytecode::kDebugger
            || 132 == bytecode::kSuspendGenerator
            || 132 == bytecode::kResumeGenerator
            || 132 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(1) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(1) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_133_3(this: *mut Self) {
        if Bytecodes::IsJump(133)
            || Bytecodes::IsSwitch(133)
            || 133 == bytecode::kDebugger
            || 133 == bytecode::kSuspendGenerator
            || 133 == bytecode::kResumeGenerator
            || 133 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    #[inline(always)]
    pub unsafe fn PrepareForBytecode_99_3(this: *mut Self) {
        if Bytecodes::IsJump(99)
            || Bytecodes::IsSwitch(99)
            || 99 == bytecode::kDebugger
            || 99 == bytecode::kSuspendGenerator
            || 99 == bytecode::kResumeGenerator
            || 99 == bytecode::kForOfNext
        {
            // All state must be flushed before emitting
            // - a jump bytecode (as the register equivalents at the jump target
            //   aren't known)
            // - a switch bytecode (as the register equivalents at the switch targets
            //   aren't known)
            // - a call to the debugger (as it can manipulate locals and parameters),
            // - a generator suspend (as this involves saving all registers).
            // - a generator register restore.
            // - forof optimization bytecode to make sure `done` register is
            // initialized in every loop
            Self::Flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::ReadsAccumulator(3) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(3) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    // Get the variable that might be in the accumulator. This is a variable value
    // that is preserved across flushes.
    #[inline]
    pub unsafe fn GetPotentialVariableInAccumulator(this: *mut Self) -> *mut Variable {
        Self::GetPotentialVariableInRegister(this, (*this).accumulator_)
    }

    #[inline]
    pub unsafe fn maxiumum_register_index(this: *const Self) -> i32 { (*this).max_register_index_ }

    // Methods for finding and creating metadata for each register.
    #[inline]
    pub unsafe fn GetRegisterInfo(this: *mut Self, reg: Register) -> *mut BytecodeRegisterOptimizer_RegisterInfo {
        let index = Self::GetRegisterInfoTableIndex(this, reg);
        *ZoneVector_RegisterInfo_ptr::op_index(&raw mut (*this).register_info_table_, index)
    }

    #[inline]
    pub unsafe fn GetOrCreateRegisterInfo(
        this: *mut Self,
        reg: Register,
    ) -> *mut BytecodeRegisterOptimizer_RegisterInfo {
        let index = Self::GetRegisterInfoTableIndex(this, reg);
        if index < ZoneVector_RegisterInfo_ptr::size(&raw const (*this).register_info_table_) {
            *ZoneVector_RegisterInfo_ptr::op_index(&raw mut (*this).register_info_table_, index)
        } else {
            Self::NewRegisterInfo(this, reg)
        }
    }

    #[inline]
    pub unsafe fn NewRegisterInfo(this: *mut Self, reg: Register) -> *mut BytecodeRegisterOptimizer_RegisterInfo {
        let index = Self::GetRegisterInfoTableIndex(this, reg);
        Self::GrowRegisterMap(this, reg);
        *ZoneVector_RegisterInfo_ptr::op_index(&raw mut (*this).register_info_table_, index)
    }

    #[inline]
    pub unsafe fn RegisterIsTemporary(this: *const Self, reg: Register) -> bool { reg.op_ge((*this).temporary_base_) }

    #[inline]
    pub unsafe fn RegisterIsObservable(this: *const Self, reg: Register) -> bool {
        reg.op_ne((*this).accumulator_) && !Self::RegisterIsTemporary(this, reg)
    }

    #[inline]
    pub unsafe fn GetRegisterInfoTableIndex(this: *const Self, reg: Register) -> usize {
        reg.index().wrapping_add((*this).register_info_table_offset_) as usize
    }

    #[inline]
    pub unsafe fn RegisterFromRegisterInfoTableIndex(this: *const Self, index: usize) -> Register {
        Register::new((index as i32).wrapping_sub((*this).register_info_table_offset_))
    }

    #[inline]
    pub unsafe fn NextEquivalenceId(this: *mut Self) -> u32 {
        (*this).equivalence_id_ = (*this).equivalence_id_.wrapping_add(1);
        let _cmp = CmpNEImpl_u32_u32((*this).equivalence_id_, *BytecodeRegisterOptimizer_kInvalidEquivalenceId.p());
        rt::check!(_cmp, V8_Fatal, c"equivalence_id_ != kInvalidEquivalenceId");
        (*this).equivalence_id_
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }
}
