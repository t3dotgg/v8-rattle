// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-register-optimizer.cc, src/interpreter/bytecode-register-optimizer.h

use std::ptr;
use crate::lib::deque::eq;
use crate::src::ast::variables::Variable;
use crate::src::base::logging::check_ne;
use crate::src::common::globals::MAX_UINT32;
use crate::src::interpreter::bytecode_generator::{BytecodeGenerator, TypeHint};
use crate::src::interpreter::bytecode_operands::BytecodeOperands;
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_allocator::{BytecodeRegisterAllocator, BytecodeRegisterAllocatorObserver};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneDeque, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

/// An optimization stage for eliminating unnecessary transfers between
/// registers. The bytecode generator uses temporary registers
/// liberally for correctness and convenience and this stage removes
/// transfers that are not required and preserves correctness.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizer {
    pub base: BytecodeRegisterAllocatorObserver,
    pub accumulator: Register,
    pub accumulator_info: Ptr<RegisterInfo>,
    pub temporary_base: Register,
    pub max_register_index: i32,
    /// Direct mapping to register info.
    pub register_info_table: ZoneVector<Ptr<RegisterInfo>>,
    pub register_info_table_offset: i32,
    pub registers_needing_flushed: ZoneDeque<Ptr<RegisterInfo>>,
    /// Counter for equivalence sets identifiers.
    pub equivalence_id: u32,
    pub bytecode_writer: Ptr<BytecodeRegisterOptimizerBytecodeWriter>,
    pub flush_required: bool,
    pub zone: Ptr<Zone>,
}

rt::derives!(BytecodeRegisterOptimizer, base: BytecodeRegisterAllocatorObserver);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeRegisterOptimizerBytecodeWriter {
    pub vptr: Ptr<rt::Table>,
}

