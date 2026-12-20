// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-register-optimizer.cc, src/interpreter/bytecode-register-optimizer.h

use std::ptr;
use crate::lib::deque::{DequeRecyclingZoneAllocator, __deque_iterator, eq};
use crate::src::ast::variables::Variable;
use crate::src::base::logging::check_ne_4;
use crate::src::common::globals::MAX_UINT32;
use crate::src::interpreter::bytecode_generator::{BytecodeGenerator, TypeHint};
use crate::src::interpreter::bytecode_operands::BytecodeOperands;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_allocator::{BytecodeRegisterAllocator, BytecodeRegisterAllocatorObserver};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneDeque, ZoneVector};

/// An optimization stage for eliminating unnecessary transfers between
/// registers. The bytecode generator uses temporary registers
/// liberally for correctness and convenience and this stage removes
/// transfers that are not required and preserves correctness.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizer {
    pub base: BytecodeRegisterAllocatorObserver,
    pub accumulator: Register,
    pub accumulator_info: *mut RegisterInfo,
    pub temporary_base: Register,
    pub max_register_index: i32,
    /// Direct mapping to register info.
    pub register_info_table: ZoneVector<*mut RegisterInfo>,
    pub register_info_table_offset: i32,
    pub registers_needing_flushed: ZoneDeque<*mut RegisterInfo>,
    /// Counter for equivalence sets identifiers.
    pub equivalence_id: u32,
    pub bytecode_writer: *mut BytecodeRegisterOptimizerBytecodeWriter,
    pub flush_required: bool,
    pub zone: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerBytecodeWriter {
    pub vptr: *const rt::Table,
}

impl BytecodeRegisterOptimizerBytecodeWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(BYTECODE_REGISTER_OPTIMIZER_BYTECODE_WRITER_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Called to emit a register transfer bytecode.
    #[inline(always)]
    pub unsafe fn emit_ldar(this: *mut Self, input: Register) {
        ((**(this as *const *const BytecodeRegisterOptimizerBytecodeWriterVtable)).emit_ldar)(
            this,
            rt::same_bytes(input),
        )
    }

    #[inline(always)]
    pub unsafe fn emit_star(this: *mut Self, output: Register) {
        ((**(this as *const *const BytecodeRegisterOptimizerBytecodeWriterVtable)).emit_star)(
            this,
            rt::same_bytes(output),
        )
    }

    #[inline(always)]
    pub unsafe fn emit_mov(this: *mut Self, input: Register, output: Register) {
        ((**(this as *const *const BytecodeRegisterOptimizerBytecodeWriterVtable)).emit_mov)(
            this,
            rt::same_bytes(input),
            rt::same_bytes(output),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerBytecodeWriterVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizerBytecodeWriter),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizerBytecodeWriter),
    pub emit_ldar: unsafe fn(*mut BytecodeRegisterOptimizerBytecodeWriter, u32),
    pub emit_star: unsafe fn(*mut BytecodeRegisterOptimizerBytecodeWriter, u32),
    pub emit_mov: unsafe fn(*mut BytecodeRegisterOptimizerBytecodeWriter, u32, u32),
}

