// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-register-optimizer.cc, src/interpreter/bytecode-register-optimizer.h

use crate::lib::deque::{__Cr_deque_ed089, __Cr_op_eq_T_T_4611b, __deque_iterator_RegisterInfo_ptr_a931};
use crate::src::ast::variables::Variable;
use crate::src::base::logging::{V8_Fatal, base_CmpNEImpl_T_T_425_f95b9};
use crate::src::common::globals::kMaxUInt32;
use crate::src::interpreter::bytecode_generator::{BytecodeGenerator, BytecodeGenerator_TypeHint};
use crate::src::interpreter::bytecode_operands::BytecodeOperands;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_allocator::{BytecodeRegisterAllocator, BytecodeRegisterAllocator_Observer};
use crate::src::interpreter::bytecodes::{Bytecodes, bytecode};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneDeque, ZoneVector};

pub static BytecodeRegisterOptimizer_kInvalidEquivalenceId: rt::Const<u32> = rt::Const::new(kMaxUInt32);

/// kDefinitelyHasVariable means that the variable is definitely in the register.
/// kMightHaveVariable means that the variable might be in the register.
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

/// A class for tracking the state of a register. This class tracks
/// which equivalence set a register is a member of and also whether a
/// register is materialized in the bytecode stream.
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
    /// Equivalence set pointers.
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

    /// Indicates if a register should be processed when calling Flush().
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
    /// Maintain the map between Variable and Register.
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

    /// Get the variable that might be in the reg. This is a variable value that
    /// is preserved across flushes.
    pub unsafe fn GetPotentialVariableInRegister(this: *mut Self, reg: Register) -> *mut Variable {
        let info = Self::GetRegisterInfo(this, reg);
        BytecodeRegisterOptimizer_RegisterInfo::variable_hint(info).variable
    }

    /// Return true if the var is in the reg.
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

    /// Get a member of the register's equivalence set that is allocated.
    /// Returns itself if allocated, and nullptr if there is no unallocated
    /// equivalent register.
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

    /// Get a member of this register's equivalence set that is
    /// materialized. The materialized equivalent will be this register
    /// if it is materialized. Returns nullptr if no materialized
    /// equivalent exists.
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

    /// Get a member of this register's equivalence set that is
    /// materialized and not register |reg|. The materialized equivalent
    /// will be this register if it is materialized. Returns nullptr if
    /// no materialized equivalent exists.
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

    /// Get a member of this register's equivalence set that is intended
    /// to be materialized in place of this register (which is currently
    /// materialized). The best candidate is deemed to be the register
    /// with the lowest index as this permits temporary registers to be
    /// removed from the bytecode stream. Returns nullptr if no candidate
    /// exists.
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

    /// Marks all temporary registers of the equivalence set as unmaterialized.
    pub unsafe fn MarkTemporariesAsUnmaterialized(this: *mut Self, temporary_base: Register) {
        let mut visitor = (*this).next_;
        while visitor != this {
            if Self::register_value(visitor).op_ge(temporary_base) {
                Self::set_materialized(visitor, false);
            }
            visitor = (*visitor).next_;
        }
    }

    /// Get an equivalent register. Returns this if none exists.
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
        (*this).register_info_table_ = ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::new(zone);
        (*this).registers_needing_flushed_ =
            ZoneDeque::<*mut BytecodeRegisterOptimizer_RegisterInfo>::new_Zone_ptr(zone);
        (*this).equivalence_id_ = 0;
        (*this).bytecode_writer_ = bytecode_writer;
        (*this).flush_required_ = false;
        (*this).zone_ = zone;
        BytecodeRegisterAllocator::set_observer(register_allocator, this as *mut BytecodeRegisterAllocator_Observer);
        // Calculate offset so register index values can be mapped into
        // a vector of register metadata.
        // There is at least one parameter, which is the JS receiver.
        let first_slot_index = parameter_count.wrapping_sub(1);
        (*this).register_info_table_offset_ = Register::FromParameterIndex(first_slot_index).index().wrapping_neg();
        // Initialize register map for parameters, locals, and the
        // accumulator.
        ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::internal_resize_usize_c82b9(
            &raw mut (*this).register_info_table_,
            ((*this).register_info_table_offset_ as usize).wrapping_add((*this).temporary_base_.index() as usize),
        );
        let mut i: usize = 0;
        while i < ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::size(
            &raw const (*this).register_info_table_,
        ) {
            *ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::op_index(
                &raw mut (*this).register_info_table_,
                i,
            ) = Zone::New_RegisterInfo(
                zone,
                Self::RegisterFromRegisterInfoTableIndex(this, i),
                Self::NextEquivalenceId(this),
                true,
                true,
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
            __Cr_deque_ed089::<*mut BytecodeRegisterOptimizer_RegisterInfo>::__Cr_push_back_T_5aedd::<64>(
                &raw mut (*this).registers_needing_flushed_.base,
                &raw const reg,
            );
        }
    }

    pub unsafe fn EnsureAllRegistersAreFlushed(this: *const Self) -> bool {
        for reg_info in rt::values(
            ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::begin_const(
                &raw const (*this).register_info_table_,
            ),
            ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::end_const(
                &raw const (*this).register_info_table_,
            ),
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

    /// Materialize all live registers and flush equivalence sets.
    pub unsafe fn Flush(this: *mut Self) {
        if !(*this).flush_required_ {
            return;
        }
        // Materialize all live registers and break equivalences.
        let mut begin_1 = __Cr_deque_ed089::<*mut BytecodeRegisterOptimizer_RegisterInfo>::begin::<64>(
            &raw mut (*this).registers_needing_flushed_.base,
        );
        let end_1 = __Cr_deque_ed089::<*mut BytecodeRegisterOptimizer_RegisterInfo>::end::<64>(
            &raw mut (*this).registers_needing_flushed_.base,
        );
        while !__Cr_op_eq_T_T_4611b::<*mut BytecodeRegisterOptimizer_RegisterInfo>(begin_1, end_1) {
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
                    // Equivalence class containing only unallocated registers.
                    BytecodeRegisterOptimizer_RegisterInfo::MoveToNewEquivalenceSet(
                        reg_info,
                        Self::NextEquivalenceId(this),
                        materialized_info::kNotMaterialized,
                        reset_variable_hint::kDontReset,
                    );
                }
            }
            __deque_iterator_RegisterInfo_ptr_a931::__Cr_op_inc_f0405::<64>(&raw mut begin_1);
        }
        __Cr_deque_ed089::<*mut BytecodeRegisterOptimizer_RegisterInfo>::clear::<64, 64>(
            &raw mut (*this).registers_needing_flushed_.base,
        );
        (*this).flush_required_ = false;
    }

    /// Emit a register transfer bytecode from |input| to |output|.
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

    /// Update internal state for register transfer from |input| to |output|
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
            // Nothing more to do.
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

    /// Prepares |reg| for being used as an output operand.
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

    /// Prepares registers in |reg_list| for being used as an output operand.
    pub unsafe fn PrepareOutputRegisterList(this: *mut Self, reg_list: RegisterList) {
        let start_index = reg_list.first_register().index();
        for i in 0..reg_list.register_count() {
            let current = Register::new(start_index.wrapping_add(i));
            Self::PrepareOutputRegister(this, current);
        }
    }

    /// Returns an equivalent register to |reg| to be used as an input operand.
    pub unsafe fn GetInputRegister(this: *mut Self, reg: Register) -> Register {
        let reg_info = Self::GetRegisterInfo(this, reg);
        if BytecodeRegisterOptimizer_RegisterInfo::materialized(reg_info) {
            reg
        } else {
            let equivalent_info = Self::GetMaterializedEquivalentNotAccumulator(this, reg_info);
            BytecodeRegisterOptimizer_RegisterInfo::register_value(equivalent_info)
        }
    }

    /// Returns an equivalent register list to |reg_list| to be used as an input
    /// operand.
    pub unsafe fn GetInputRegisterList(this: *mut Self, reg_list: RegisterList) -> RegisterList {
        if reg_list.register_count() == 1 {
            // If there is only a single register, treat it as a normal input register.
            let reg = Self::GetInputRegister(this, reg_list.first_register());
            RegisterList::new_Register(reg)
        } else {
            let start_index = reg_list.first_register().index();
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
        if index
            >= ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::size(&raw const (*this).register_info_table_)
        {
            let new_size = index.wrapping_add(1);
            let old_size = ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::size(
                &raw const (*this).register_info_table_,
            );
            ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::internal_resize_usize_c82b9(
                &raw mut (*this).register_info_table_,
                new_size,
            );
            for i in old_size..new_size {
                *ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::op_index(
                    &raw mut (*this).register_info_table_,
                    i,
                ) = Zone::New_RegisterInfo(
                    Self::zone(this),
                    Self::RegisterFromRegisterInfoTableIndex(this, i),
                    Self::NextEquivalenceId(this),
                    true,
                    false,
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

    /// BytecodeRegisterAllocator::Observer interface.
    pub unsafe fn RegisterAllocateEvent(this: *mut Self, reg: Register) {
        Self::AllocateRegister(this, Self::GetOrCreateRegisterInfo(this, reg));
    }

    pub unsafe fn RegisterListAllocateEvent(this: *mut Self, reg_list: RegisterList) {
        if reg_list.register_count() != 0 {
            let first_index = reg_list.first_register().index();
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
        let first_index = reg_list.first_register().index();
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

/// An optimization stage for eliminating unnecessary transfers between
/// registers. The bytecode generator uses temporary registers
/// liberally for correctness and convenience and this stage removes
/// transfers that are not required and preserves correctness.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizer {
    pub base: BytecodeRegisterAllocator_Observer,
    pub accumulator_: Register,
    pub accumulator_info_: *mut BytecodeRegisterOptimizer_RegisterInfo,
    pub temporary_base_: Register,
    pub max_register_index_: i32,
    /// Direct mapping to register info.
    pub register_info_table_: ZoneVector<*mut BytecodeRegisterOptimizer_RegisterInfo>,
    pub register_info_table_offset_: i32,
    pub registers_needing_flushed_: ZoneDeque<*mut BytecodeRegisterOptimizer_RegisterInfo>,
    /// Counter for equivalence sets identifiers.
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
        ZoneDeque::<*mut BytecodeRegisterOptimizer_RegisterInfo>::dtor::<64, 64>(
            &raw mut (*this).registers_needing_flushed_,
        );
        BytecodeRegisterAllocator_Observer::dtor(this as *mut BytecodeRegisterAllocator_Observer);
    }

    /// Perform explicit register transfer operations.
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

    /// Prepares for |bytecode|.
    #[inline(always)]
    pub unsafe fn PrepareForBytecode<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>(this: *mut Self) {
        if Bytecodes::IsJump(BYTECODE)
            || Bytecodes::IsSwitch(BYTECODE)
            || BYTECODE == bytecode::kDebugger
            || BYTECODE == bytecode::kSuspendGenerator
            || BYTECODE == bytecode::kResumeGenerator
            || BYTECODE == bytecode::kForOfNext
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
        if BytecodeOperands::ReadsAccumulator(IMPLICIT_REGISTER_USE) {
            Self::Materialize(this, (*this).accumulator_info_);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::WritesOrClobbersAccumulator(IMPLICIT_REGISTER_USE) {
            Self::PrepareOutputRegister(this, (*this).accumulator_);
        }
    }

    /// Get the variable that might be in the accumulator. This is a variable value
    /// that is preserved across flushes.
    #[inline]
    pub unsafe fn GetPotentialVariableInAccumulator(this: *mut Self) -> *mut Variable {
        Self::GetPotentialVariableInRegister(this, (*this).accumulator_)
    }

    #[inline]
    pub unsafe fn maxiumum_register_index(this: *const Self) -> i32 { (*this).max_register_index_ }

    /// Methods for finding and creating metadata for each register.
    #[inline]
    pub unsafe fn GetRegisterInfo(this: *mut Self, reg: Register) -> *mut BytecodeRegisterOptimizer_RegisterInfo {
        let index = Self::GetRegisterInfoTableIndex(this, reg);
        *ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::op_index(
            &raw mut (*this).register_info_table_,
            index,
        )
    }

    #[inline]
    pub unsafe fn GetOrCreateRegisterInfo(
        this: *mut Self,
        reg: Register,
    ) -> *mut BytecodeRegisterOptimizer_RegisterInfo {
        let index = Self::GetRegisterInfoTableIndex(this, reg);
        if index
            < ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::size(&raw const (*this).register_info_table_)
        {
            *ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::op_index(
                &raw mut (*this).register_info_table_,
                index,
            )
        } else {
            Self::NewRegisterInfo(this, reg)
        }
    }

    #[inline]
    pub unsafe fn NewRegisterInfo(this: *mut Self, reg: Register) -> *mut BytecodeRegisterOptimizer_RegisterInfo {
        let index = Self::GetRegisterInfoTableIndex(this, reg);
        Self::GrowRegisterMap(this, reg);
        *ZoneVector::<*mut BytecodeRegisterOptimizer_RegisterInfo>::op_index(
            &raw mut (*this).register_info_table_,
            index,
        )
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
        let _cmp =
            base_CmpNEImpl_T_T_425_f95b9((*this).equivalence_id_, *BytecodeRegisterOptimizer_kInvalidEquivalenceId.p());
        rt::check!(_cmp, V8_Fatal, c"equivalence_id_ != kInvalidEquivalenceId");
        (*this).equivalence_id_
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }
}