impl BytecodeRegisterOptimizerBytecodeWriter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_BYTECODE_WRITER_VTABLE)) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Called to emit a register transfer bytecode.
    #[inline(always)]
    pub unsafe fn emit_ldar(&self, input: Register) {
        ((*self.p().cast::<Ptr<BytecodeRegisterOptimizerBytecodeWriterVtable>>()).emit_ldar)(
            self.p().raw(),
            rt::same_bytes(input),
        )
    }

    #[inline(always)]
    pub unsafe fn emit_star(&self, output: Register) {
        ((*self.p().cast::<Ptr<BytecodeRegisterOptimizerBytecodeWriterVtable>>()).emit_star)(
            self.p().raw(),
            rt::same_bytes(output),
        )
    }

    #[inline(always)]
    pub unsafe fn emit_mov(&self, input: Register, output: Register) {
        ((*self.p().cast::<Ptr<BytecodeRegisterOptimizerBytecodeWriterVtable>>()).emit_mov)(
            self.p().raw(),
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        emit_ldar: |p0, p1| rt::pure_virtual(),
        emit_star: |p0, p1| rt::pure_virtual(),
        emit_mov: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl BytecodeRegisterOptimizer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.registers_needing_flushed.destroy::<64, 64>();
        BytecodeRegisterAllocatorObserver::destroy(self);
    }

    /// Perform explicit register transfer operations.
    #[inline]
    pub unsafe fn do_ldar(&self, input: Register) {
        // TODO(rmcilroy): Avoid treating accumulator loads as clobbering the
        // accumulator until the value is actually materialized in the accumulator.
        let input_info = self.get_register_info(input);
        self.register_transfer(input_info, self.accumulator_info);
    }

    #[inline]
    pub unsafe fn do_star(&self, output: Register) {
        let output_info = self.get_register_info(output);
        self.register_transfer(self.accumulator_info, output_info);
    }

    #[inline]
    pub unsafe fn do_mov(&self, input: Register, output: Register) {
        let input_info = self.get_register_info(input);
        let output_info = self.get_register_info(output);
        self.register_transfer(input_info, output_info);
    }

    /// Prepares for |bytecode|.
    #[inline(always)]
    pub unsafe fn prepare_for_bytecode<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>(&self) {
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
            self.flush();
        }
        // Materialize the accumulator if it is read by the bytecode. The
        // accumulator is special and no other register can be materialized
        // in it's place.
        if BytecodeOperands::reads_accumulator(IMPLICIT_REGISTER_USE) {
            self.materialize(self.accumulator_info);
        }
        // Materialize an equivalent to the accumulator if it will be
        // clobbered when the bytecode is dispatched.
        if BytecodeOperands::writes_or_clobbers_accumulator(IMPLICIT_REGISTER_USE) {
            self.prepare_output_register(self.accumulator);
            // DCHECK_EQ(get_type_hint(accumulator), TypeHint::ANY);
        }
    }

    /// Get the variable that might be in the accumulator. This is a variable value
    /// that is preserved across flushes.
    #[inline]
    pub unsafe fn get_potential_variable_in_accumulator(&self) -> Ptr<Variable> {
        self.get_potential_variable_in_register(self.accumulator)
    }

    #[inline]
    pub unsafe fn maxiumum_register_index(&self) -> i32 { self.max_register_index }

    /// Methods for finding and creating metadata for each register.
    #[inline]
    pub unsafe fn get_register_info(&self, reg: Register) -> Ptr<RegisterInfo> {
        let index = self.get_register_info_table_index(reg);
        // DCHECK_LT(index, register_info_table.size());
        *self.register_info_table.index_mut(index)
    }

    #[inline]
    pub unsafe fn get_or_create_register_info(&self, reg: Register) -> Ptr<RegisterInfo> {
        let index = self.get_register_info_table_index(reg);
        if index < self.register_info_table.size() {
            *self.register_info_table.index_mut(index)
        } else {
            self.new_register_info(reg)
        }
    }

    #[inline]
    pub unsafe fn new_register_info(&self, reg: Register) -> Ptr<RegisterInfo> {
        let index = self.get_register_info_table_index(reg);
        // DCHECK_GE(index, register_info_table.size());
        self.grow_register_map(reg);
        *self.register_info_table.index_mut(index)
    }

    #[inline]
    pub unsafe fn register_is_temporary(&self, reg: Register) -> bool { reg.ge(self.temporary_base) }

    #[inline]
    pub unsafe fn register_is_observable(&self, reg: Register) -> bool {
        reg.ne(self.accumulator) && !self.register_is_temporary(reg)
    }

    #[inline]
    pub unsafe fn get_register_info_table_index(&self, reg: Register) -> usize {
        reg.index().wrapping_add(self.register_info_table_offset) as usize
    }

    #[inline]
    pub unsafe fn register_from_register_info_table_index(&self, index: usize) -> Register {
        Register::new((index as i32).wrapping_sub(self.register_info_table_offset))
    }

    #[inline]
    pub unsafe fn next_equivalence_id(&self) -> u32 {
        self.m().equivalence_id = self.equivalence_id.wrapping_add(1);
        check_ne!(self.equivalence_id, *INVALID_EQUIVALENCE_ID.p(), c"equivalence_id_ != kInvalidEquivalenceId");
        self.equivalence_id
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<BytecodeRegisterOptimizer>());
            },
            register_allocate_event: |p0, p1| unsafe { (*p0).register_allocate_event(rt::same_bytes(p1)) },
            register_list_allocate_event: |p0, p1| unsafe { (*p0).register_list_allocate_event(rt::same_bytes(p1)) },
            register_list_free_event: |p0, p1| unsafe { (*p0).register_list_free_event(rt::same_bytes(p1)) },
            register_free_event: |p0, p1| unsafe { (*p0).register_free_event(rt::same_bytes(p1)) },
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
    pub variable: Ptr<Variable>,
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
    pub next: Ptr<RegisterInfo>,
    pub prev: Ptr<RegisterInfo>,
}

impl RegisterInfo {
    #[inline]
    pub unsafe fn construct(&self, reg: Register, equivalence_id: u32, materialized: bool, allocated: bool) {
        self.m().register = reg;
        self.m().equivalence_id = equivalence_id;
        self.m().materialized = materialized;
        self.m().allocated = allocated;
        self.m().needs_flush = false;
        self.m().type_hint = BytecodeGenerator::ANY;
        self.m().variable_hint = VariableHint { variable: Ptr::null(), mode: VariableHintMode::DefinitelyHasVariable };
        self.m().next = self.p();
        self.m().prev = self.p();
    }