pub static BYTECODE_REGISTER_OPTIMIZER_BYTECODE_WRITER_VTABLE: rt::Const<(
    rt::VTable<BytecodeRegisterOptimizerBytecodeWriterVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytecodeRegisterOptimizerBytecodeWriterVtable {
        destroy: BytecodeRegisterOptimizerBytecodeWriter::destroy,
        delete: |p0| unsafe {
            BytecodeRegisterOptimizerBytecodeWriter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        emit_ldar: |p0, p1| rt::pure_virtual(),
        emit_star: |p0, p1| rt::pure_virtual(),
        emit_mov: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl BytecodeRegisterOptimizer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneDeque::destroy::<64, 64>(&raw mut (*this).registers_needing_flushed);
        BytecodeRegisterAllocatorObserver::destroy(this as *mut BytecodeRegisterAllocatorObserver);
    }

    /// Perform explicit register transfer operations.
    #[inline]
    pub unsafe fn do_ldar(this: *mut Self, input: Register) {
        // TODO(rmcilroy): Avoid treating accumulator loads as clobbering the
        // accumulator until the value is actually materialized in the accumulator.
        let input_info = Self::get_register_info(this, input);
        Self::register_transfer(this, input_info, (*this).accumulator_info);
    }

    #[inline]
    pub unsafe fn do_star(this: *mut Self, output: Register) {
        let output_info = Self::get_register_info(this, output);
        Self::register_transfer(this, (*this).accumulator_info, output_info);
    }

    #[inline]
    pub unsafe fn do_mov(this: *mut Self, input: Register, output: Register) {
        let input_info = Self::get_register_info(this, input);
        let output_info = Self::get_register_info(this, output);
        Self::register_transfer(this, input_info, output_info);
    }

    /// Prepares for |bytecode|.
    #[inline(always)]
    pub unsafe fn prepare_for_bytecode<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>(this: *mut Self) {
        if Bytecodes::is_jump(Bytecode::from_raw(BYTECODE))
            || Bytecodes::is_switch(Bytecode::from_raw(BYTECODE))
            || BYTECODE == Bytecode::Debugger as u8
            || BYTECODE == Bytecode::SuspendGenerator as u8
            || BYTECODE == Bytecode::ResumeGenerator as u8
            || BYTECODE == Bytecode::ForOfNext as u8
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
            Self::flush(this);
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::reads_accumulator(IMPLICIT_REGISTER_USE) {
            Self::materialize(this, (*this).accumulator_info);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::writes_or_clobbers_accumulator(IMPLICIT_REGISTER_USE) {
            Self::prepare_output_register(this, (*this).accumulator);
            // DCHECK_EQ(get_type_hint(accumulator), TypeHint::ANY);
        }
    }

    /// Get the variable that might be in the accumulator. This is a variable value
    /// that is preserved across flushes.
    #[inline]
    pub unsafe fn get_potential_variable_in_accumulator(this: *mut Self) -> *mut Variable {
        Self::get_potential_variable_in_register(this, (*this).accumulator)
    }

    #[inline]
    pub unsafe fn maxiumum_register_index(this: *const Self) -> i32 { (*this).max_register_index }

    /// Methods for finding and creating metadata for each register.
    #[inline]
    pub unsafe fn get_register_info(this: *mut Self, reg: Register) -> *mut RegisterInfo {
        let index = Self::get_register_info_table_index(this, reg);
        // DCHECK_LT(index, register_info_table.size());
        *ZoneVector::index_mut(&raw mut (*this).register_info_table, index)
    }

    #[inline]
    pub unsafe fn get_or_create_register_info(this: *mut Self, reg: Register) -> *mut RegisterInfo {
        let index = Self::get_register_info_table_index(this, reg);
        if index < ZoneVector::size(&raw const (*this).register_info_table) {
            *ZoneVector::index_mut(&raw mut (*this).register_info_table, index)
        } else {
            Self::new_register_info(this, reg)
        }
    }

    #[inline]
    pub unsafe fn new_register_info(this: *mut Self, reg: Register) -> *mut RegisterInfo {
        let index = Self::get_register_info_table_index(this, reg);
        // DCHECK_GE(index, register_info_table.size());
        Self::grow_register_map(this, reg);
        *ZoneVector::index_mut(&raw mut (*this).register_info_table, index)
    }

    #[inline]
    pub unsafe fn register_is_temporary(this: *const Self, reg: Register) -> bool { reg.ge((*this).temporary_base) }

    #[inline]
    pub unsafe fn register_is_observable(this: *const Self, reg: Register) -> bool {
        reg.ne((*this).accumulator) && !Self::register_is_temporary(this, reg)
    }

    #[inline]
    pub unsafe fn get_register_info_table_index(this: *const Self, reg: Register) -> usize {
        reg.index().wrapping_add((*this).register_info_table_offset) as usize
    }

    #[inline]
    pub unsafe fn register_from_register_info_table_index(this: *const Self, index: usize) -> Register {
        Register::new((index as i32).wrapping_sub((*this).register_info_table_offset))
    }

    #[inline]
    pub unsafe fn next_equivalence_id(this: *mut Self) -> u32 {
        (*this).equivalence_id = (*this).equivalence_id.wrapping_add(1);
        check_ne_4!((*this).equivalence_id, *INVALID_EQUIVALENCE_ID.p(), c"equivalence_id_ != kInvalidEquivalenceId");
        (*this).equivalence_id
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerVtable {
    pub destroy: unsafe fn(*mut BytecodeRegisterOptimizer),
    pub delete: unsafe fn(*mut BytecodeRegisterOptimizer),
    pub register_allocate_event: unsafe fn(*mut BytecodeRegisterOptimizer, u32),
    pub register_list_allocate_event: unsafe fn(*mut BytecodeRegisterOptimizer, usize),
    pub register_list_free_event: unsafe fn(*mut BytecodeRegisterOptimizer, usize),
    pub register_free_event: unsafe fn(*mut BytecodeRegisterOptimizer, u32),
}

pub static BYTECODE_REGISTER_OPTIMIZER_VTABLE: rt::Const<(rt::VTable<BytecodeRegisterOptimizerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeRegisterOptimizerVtable {
            destroy: BytecodeRegisterOptimizer::destroy,
            delete: |p0| unsafe {
                BytecodeRegisterOptimizer::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<BytecodeRegisterOptimizer>());
            },
            register_allocate_event: |p0, p1| unsafe {
                BytecodeRegisterOptimizer::register_allocate_event(p0, rt::same_bytes(p1))
            },
            register_list_allocate_event: |p0, p1| unsafe {
                BytecodeRegisterOptimizer::register_list_allocate_event(p0, rt::same_bytes(p1))
            },
            register_list_free_event: |p0, p1| unsafe {
                BytecodeRegisterOptimizer::register_list_free_event(p0, rt::same_bytes(p1))
            },
            register_free_event: |p0, p1| unsafe {
                BytecodeRegisterOptimizer::register_free_event(p0, rt::same_bytes(p1))
            },
        },
    },));

pub static INVALID_EQUIVALENCE_ID: rt::Const<u32> = rt::Const::new(MAX_UINT32);

/// DefinitelyHasVariable means that the variable is definitely in the register.
/// MightHaveVariable means that the variable might be in the register.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VariableHintMode {
    DefinitelyHasVariable,
    MightHaveVariable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableHint {
    pub variable: *mut Variable,
    pub mode: VariableHintMode,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MaterializedInfo {
    NotMaterialized,
    Materialized,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ResetVariableHint {
    DontReset,
    Reset,
}

/// A class for tracking the state of a register. This class tracks
/// which equivalence set a register is a member of and also whether a
/// register is materialized in the bytecode stream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterInfo {
    pub register: Register,
    pub equivalence_id: u32,
    pub materialized: bool,
    pub allocated: bool,
    pub needs_flush: bool,
    pub type_hint: TypeHint,
    pub variable_hint: VariableHint,
    /// Equivalence set pointers.
    pub next: *mut RegisterInfo,
    pub prev: *mut RegisterInfo,
}

impl RegisterInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self, reg: Register, equivalence_id: u32, materialized: bool, allocated: bool) {
        (*this).register = reg;
        (*this).equivalence_id = equivalence_id;
        (*this).materialized = materialized;
        (*this).allocated = allocated;
        (*this).needs_flush = false;
        (*this).type_hint = BytecodeGenerator::ANY;
        (*this).variable_hint =
            VariableHint { variable: ptr::null_mut(), mode: VariableHintMode::DefinitelyHasVariable };
        (*this).next = this;
        (*this).prev = this;
    }

    #[inline]
    pub unsafe fn register_value(this: *const Self) -> Register { (*this).register }

    #[inline]
    pub unsafe fn materialized(this: *const Self) -> bool { (*this).materialized }

    #[inline]
    pub unsafe fn set_materialized(this: *mut Self, materialized: bool) { (*this).materialized = materialized; }

    #[inline]
    pub unsafe fn allocated(this: *const Self) -> bool { (*this).allocated }

    #[inline]
    pub unsafe fn set_allocated(this: *mut Self, allocated: bool) { (*this).allocated = allocated; }

    #[inline]
    pub unsafe fn set_equivalence_id(this: *mut Self, equivalence_id: u32) { (*this).equivalence_id = equivalence_id; }

    #[inline]
    pub unsafe fn equivalence_id(this: *const Self) -> u32 { (*this).equivalence_id }

    /// Indicates if a register should be processed when calling flush().
    #[inline]
    pub unsafe fn needs_flush(this: *const Self) -> bool { (*this).needs_flush }

    #[inline]
    pub unsafe fn set_needs_flush(this: *mut Self, needs_flush: bool) { (*this).needs_flush = needs_flush; }

    #[inline]
    pub unsafe fn type_hint(this: *const Self) -> TypeHint { (*this).type_hint }

    #[inline]
    pub unsafe fn set_type_hint(this: *mut Self, hint: TypeHint) { (*this).type_hint = hint; }

    #[inline]
    pub unsafe fn variable_hint(this: *const Self) -> VariableHint { (*this).variable_hint }

    #[inline]
    pub unsafe fn set_variable_hint(this: *mut Self, hint: VariableHint) { (*this).variable_hint = hint; }

    #[inline]
    pub unsafe fn flush_variable_hint(this: *mut Self, reset_variable_hint: bool) {
        if reset_variable_hint {
            (*this).variable_hint =
                VariableHint { variable: ptr::null_mut(), mode: VariableHintMode::DefinitelyHasVariable };
        } else if !(*this).variable_hint.variable.is_null() {
            (*this).variable_hint.mode = VariableHintMode::MightHaveVariable;
        }
    }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next }

    pub unsafe fn add_to_equivalence_set_of(this: *mut Self, info: *mut Self) {
        rt::dcheck!(*INVALID_EQUIVALENCE_ID.p() != Self::equivalence_id(info));
        // Fix old list
        (*(*this).next).prev = (*this).prev;
        (*(*this).prev).next = (*this).next;
        // Add to new list.
        (*this).next = (*info).next;
        (*this).prev = info;
        (*(*this).prev).next = this;
        (*(*this).next).prev = this;
        Self::set_equivalence_id(this, Self::equivalence_id(info));
        Self::set_materialized(this, false);
        Self::set_variable_hint(this, Self::variable_hint(info));
        (*this).type_hint = Self::type_hint(info);
    }

    pub unsafe fn move_to_new_equivalence_set(
        this: *mut Self,
        equivalence_id: u32,
        materialized: MaterializedInfo,
        reset: ResetVariableHint,
    ) {
        (*(*this).next).prev = (*this).prev;
        (*(*this).prev).next = (*this).next;
        (*this).prev = this;
        (*this).next = (*this).prev;
        (*this).equivalence_id = equivalence_id;
        (*this).materialized = matches!(materialized, MaterializedInfo::Materialized);
        Self::flush_variable_hint(this, matches!(reset, ResetVariableHint::Reset));
        (*this).type_hint = BytecodeGenerator::ANY;
    }

    pub unsafe fn is_only_member_of_equivalence_set(this: *const Self) -> bool { (*this).next as *const Self == this }
}