    #[inline]
    pub unsafe fn register_value(&self) -> Register { self.register }

    #[inline]
    pub unsafe fn materialized(&self) -> bool { self.materialized }

    #[inline]
    pub unsafe fn set_materialized(&self, materialized: bool) { self.m().materialized = materialized; }

    #[inline]
    pub unsafe fn allocated(&self) -> bool { self.allocated }

    #[inline]
    pub unsafe fn set_allocated(&self, allocated: bool) { self.m().allocated = allocated; }

    #[inline]
    pub unsafe fn set_equivalence_id(&self, equivalence_id: u32) { self.m().equivalence_id = equivalence_id; }

    #[inline]
    pub unsafe fn equivalence_id(&self) -> u32 { self.equivalence_id }

    /// Indicates if a register should be processed when calling flush().
    #[inline]
    pub unsafe fn needs_flush(&self) -> bool { self.needs_flush }

    #[inline]
    pub unsafe fn set_needs_flush(&self, needs_flush: bool) { self.m().needs_flush = needs_flush; }

    #[inline]
    pub unsafe fn type_hint(&self) -> TypeHint { self.type_hint }

    #[inline]
    pub unsafe fn set_type_hint(&self, hint: TypeHint) { self.m().type_hint = hint; }

    #[inline]
    pub unsafe fn variable_hint(&self) -> VariableHint { self.variable_hint }

    #[inline]
    pub unsafe fn set_variable_hint(&self, hint: VariableHint) { self.m().variable_hint = hint; }

    #[inline]
    pub unsafe fn flush_variable_hint(&self, reset_variable_hint: bool) {
        if reset_variable_hint {
            self.m().variable_hint =
                VariableHint { variable: Ptr::null(), mode: VariableHintMode::DefinitelyHasVariable };
        } else if !self.variable_hint.variable.is_null() {
            self.m().variable_hint.mode = VariableHintMode::MightHaveVariable;
        }
    }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Self> { self.next }

    pub unsafe fn add_to_equivalence_set_of(&self, info: Ptr<Self>) {
        rt::dcheck!(*INVALID_EQUIVALENCE_ID.p() != info.equivalence_id());
        // Fix old list
        self.next.m().prev = self.prev;
        self.prev.m().next = self.next;
        // Add to new list.
        self.m().next = info.next;
        self.m().prev = info;
        self.prev.m().next = self.p();
        self.next.m().prev = self.p();
        self.set_equivalence_id(info.equivalence_id());
        self.set_materialized(false);
        self.set_variable_hint(info.variable_hint());
        self.m().type_hint = info.type_hint();
    }

    pub unsafe fn move_to_new_equivalence_set(
        &self,
        equivalence_id: u32,
        materialized: MaterializedInfo,
        reset: ResetVariableHint,
    ) {
        self.next.m().prev = self.prev;
        self.prev.m().next = self.next;
        self.m().prev = self.p();
        self.m().next = self.prev;
        self.m().equivalence_id = equivalence_id;
        self.m().materialized = matches!(materialized, MaterializedInfo::Materialized);
        self.flush_variable_hint(matches!(reset, ResetVariableHint::Reset));
        self.m().type_hint = BytecodeGenerator::ANY;
    }

    pub unsafe fn is_only_member_of_equivalence_set(&self) -> bool { self.next == self.p() }
}

impl BytecodeRegisterOptimizer {
    /// Maintain the map between Variable and Register.
    pub unsafe fn set_variable_in_register(&self, var: Ptr<Variable>, reg: Register) {
        let info = self.get_register_info(reg);
        let mut it = info;
        loop {
            self.push_to_registers_needing_flush(it);
            it.set_variable_hint(VariableHint { variable: var, mode: VariableHintMode::DefinitelyHasVariable });
            it = it.next();
            if it == info {
                break;
            }
        }
    }

    /// Get the variable that might be in the reg. This is a variable value that
    /// is preserved across flushes.
    pub unsafe fn get_potential_variable_in_register(&self, reg: Register) -> Ptr<Variable> {
        let info = self.get_register_info(reg);
        info.variable_hint().variable
    }

    /// Return true if the var is in the reg.
    pub unsafe fn is_variable_in_register(&self, var: Ptr<Variable>, reg: Register) -> bool {
        rt::dcheck!(!var.is_null());
        let info = self.get_register_info(reg);
        let hint = info.variable_hint();
        matches!(hint.mode, VariableHintMode::DefinitelyHasVariable) && hint.variable == var
    }

    pub unsafe fn get_type_hint(&self, reg: Register) -> TypeHint {
        let info = self.get_register_info(reg);
        info.type_hint()
    }

    pub unsafe fn set_type_hint_for_accumulator(&self, hint: TypeHint) {
        rt::dcheck!(BytecodeGenerator::is_same_or_sub_type_hint(self.accumulator_info.type_hint(), hint));
        if self.accumulator_info.type_hint() != hint {
            self.accumulator_info.set_type_hint(hint);
        }
    }

    pub unsafe fn reset_type_hint_for_accumulator(&self) {
        self.accumulator_info.set_type_hint(BytecodeGenerator::ANY);
    }

    pub unsafe fn is_accumulator_reset(&self) -> bool { self.accumulator_info.type_hint() == BytecodeGenerator::ANY }
}

impl RegisterInfo {
    pub unsafe fn is_in_same_equivalence_set(&self, info: Ptr<Self>) -> bool {
        self.equivalence_id() == info.equivalence_id()
    }

    /// Get a member of the register's equivalence set that is allocated.
    /// Returns itself if allocated, and nullptr if there is no unallocated
    /// equivalent register.
    pub unsafe fn get_allocated_equivalent(&self) -> Ptr<Self> {
        let mut visitor = self.p();
        loop {
            if visitor.allocated() {
                return visitor;
            }
            visitor = visitor.next;
            if visitor == self.p() {
                break;
            }
        }
        Ptr::null()
    }

    /// Get a member of this register's equivalence set that is
    /// materialized. The materialized equivalent will be this register
    /// if it is materialized. Returns nullptr if no materialized
    /// equivalent exists.
    pub unsafe fn get_materialized_equivalent(&self) -> Ptr<Self> {
        let mut visitor = self.p();
        loop {
            if visitor.materialized() {
                return visitor;
            }
            visitor = visitor.next;
            if visitor == self.p() {
                break;
            }
        }
        Ptr::null()
    }

    /// Get a member of this register's equivalence set that is
    /// materialized and not register |reg|. The materialized equivalent
    /// will be this register if it is materialized. Returns nullptr if
    /// no materialized equivalent exists.
    pub unsafe fn get_materialized_equivalent_other_than(&self, reg: Register) -> Ptr<Self> {
        let mut visitor = self.p();
        loop {
            if visitor.materialized() && visitor.register_value().ne(reg) {
                return visitor;
            }
            visitor = visitor.next;
            if visitor == self.p() {
                break;
            }
        }
        Ptr::null()
    }

    /// Get a member of this register's equivalence set that is intended
    /// to be materialized in place of this register (which is currently
    /// materialized). The best candidate is deemed to be the register
    /// with the lowest index as this permits temporary registers to be
    /// removed from the bytecode stream. Returns nullptr if no candidate
    /// exists.
    pub unsafe fn get_equivalent_to_materialize(&self) -> Ptr<Self> {
        rt::dcheck!(self.materialized());
        let mut visitor = self.next;
        let mut best_info: Ptr<Self> = Ptr::null();
        while visitor != self.p() {
            if visitor.materialized() {
                return Ptr::null();
            }
            if visitor.allocated() && (best_info.is_null() || visitor.register_value().lt(best_info.register_value())) {
                best_info = visitor;
            }
            visitor = visitor.next;
        }
        best_info
    }

    /// Marks all temporary registers of the equivalence set as unmaterialized.
    pub unsafe fn mark_temporaries_as_unmaterialized(&self, temporary_base: Register) {
        rt::dcheck!(self.register_value().lt(temporary_base));
        rt::dcheck!(self.materialized());
        let mut visitor = self.next;
        while visitor != self.p() {
            if visitor.register_value().ge(temporary_base) {
                visitor.set_materialized(false);
            }
            visitor = visitor.next;
        }
    }