impl BytecodeRegisterOptimizer {
    /// Maintain the map between Variable and Register.
    pub unsafe fn set_variable_in_register(this: *mut Self, var: *mut Variable, reg: Register) {
        let info = Self::get_register_info(this, reg);
        let mut it = info;
        loop {
            Self::push_to_registers_needing_flush(this, it);
            RegisterInfo::set_variable_hint(
                it,
                VariableHint { variable: var, mode: VariableHintMode::DefinitelyHasVariable },
            );
            it = RegisterInfo::next(it);
            if it == info {
                break;
            }
        }
    }

    /// Get the variable that might be in the reg. This is a variable value that
    /// is preserved across flushes.
    pub unsafe fn get_potential_variable_in_register(this: *mut Self, reg: Register) -> *mut Variable {
        let info = Self::get_register_info(this, reg);
        RegisterInfo::variable_hint(info).variable
    }

    /// Return true if the var is in the reg.
    pub unsafe fn is_variable_in_register(this: *mut Self, var: *mut Variable, reg: Register) -> bool {
        rt::dcheck!(!var.is_null());
        let info = Self::get_register_info(this, reg);
        let hint = RegisterInfo::variable_hint(info);
        matches!(hint.mode, VariableHintMode::DefinitelyHasVariable) && hint.variable == var
    }