    /// Get an equivalent register. Returns this if none exists.
    pub unsafe fn get_equivalent(&self) -> Ptr<Self> { self.next }
}

impl BytecodeRegisterOptimizer {
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        register_allocator: Ptr<BytecodeRegisterAllocator>,
        fixed_registers_count: i32,
        parameter_count: i32,
        bytecode_writer: Ptr<BytecodeRegisterOptimizerBytecodeWriter>,
    ) {
        *self.p().cast::<BytecodeRegisterAllocatorObserver>().m() = BytecodeRegisterAllocatorObserver::new();
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_REGISTER_OPTIMIZER_VTABLE));
        self.m().accumulator = Register::virtual_accumulator();
        self.m().temporary_base = Register::new(fixed_registers_count);
        self.m().max_register_index = fixed_registers_count.wrapping_sub(1);
        self.m().register_info_table = ZoneVector::<Ptr<RegisterInfo>>::new(zone);
        self.m().registers_needing_flushed = ZoneDeque::<Ptr<RegisterInfo>>::new(zone);
        self.m().equivalence_id = 0;
        self.m().bytecode_writer = bytecode_writer;
        self.m().flush_required = false;
        self.m().zone = zone;
        register_allocator.set_observer(self.p().cast());
        // Calculate offset so register index values can be mapped into
        // a vector of register metadata.
        // There is at least one parameter, which is the JS receiver.
        rt::dcheck!(parameter_count != 0);
        let first_slot_index = parameter_count.wrapping_sub(1);
        self.m().register_info_table_offset = Register::from_parameter_index(first_slot_index).index().wrapping_neg();
        // Initialize register map for parameters, locals, and the
        // accumulator.
        self.register_info_table.resize_usize(
            (self.register_info_table_offset as usize).wrapping_add(self.temporary_base.index() as usize),
        );
        let mut i: usize = 0;
        while i < self.register_info_table.size() {
            *self.register_info_table.index_mut(i).m() = zone.make_register_info(
                self.register_from_register_info_table_index(i),
                self.next_equivalence_id(),
                true,
                true,
            );
            // DCHECK_EQ(register_info_table[i]->register_value().index(), register_from_register_info_table_index(i).index());
            i += 1;
        }
        self.m().accumulator_info = self.get_register_info(self.accumulator);
        rt::dcheck!(self.accumulator_info.register_value().eq(self.accumulator));
    }

    pub unsafe fn push_to_registers_needing_flush(&self, reg: Ptr<RegisterInfo>) {
        // Flushing is required in two cases:
        // 1) Two or more registers in the same equivalence set.
        // 2) Binding a variable to a register.
        self.m().flush_required = true;
        if !reg.needs_flush() {
            reg.set_needs_flush(true);
            self.registers_needing_flushed.push_back_copy::<64>(reg.p());
        }
    }

    pub unsafe fn ensure_all_registers_are_flushed(&self) -> bool {
        for reg_info in rt::values(self.register_info_table.begin(), self.register_info_table.end()) {
            if reg_info.needs_flush() {
                return false;
            } else if !reg_info.is_only_member_of_equivalence_set() {
                return false;
            } else if reg_info.allocated() && !reg_info.materialized() {
                return false;
            }
        }
        true
    }

    /// Materialize all live registers and flush equivalence sets.
    pub unsafe fn flush(&self) {
        if !self.flush_required {
            return;
        }
        // Materialize all live registers and break equivalences.
        let begin = self.registers_needing_flushed.begin_mut();
        let end = self.registers_needing_flushed.end_mut::<64>();
        while !eq(begin, end) {
            'next: {
                let reg_info = *begin.deref();
                if !reg_info.needs_flush() {
                    break 'next;
                }
                reg_info.set_needs_flush(false);
                reg_info.flush_variable_hint(false);
                reg_info.set_type_hint(BytecodeGenerator::ANY);
                let materialized: Ptr<RegisterInfo> =
                    if reg_info.materialized() { reg_info } else { reg_info.get_materialized_equivalent() };
                if !materialized.is_null() {
                    // Walk equivalents of materialized registers, materializing
                    // each equivalent register as necessary and placing in their
                    // own equivalence set.
                    let mut equivalent = Ptr::<RegisterInfo>::null();
                    while {
                        equivalent = materialized.get_equivalent();
                        equivalent
                    } != materialized
                    {
                        if equivalent.allocated() && !equivalent.materialized() {
                            self.output_register_transfer(materialized, equivalent);
                        }
                        equivalent.move_to_new_equivalence_set(
                            self.next_equivalence_id(),
                            MaterializedInfo::Materialized,
                            ResetVariableHint::DontReset,
                        );
                        equivalent.set_needs_flush(false);
                    }
                } else {
                    // Equivalence class containing only unallocated registers.
                    rt::dcheck!(reg_info.get_allocated_equivalent().is_null());
                    reg_info.move_to_new_equivalence_set(
                        self.next_equivalence_id(),
                        MaterializedInfo::NotMaterialized,
                        ResetVariableHint::DontReset,
                    );
                }
            }
            begin.inc::<64>();
        }
        self.registers_needing_flushed.clear::<64, 64>();
        rt::dcheck!(self.ensure_all_registers_are_flushed());
        self.m().flush_required = false;
    }

    /// Emit a register transfer bytecode from |input| to |output|.
    pub unsafe fn output_register_transfer(&self, input_info: Ptr<RegisterInfo>, output_info: Ptr<RegisterInfo>) {
        let input = input_info.register_value();
        let output = output_info.register_value();
        rt::dcheck!(input.index() != output.index());
        if input.eq(self.accumulator) {
            self.bytecode_writer.emit_star(output);
        } else if output.eq(self.accumulator) {
            self.bytecode_writer.emit_ldar(input);
        } else {
            self.bytecode_writer.emit_mov(input, output);
        }
        if output.ne(self.accumulator) {
            self.m().max_register_index = self.max_register_index.max(output.index());
        }
        output_info.set_materialized(true);
    }

    pub unsafe fn create_materialized_equivalent(&self, info: Ptr<RegisterInfo>) {
        rt::dcheck!(info.materialized());
        let unmaterialized = info.get_equivalent_to_materialize();
        if !unmaterialized.is_null() {
            self.output_register_transfer(info, unmaterialized);
        }
    }

    pub unsafe fn get_materialized_equivalent_not_accumulator(&self, info: Ptr<RegisterInfo>) -> Ptr<RegisterInfo> {
        if info.materialized() {
            return info;
        }
        let mut result = info.get_materialized_equivalent_other_than(self.accumulator);
        if result.is_null() {
            self.materialize(info);
            result = info;
        }
        rt::dcheck!(result.register_value().ne(self.accumulator));
        result
    }

    pub unsafe fn materialize(&self, info: Ptr<RegisterInfo>) {
        if !info.materialized() {
            let materialized = info.get_materialized_equivalent();
            rt::dcheck!(!materialized.is_null());
            self.output_register_transfer(materialized, info);
        }
    }

    pub unsafe fn add_to_equivalence_set(&self, set_member: Ptr<RegisterInfo>, non_set_member: Ptr<RegisterInfo>) {
        // Equivalence class is now of size >= 2, so we make sure it will be flushed.
        self.push_to_registers_needing_flush(non_set_member);
        non_set_member.add_to_equivalence_set_of(set_member);
    }

    /// Update internal state for register transfer from |input| to |output|
    pub unsafe fn register_transfer(&self, input_info: Ptr<RegisterInfo>, output_info: Ptr<RegisterInfo>) {
        let output_is_observable = self.register_is_observable(output_info.register_value());
        let in_same_equivalence_set = output_info.is_in_same_equivalence_set(input_info);
        if in_same_equivalence_set && (!output_is_observable || output_info.materialized()) {
            // Nothing more to do.
            return;
        }
        // Materialize an alternate in the equivalence set that
        // |output_info| is leaving.
        if output_info.materialized() {
            self.create_materialized_equivalent(output_info);
        }
        // Add |output_info| to new equivalence set.
        if !in_same_equivalence_set {
            self.add_to_equivalence_set(input_info, output_info);
        }
        if output_is_observable {
            // Force store to be emitted when register is observable.
            output_info.set_materialized(false);
            let materialized_info = input_info.get_materialized_equivalent();
            self.output_register_transfer(materialized_info, output_info);
        }
        let input_is_observable = self.register_is_observable(input_info.register_value());
        if input_is_observable {
            // If input is observable by the debugger, mark all other temporaries
            // registers as unmaterialized so that this register is used in preference.
            input_info.mark_temporaries_as_unmaterialized(self.temporary_base);
        }
    }

    /// Prepares |reg| for being used as an output operand.
    pub unsafe fn prepare_output_register(&self, reg: Register) {
        let reg_info = self.get_register_info(reg);
        if reg_info.materialized() {
            self.create_materialized_equivalent(reg_info);
        }
        reg_info.move_to_new_equivalence_set(
            self.next_equivalence_id(),
            MaterializedInfo::Materialized,
            ResetVariableHint::Reset,
        );
        self.m().max_register_index = self.max_register_index.max(reg_info.register_value().index());
    }

    /// Prepares registers in |reg_list| for being used as an output operand.
    pub unsafe fn prepare_output_register_list(&self, reg_list: RegisterList) {
        let start_index = reg_list.first_register().index();
        for i in 0..reg_list.register_count() {
            let current = Register::new(start_index.wrapping_add(i));
            self.prepare_output_register(current);
        }
    }

    /// Returns an equivalent register to |reg| to be used as an input operand.
    pub unsafe fn get_input_register(&self, reg: Register) -> Register {
        let reg_info = self.get_register_info(reg);
        if reg_info.materialized() {
            reg
        } else {
            let equivalent_info = self.get_materialized_equivalent_not_accumulator(reg_info);
            equivalent_info.register_value()
        }
    }

    /// Returns an equivalent register list to |reg_list| to be used as an input
    /// operand.
    pub unsafe fn get_input_register_list(&self, reg_list: RegisterList) -> RegisterList {
        if reg_list.register_count() == 1 {
            // If there is only a single register, treat it as a normal input register.
            let reg = self.get_input_register(reg_list.first_register());
            RegisterList::with_register(reg)
        } else {
            let start_index = reg_list.first_register().index();
            for i in 0..reg_list.register_count() {
                let current = Register::new(start_index.wrapping_add(i));
                let input_info = self.get_register_info(current);
                self.materialize(input_info);
            }
            reg_list
        }
    }

    pub unsafe fn grow_register_map(&self, reg: Register) {
        rt::dcheck!(self.register_is_temporary(reg));
        let index = self.get_register_info_table_index(reg);
        if index >= self.register_info_table.size() {
            let new_size = index.wrapping_add(1);
            let old_size = self.register_info_table.size();
            self.register_info_table.resize_usize(new_size);
            for i in old_size..new_size {
                *self.register_info_table.index_mut(i).m() = self.zone().make_register_info(
                    self.register_from_register_info_table_index(i),
                    self.next_equivalence_id(),
                    true,
                    false,
                );
            }
        }
    }

    pub unsafe fn allocate_register(&self, info: Ptr<RegisterInfo>) {
        info.set_allocated(true);
        if !info.materialized() {
            info.move_to_new_equivalence_set(
                self.next_equivalence_id(),
                MaterializedInfo::Materialized,
                ResetVariableHint::Reset,
            );
        }
    }

    /// BytecodeRegisterAllocator::Observer interface.
    pub unsafe fn register_allocate_event(&self, reg: Register) {
        self.allocate_register(self.get_or_create_register_info(reg));
    }

    pub unsafe fn register_list_allocate_event(&self, reg_list: RegisterList) {
        if reg_list.register_count() != 0 {
            let first_index = reg_list.first_register().index();
            self.grow_register_map(Register::new(first_index.wrapping_add(reg_list.register_count()).wrapping_sub(1)));
            for i in 0..reg_list.register_count() {
                self.allocate_register(self.get_register_info(Register::new(first_index.wrapping_add(i))));
            }
        }
    }

    pub unsafe fn register_list_free_event(&self, reg_list: RegisterList) {
        let first_index = reg_list.first_register().index();
        for i in 0..reg_list.register_count() {
            self.get_register_info(Register::new(first_index.wrapping_add(i))).set_allocated(false);
        }
    }

    pub unsafe fn register_free_event(&self, reg: Register) { self.get_register_info(reg).set_allocated(false); }
}