    pub unsafe fn get_type_hint(this: *mut Self, reg: Register) -> TypeHint {
        let info = Self::get_register_info(this, reg);
        RegisterInfo::type_hint(info)
    }

    pub unsafe fn set_type_hint_for_accumulator(this: *mut Self, hint: TypeHint) {
        rt::dcheck!(BytecodeGenerator::is_same_or_sub_type_hint(
            RegisterInfo::type_hint((*this).accumulator_info),
            hint
        ));
        if RegisterInfo::type_hint((*this).accumulator_info) != hint {
            RegisterInfo::set_type_hint((*this).accumulator_info, hint);
        }
    }

    pub unsafe fn reset_type_hint_for_accumulator(this: *mut Self) {
        RegisterInfo::set_type_hint((*this).accumulator_info, BytecodeGenerator::ANY);
    }

    pub unsafe fn is_accumulator_reset(this: *mut Self) -> bool {
        RegisterInfo::type_hint((*this).accumulator_info) == BytecodeGenerator::ANY
    }
}

impl RegisterInfo {
    pub unsafe fn is_in_same_equivalence_set(this: *const Self, info: *mut Self) -> bool {
        Self::equivalence_id(this) == Self::equivalence_id(info)
    }

    /// Get a member of the register's equivalence set that is allocated.
    /// Returns itself if allocated, and nullptr if there is no unallocated
    /// equivalent register.
    pub unsafe fn get_allocated_equivalent(this: *mut Self) -> *mut Self {
        let mut visitor = this;
        loop {
            if Self::allocated(visitor) {
                return visitor;
            }
            visitor = (*visitor).next;
            if visitor == this {
                break;
            }
        }
        ptr::null_mut()
    }

    /// Get a member of this register's equivalence set that is
    /// materialized. The materialized equivalent will be this register
    /// if it is materialized. Returns nullptr if no materialized
    /// equivalent exists.
    pub unsafe fn get_materialized_equivalent(this: *mut Self) -> *mut Self {
        let mut visitor = this;
        loop {
            if Self::materialized(visitor) {
                return visitor;
            }
            visitor = (*visitor).next;
            if visitor == this {
                break;
            }
        }
        ptr::null_mut()
    }

    /// Get a member of this register's equivalence set that is
    /// materialized and not register |reg|. The materialized equivalent
    /// will be this register if it is materialized. Returns nullptr if
    /// no materialized equivalent exists.
    pub unsafe fn get_materialized_equivalent_other_than(this: *mut Self, reg: Register) -> *mut Self {
        let mut visitor = this;
        loop {
            if Self::materialized(visitor) && Self::register_value(visitor).ne(reg) {
                return visitor;
            }
            visitor = (*visitor).next;
            if visitor == this {
                break;
            }
        }
        ptr::null_mut()
    }

    /// Get a member of this register's equivalence set that is intended
    /// to be materialized in place of this register (which is currently
    /// materialized). The best candidate is deemed to be the register
    /// with the lowest index as this permits temporary registers to be
    /// removed from the bytecode stream. Returns nullptr if no candidate
    /// exists.
    pub unsafe fn get_equivalent_to_materialize(this: *mut Self) -> *mut Self {
        rt::dcheck!(Self::materialized(this));
        let mut visitor = (*this).next;
        let mut best_info: *mut Self = ptr::null_mut();
        while visitor != this {
            if Self::materialized(visitor) {
                return ptr::null_mut();
            }
            if Self::allocated(visitor)
                && (best_info.is_null() || Self::register_value(visitor).lt(Self::register_value(best_info)))
            {
                best_info = visitor;
            }
            visitor = (*visitor).next;
        }
        best_info
    }

    /// Marks all temporary registers of the equivalence set as unmaterialized.
    pub unsafe fn mark_temporaries_as_unmaterialized(this: *mut Self, temporary_base: Register) {
        rt::dcheck!(Self::register_value(this).lt(temporary_base));
        rt::dcheck!(Self::materialized(this));
        let mut visitor = (*this).next;
        while visitor != this {
            if Self::register_value(visitor).ge(temporary_base) {
                Self::set_materialized(visitor, false);
            }
            visitor = (*visitor).next;
        }
    }

    /// Get an equivalent register. Returns this if none exists.
    pub unsafe fn get_equivalent(this: *mut Self) -> *mut Self { (*this).next }
}

impl BytecodeRegisterOptimizer {
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        register_allocator: *mut BytecodeRegisterAllocator,
        fixed_registers_count: i32,
        parameter_count: i32,
        bytecode_writer: *mut BytecodeRegisterOptimizerBytecodeWriter,
    ) {
        *(this as *mut BytecodeRegisterAllocatorObserver) = BytecodeRegisterAllocatorObserver::new();
        (*this).base.vptr = rt::table!(BYTECODE_REGISTER_OPTIMIZER_VTABLE);
        (*this).accumulator = Register::virtual_accumulator();
        (*this).temporary_base = Register::new(fixed_registers_count);
        (*this).max_register_index = fixed_registers_count.wrapping_sub(1);
        (*this).register_info_table = ZoneVector::new(zone);
        (*this).registers_needing_flushed = ZoneDeque::new(zone);
        (*this).equivalence_id = 0;
        (*this).bytecode_writer = bytecode_writer;
        (*this).flush_required = false;
        (*this).zone = zone;
        BytecodeRegisterAllocator::set_observer(register_allocator, this as *mut BytecodeRegisterAllocatorObserver);
        // Calculate offset so register index values can be mapped into
        // a vector of register metadata.
        // There is at least one parameter, which is the JS receiver.
        rt::dcheck!(parameter_count != 0);
        let first_slot_index = parameter_count.wrapping_sub(1);
        (*this).register_info_table_offset = Register::from_parameter_index(first_slot_index).index().wrapping_neg();
        // Initialize register map for parameters, locals, and the
        // accumulator.
        ZoneVector::<*mut RegisterInfo>::resize_usize(
            &raw mut (*this).register_info_table,
            ((*this).register_info_table_offset as usize).wrapping_add((*this).temporary_base.index() as usize),
        );
        let mut i: usize = 0;
        while i < ZoneVector::size(&raw const (*this).register_info_table) {
            *ZoneVector::index_mut(&raw mut (*this).register_info_table, i) = Zone::make_register_info(
                zone,
                Self::register_from_register_info_table_index(this, i),
                Self::next_equivalence_id(this),
                true,
                true,
            );
            // DCHECK_EQ(register_info_table[i]->register_value().index(), register_from_register_info_table_index(i).index());
            i += 1;
        }
        (*this).accumulator_info = Self::get_register_info(this, (*this).accumulator);
        rt::dcheck!(RegisterInfo::register_value((*this).accumulator_info).eq((*this).accumulator));
    }

    pub unsafe fn push_to_registers_needing_flush(this: *mut Self, reg: *mut RegisterInfo) {
        // Flushing is required in two cases:
        // 1) Two or more registers in the same equivalence set.
        // 2) Binding a variable to a register.
        (*this).flush_required = true;
        if !RegisterInfo::needs_flush(reg) {
            RegisterInfo::set_needs_flush(reg, true);
            DequeRecyclingZoneAllocator::push_back_copy::<64>(
                &raw mut (*this).registers_needing_flushed.base,
                &raw const reg,
            );
        }
    }

    pub unsafe fn ensure_all_registers_are_flushed(this: *const Self) -> bool {
        for reg_info in rt::values(
            ZoneVector::begin(&raw const (*this).register_info_table),
            ZoneVector::end(&raw const (*this).register_info_table),
        ) {
            if RegisterInfo::needs_flush(reg_info) {
                return false;
            } else if !RegisterInfo::is_only_member_of_equivalence_set(reg_info) {
                return false;
            } else if RegisterInfo::allocated(reg_info) && !RegisterInfo::materialized(reg_info) {
                return false;
            }
        }
        true
    }

    /// Materialize all live registers and flush equivalence sets.
    pub unsafe fn flush(this: *mut Self) {
        if !(*this).flush_required {
            return;
        }
        // Materialize all live registers and break equivalences.
        let mut begin = DequeRecyclingZoneAllocator::begin_mut::<64>(&raw mut (*this).registers_needing_flushed.base);
        let end = DequeRecyclingZoneAllocator::end_mut::<64>(&raw mut (*this).registers_needing_flushed.base);
        while !eq(begin, end) {
            'next: {
                let reg_info = *begin.deref();
                if !RegisterInfo::needs_flush(reg_info) {
                    break 'next;
                }
                RegisterInfo::set_needs_flush(reg_info, false);
                RegisterInfo::flush_variable_hint(reg_info, false);
                RegisterInfo::set_type_hint(reg_info, BytecodeGenerator::ANY);
                let materialized: *mut RegisterInfo = if RegisterInfo::materialized(reg_info) {
                    reg_info
                } else {
                    RegisterInfo::get_materialized_equivalent(reg_info)
                };
                if !materialized.is_null() {
                    // Walk equivalents of materialized registers, materializing
                    // each equivalent register as necessary and placing in their
                    // own equivalence set.
                    let mut equivalent = ptr::null_mut::<RegisterInfo>();
                    while {
                        equivalent = RegisterInfo::get_equivalent(materialized);
                        equivalent
                    } != materialized
                    {
                        if RegisterInfo::allocated(equivalent) && !RegisterInfo::materialized(equivalent) {
                            Self::output_register_transfer(this, materialized, equivalent);
                        }
                        RegisterInfo::move_to_new_equivalence_set(
                            equivalent,
                            Self::next_equivalence_id(this),
                            MaterializedInfo::Materialized,
                            ResetVariableHint::DontReset,
                        );
                        RegisterInfo::set_needs_flush(equivalent, false);
                    }
                } else {
                    // Equivalence class containing only unallocated registers.
                    rt::dcheck!(RegisterInfo::get_allocated_equivalent(reg_info).is_null());
                    RegisterInfo::move_to_new_equivalence_set(
                        reg_info,
                        Self::next_equivalence_id(this),
                        MaterializedInfo::NotMaterialized,
                        ResetVariableHint::DontReset,
                    );
                }
            }
            __deque_iterator::<*mut RegisterInfo, *mut *mut RegisterInfo, *mut *mut *mut RegisterInfo>::inc::<64>(
                &raw mut begin,
            );
        }
        DequeRecyclingZoneAllocator::clear::<64, 64>(&raw mut (*this).registers_needing_flushed.base);
        rt::dcheck!(Self::ensure_all_registers_are_flushed(this));
        (*this).flush_required = false;
    }

    /// Emit a register transfer bytecode from |input| to |output|.
    pub unsafe fn output_register_transfer(
        this: *mut Self,
        input_info: *mut RegisterInfo,
        output_info: *mut RegisterInfo,
    ) {
        let input = RegisterInfo::register_value(input_info);
        let output = RegisterInfo::register_value(output_info);
        rt::dcheck!(input.index() != output.index());
        if input.eq((*this).accumulator) {
            BytecodeRegisterOptimizerBytecodeWriter::emit_star((*this).bytecode_writer, output);
        } else if output.eq((*this).accumulator) {
            BytecodeRegisterOptimizerBytecodeWriter::emit_ldar((*this).bytecode_writer, input);
        } else {
            BytecodeRegisterOptimizerBytecodeWriter::emit_mov((*this).bytecode_writer, input, output);
        }
        if output.ne((*this).accumulator) {
            (*this).max_register_index = (*this).max_register_index.max(output.index());
        }
        RegisterInfo::set_materialized(output_info, true);
    }

    pub unsafe fn create_materialized_equivalent(this: *mut Self, info: *mut RegisterInfo) {
        rt::dcheck!(RegisterInfo::materialized(info));
        let unmaterialized = RegisterInfo::get_equivalent_to_materialize(info);
        if !unmaterialized.is_null() {
            Self::output_register_transfer(this, info, unmaterialized);
        }
    }

    pub unsafe fn get_materialized_equivalent_not_accumulator(
        this: *mut Self,
        info: *mut RegisterInfo,
    ) -> *mut RegisterInfo {
        if RegisterInfo::materialized(info) {
            return info;
        }
        let mut result = RegisterInfo::get_materialized_equivalent_other_than(info, (*this).accumulator);
        if result.is_null() {
            Self::materialize(this, info);
            result = info;
        }
        rt::dcheck!(RegisterInfo::register_value(result).ne((*this).accumulator));
        result
    }

    pub unsafe fn materialize(this: *mut Self, info: *mut RegisterInfo) {
        if !RegisterInfo::materialized(info) {
            let materialized = RegisterInfo::get_materialized_equivalent(info);
            rt::dcheck!(!materialized.is_null());
            Self::output_register_transfer(this, materialized, info);
        }
    }

    pub unsafe fn add_to_equivalence_set(
        this: *mut Self,
        set_member: *mut RegisterInfo,
        non_set_member: *mut RegisterInfo,
    ) {
        // Equivalence class is now of size >= 2, so we make sure it will be flushed.
        Self::push_to_registers_needing_flush(this, non_set_member);
        RegisterInfo::add_to_equivalence_set_of(non_set_member, set_member);
    }

    /// Update internal state for register transfer from |input| to |output|
    pub unsafe fn register_transfer(this: *mut Self, input_info: *mut RegisterInfo, output_info: *mut RegisterInfo) {
        let output_is_observable = Self::register_is_observable(this, RegisterInfo::register_value(output_info));
        let in_same_equivalence_set = RegisterInfo::is_in_same_equivalence_set(output_info, input_info);
        if in_same_equivalence_set && (!output_is_observable || RegisterInfo::materialized(output_info)) {
            // Nothing more to do.
            return;
        }
        // Materialize an alternate in the equivalence set that
        // |output_info| is leaving.
        if RegisterInfo::materialized(output_info) {
            Self::create_materialized_equivalent(this, output_info);
        }
        // Add |output_info| to new equivalence set.
        if !in_same_equivalence_set {
            Self::add_to_equivalence_set(this, input_info, output_info);
        }
        if output_is_observable {
            // Force store to be emitted when register is observable.
            RegisterInfo::set_materialized(output_info, false);
            let materialized_info = RegisterInfo::get_materialized_equivalent(input_info);
            Self::output_register_transfer(this, materialized_info, output_info);
        }
        let input_is_observable = Self::register_is_observable(this, RegisterInfo::register_value(input_info));
        if input_is_observable {
            // If input is observable by the debugger, mark all other temporaries
            // registers as unmaterialized so that this register is used in preference.
            RegisterInfo::mark_temporaries_as_unmaterialized(input_info, (*this).temporary_base);
        }
    }

    /// Prepares |reg| for being used as an output operand.
    pub unsafe fn prepare_output_register(this: *mut Self, reg: Register) {
        let reg_info = Self::get_register_info(this, reg);
        if RegisterInfo::materialized(reg_info) {
            Self::create_materialized_equivalent(this, reg_info);
        }
        RegisterInfo::move_to_new_equivalence_set(
            reg_info,
            Self::next_equivalence_id(this),
            MaterializedInfo::Materialized,
            ResetVariableHint::Reset,
        );
        (*this).max_register_index = (*this).max_register_index.max(RegisterInfo::register_value(reg_info).index());
    }

    /// Prepares registers in |reg_list| for being used as an output operand.
    pub unsafe fn prepare_output_register_list(this: *mut Self, reg_list: RegisterList) {
        let start_index = reg_list.first_register().index();
        for i in 0..reg_list.register_count() {
            let current = Register::new(start_index.wrapping_add(i));
            Self::prepare_output_register(this, current);
        }
    }

    /// Returns an equivalent register to |reg| to be used as an input operand.
    pub unsafe fn get_input_register(this: *mut Self, reg: Register) -> Register {
        let reg_info = Self::get_register_info(this, reg);
        if RegisterInfo::materialized(reg_info) {
            reg
        } else {
            let equivalent_info = Self::get_materialized_equivalent_not_accumulator(this, reg_info);
            RegisterInfo::register_value(equivalent_info)
        }
    }

    /// Returns an equivalent register list to |reg_list| to be used as an input
    /// operand.
    pub unsafe fn get_input_register_list(this: *mut Self, reg_list: RegisterList) -> RegisterList {
        if reg_list.register_count() == 1 {
            // If there is only a single register, treat it as a normal input register.
            let reg = Self::get_input_register(this, reg_list.first_register());
            RegisterList::with_register(reg)
        } else {
            let start_index = reg_list.first_register().index();
            for i in 0..reg_list.register_count() {
                let current = Register::new(start_index.wrapping_add(i));
                let input_info = Self::get_register_info(this, current);
                Self::materialize(this, input_info);
            }
            reg_list
        }
    }

    pub unsafe fn grow_register_map(this: *mut Self, reg: Register) {
        rt::dcheck!(Self::register_is_temporary(this, reg));
        let index = Self::get_register_info_table_index(this, reg);
        if index >= ZoneVector::size(&raw const (*this).register_info_table) {
            let new_size = index.wrapping_add(1);
            let old_size = ZoneVector::size(&raw const (*this).register_info_table);
            ZoneVector::<*mut RegisterInfo>::resize_usize(&raw mut (*this).register_info_table, new_size);
            for i in old_size..new_size {
                *ZoneVector::index_mut(&raw mut (*this).register_info_table, i) = Zone::make_register_info(
                    Self::zone(this),
                    Self::register_from_register_info_table_index(this, i),
                    Self::next_equivalence_id(this),
                    true,
                    false,
                );
            }
        }
    }

    pub unsafe fn allocate_register(this: *mut Self, info: *mut RegisterInfo) {
        RegisterInfo::set_allocated(info, true);
        if !RegisterInfo::materialized(info) {
            RegisterInfo::move_to_new_equivalence_set(
                info,
                Self::next_equivalence_id(this),
                MaterializedInfo::Materialized,
                ResetVariableHint::Reset,
            );
        }
    }

    /// BytecodeRegisterAllocator::Observer interface.
    pub unsafe fn register_allocate_event(this: *mut Self, reg: Register) {
        Self::allocate_register(this, Self::get_or_create_register_info(this, reg));
    }

    pub unsafe fn register_list_allocate_event(this: *mut Self, reg_list: RegisterList) {
        if reg_list.register_count() != 0 {
            let first_index = reg_list.first_register().index();
            Self::grow_register_map(
                this,
                Register::new(first_index.wrapping_add(reg_list.register_count()).wrapping_sub(1)),
            );
            for i in 0..reg_list.register_count() {
                Self::allocate_register(
                    this,
                    Self::get_register_info(this, Register::new(first_index.wrapping_add(i))),
                );
            }
        }
    }

    pub unsafe fn register_list_free_event(this: *mut Self, reg_list: RegisterList) {
        let first_index = reg_list.first_register().index();
        for i in 0..reg_list.register_count() {
            RegisterInfo::set_allocated(
                Self::get_register_info(this, Register::new(first_index.wrapping_add(i))),
                false,
            );
        }
    }

    pub unsafe fn register_free_event(this: *mut Self, reg: Register) {
        RegisterInfo::set_allocated(Self::get_register_info(this, reg), false);
    }
}
