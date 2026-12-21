// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-regalloc-node-info.h

use crate::lib::utility::exchange_2;
use crate::src::base::logging::check;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::reglist::{EMPTY_DOUBLE_REG_LIST, EMPTY_REG_LIST};
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, BasicPolicy, ConstantOperand, ExtendedPolicy, InstructionOperand, LocationKind,
    UnallocatedOperand, UnallocatedOperandLifetime,
};
use crate::src::maglev::maglev_regalloc::{ClearRegisters, RemoveRegister, ResultRegisters};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

pub const INVALID_NODE_ID: u32 = 0;

pub const FIRST_VALID_NODE_ID: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange {
    pub start: u32,
    /// Inclusive.
    pub end: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueLocation {
    pub operand: InstructionOperand,
}

impl ValueLocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { operand: InstructionOperand::new() } }

    #[inline]
    pub unsafe fn set_unallocated<T: Copy>(&self, args: T, args_2: i32)
    where
        UnallocatedOperand: New<T>,
    {
        // DCHECK(operand.is_invalid());
        self.m().operand = <UnallocatedOperand as New<T>>::new(args, args_2).base;
    }

    #[inline]
    pub unsafe fn set_allocated(&self, args: AllocatedOperand) {
        // DCHECK(operand.is_unallocated());
        self.m().operand = args.base.base;
    }

    #[inline]
    pub unsafe fn set_unallocated_u32(&self, args: BasicPolicy, args_2: u32, args_3: i32) {
        // DCHECK(operand.is_invalid());
        self.m().operand = UnallocatedOperand::with_policy_basic_policy(args, args_2 as i32, args_3).base;
    }

    #[inline]
    pub unsafe fn set_unallocated_i8(&self, args: ExtendedPolicy, args_2: i8, args_3: i32) {
        // DCHECK(operand.is_invalid());
        self.m().operand = UnallocatedOperand::with_policy_and_virtual_register(args, args_2 as i32, args_3).base;
    }

    #[inline]
    pub unsafe fn set_unallocated_extended_policy(
        &self,
        args: ExtendedPolicy,
        args_2: i8,
        args_3: UnallocatedOperandLifetime,
        args_4: i32,
    ) {
        // DCHECK(operand.is_invalid());
        self.m().operand =
            UnallocatedOperand::with_policy_and_lifetime_and_index(args, args_2 as i32, args_3, args_4).base;
    }

    #[inline]
    pub unsafe fn set_unallocated_unallocated_operand_lifetime(
        &self,
        args: ExtendedPolicy,
        args_2: UnallocatedOperandLifetime,
        args_3: i32,
    ) {
        // DCHECK(operand.is_invalid());
        self.m().operand = UnallocatedOperand::with_policy_and_lifetime(args, args_2, args_3).base;
    }

    /// Only to be used on inputs that inherit allocation.
    #[inline]
    pub unsafe fn inject_location(&self, location: InstructionOperand) { self.m().operand = location; }

    /// We use USED_AT_START to indicate that the input will be clobbered.
    #[inline]
    // DCHECK(operand.is_unallocated());
    pub unsafe fn cloberred(&self) -> bool {
        UnallocatedOperand::cast_instruction_operand(self.operand.p()).is_used_at_start()
    }

    #[inline]
    // DCHECK(!is_double_register());
    pub unsafe fn assigned_general_register(&self) -> Register {
        AllocatedOperand::cast_instruction_operand(self.operand.p()).get_register()
    }

    #[inline]
    // DCHECK(is_double_register());
    pub unsafe fn assigned_double_register(&self) -> XMMRegister {
        AllocatedOperand::cast_instruction_operand(self.operand.p()).get_double_register()
    }

    #[inline]
    pub unsafe fn is_any_register(&self) -> bool { self.operand.is_any_register() }

    #[inline]
    pub unsafe fn is_general_register(&self) -> bool { self.operand.is_register() }

    #[inline]
    pub unsafe fn is_double_register(&self) -> bool { self.operand.is_double_register() }

    #[inline]
    pub unsafe fn operand(&self) -> Ptr<InstructionOperand> { self.operand.p() }

    #[inline]
    pub unsafe fn operand_mut(&self) -> Ptr<InstructionOperand> { self.operand.p() }
}

pub trait New<T>: Sized {
    unsafe fn new(policy: T, virtual_register: i32) -> UnallocatedOperand;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputLocation {
    pub base: ValueLocation,
    pub next_use_id: u32,
}

rt::derives!(InputLocation, base: ValueLocation);

impl InputLocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ValueLocation::new(), next_use_id: INVALID_NODE_ID } }

    #[inline]
    pub unsafe fn next_use_id(self) -> u32 { self.next_use_id }

    /// Used in ValueNode::mark_use
    #[inline]
    pub unsafe fn get_next_use_id_address(&self) -> Ptr<u32> { self.next_use_id.p() }
}

#[inline]
pub unsafe fn get_register_hint_register(hint: Ptr<InstructionOperand>) -> Register {
    if hint.is_invalid() {
        return RegisterBase::no_reg();
    }
    // DCHECK(hint.is_unallocated());
    let operand = UnallocatedOperand::cast_instruction_operand(hint);
    if operand.has_fixed_register_policy() {
        return RegisterBase::from_code(operand.fixed_register_index() as i8);
    }
    RegisterBase::no_reg()
}

#[inline]
pub unsafe fn get_register_hint_xmm_register(hint: Ptr<InstructionOperand>) -> XMMRegister {
    if hint.is_invalid() {
        return RegisterBase::no_reg();
    }
    // DCHECK(hint.is_unallocated());
    let operand = UnallocatedOperand::cast_instruction_operand(hint);
    if operand.has_fixed_fp_register_policy() {
        return RegisterBase::from_code(operand.fixed_register_index() as i8);
    }
    RegisterBase::no_reg()
}

rt::forward!(Ptr<InstructionOperand> as GetRegisterHint<Register>: get_register_hint(hint: Self) -> Register = get_register_hint_register);
rt::forward!(Ptr<InstructionOperand> as GetRegisterHint<XMMRegister>: get_register_hint(hint: Self) -> XMMRegister = get_register_hint_xmm_register);

/// RegallocNodeInfo holds information about a node during register allocation.
/// It stores an (ordered) id for live analysis and the temporary registers
/// needed for the node's codegen.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocNodeInfo {
    pub id: u32,
    pub temporaries: RegListBase<Register>,
    pub double_temporaries: RegListBase<XMMRegister>,
    pub input_locations: Ptr<InputLocation>,
}

impl RegallocNodeInfo {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, input_count: i32) -> Self {
        let this = Self {
            id: INVALID_NODE_ID,
            temporaries: RegListBase::new(),
            double_temporaries: RegListBase::new(),
            input_locations: zone.allocate_array::<InputLocation>(input_count as usize),
        };
        for i in 0..input_count {
            rt::new_at(this.input_locations.offset(i as isize), InputLocation::new());
        }
        this
    }

    #[inline]
    pub unsafe fn id(self) -> u32 { self.id }

    #[inline]
    pub unsafe fn set_id(&self, id: u32) {
        rt::dcheck!(self.id == INVALID_NODE_ID);
        rt::dcheck!(id != INVALID_NODE_ID);
        self.m().id = id;
    }

    #[inline]
    pub unsafe fn temporaries_register(&self) -> Ptr<RegListBase<Register>> { self.temporaries.p() }

    #[inline]
    pub unsafe fn temporaries_xmm_register(&self) -> Ptr<RegListBase<XMMRegister>> { self.double_temporaries.p() }

    #[inline]
    pub unsafe fn general_temporaries(&self) -> Ptr<RegListBase<Register>> { self.temporaries_register() }

    #[inline]
    pub unsafe fn double_temporaries(&self) -> Ptr<RegListBase<XMMRegister>> { self.temporaries_xmm_register() }

    #[inline]
    // DCHECK_GE(index, 0);
    // DCHECK_LT(index, input_count);
    pub unsafe fn input_location(&self, index: i32) -> Ptr<InputLocation> {
        self.input_locations.offset(index as isize)
    }
}

/// RegallocValueNodeInfo extends RegallocNodeInfo with information specific to
/// ValueNodes. This includes the live range of the value, its location
/// (registers, stack, or constant). It also stores temporary data and hints for
/// the register allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocValueNodeInfo {
    pub base: RegallocNodeInfo,
    pub end_id: u32,
    pub next_use: u32,
    pub representation: MachineRepresentation,
    /// Only used by LiveRangeAndNextUseProcessor.
    pub loop_use_index: u32,
    /// Pointer to the current last use's next_use_id field. Most of the time
    /// this will be a pointer to an Input's next_use_id field, but it's
    /// initialized to this node's next_use to track the first use.
    /// Only used by LiveRangeAndNextUseProcessor.
    pub last_uses_next_use_id: Ptr<u32>,
    /// TODO(victorgomes): These have the location of the node?
    pub result: ValueLocation,
    pub registers_with_result: RegListBase<Register>,
    pub hint: InstructionOperand,
}

impl RegallocValueNodeInfo {
    /// Only used by RegAlloc.
    #[inline(always)]
    pub unsafe fn spill_value(&self) -> Ptr<InstructionOperand> {
        Ptr::new(&raw const self.last_uses_next_use_id as *mut InstructionOperand)
    }

    #[inline(always)]
    pub unsafe fn double_registers_with_result(&self) -> Ptr<RegListBase<XMMRegister>> {
        Ptr::new(&raw const self.registers_with_result as *mut RegListBase<XMMRegister>)
    }
}

rt::derives!(RegallocValueNodeInfo, base: RegallocNodeInfo);

impl RegallocValueNodeInfo {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, input_count: i32, representation: MachineRepresentation) {
        *self.p().cast::<RegallocNodeInfo>().m() = RegallocNodeInfo::new(zone, input_count);
        self.m().end_id = INVALID_NODE_ID;
        self.m().next_use = INVALID_NODE_ID;
        self.m().representation = representation;
        self.m().loop_use_index = 0;
        self.m().last_uses_next_use_id = self.next_use.p();
        self.m().result = ValueLocation::new();
        self.m().hint = InstructionOperand::new();
        if self.use_double_register() {
            *self.double_registers_with_result().m() = EMPTY_DOUBLE_REG_LIST;
        } else {
            self.m().registers_with_result = EMPTY_REG_LIST;
        }
    }

    /// Called by the LiveRangeAndNextUseProcessor to update the node live range.
    #[inline]
    pub unsafe fn record_next_use(&self, id: u32, input_location: Ptr<InputLocation>) {
        // DCHECK_EQ(state, kLastUse);
        rt::dcheck!(id != INVALID_NODE_ID);
        rt::dcheck!(self.id < id);
        rt::dcheck!(!self.has_valid_live_range() || id >= self.end_id); // range.end);
        self.m().end_id = id;
        *self.last_uses_next_use_id.m() = id;
        self.m().last_uses_next_use_id = input_location.get_next_use_id_address();
        rt::dcheck!(*self.last_uses_next_use_id == INVALID_NODE_ID);
    }

    /// Where the LiveRangeAndNextUseProcessor keeps this node's uses in the
    /// innermost loop around the current node that uses it. Only a guess, which
    /// the reader has to check.
    #[inline]
    pub unsafe fn loop_use_index(&self) -> u32 { self.loop_use_index }

    #[inline]
    pub unsafe fn set_loop_use_index(&self, index: u32) { self.m().loop_use_index = index; }

    #[inline]
    pub unsafe fn has_valid_live_range(&self) -> bool { self.end_id != INVALID_NODE_ID }

    #[inline]
    pub unsafe fn live_range(&self) -> LiveRange { LiveRange { start: self.id, end: self.end_id } }

    /// The following methods should only be used during register allocation, to
    /// mark the _current_ state according to the register allocator.
    #[inline]
    pub unsafe fn advance_next_use(&self, use_: u32) { self.m().next_use = use_; }

    #[inline]
    pub unsafe fn current_next_use(&self) -> u32 { self.next_use }

    #[inline]
    pub unsafe fn has_no_more_uses(&self) -> bool { self.next_use == INVALID_NODE_ID }

    #[inline]
    // DCHECK_EQ(state, kSpill);
    pub unsafe fn is_loadable(&self) -> bool {
        self.spill_value().is_constant() || self.spill_value().is_any_stack_slot()
    }

    #[inline]
    // DCHECK_EQ(state, kSpill);
    pub unsafe fn is_spilled(&self) -> bool { self.spill_value().is_any_stack_slot() }

    #[inline]
    // DCHECK_EQ(state, kSpill);
    // DCHECK(is_loadable());
    pub unsafe fn loadable_slot(&self) -> InstructionOperand { *self.spill_value() }

    #[inline]
    // DCHECK(is_spilled());
    pub unsafe fn spill_slot(&self) -> AllocatedOperand {
        AllocatedOperand::cast_instruction_operand(Ptr::to(&mut self.loadable_slot()))
    }

    #[inline]
    pub unsafe fn spill(&self, operand: AllocatedOperand) {
        rt::dcheck!(InstructionOperand::is_any_stack_slot(&operand));
        *self.spill_value().m() = operand.base.base;
        rt::dcheck!(self.spill_value().is_any_stack_slot());
    }

    #[inline]
    pub unsafe fn set_no_spill(&self) { *self.spill_value().m() = InstructionOperand::new(); }

    #[inline]
    pub unsafe fn set_constant_location(&self) {
        *self.spill_value().m() = ConstantOperand::new(
            UnallocatedOperand::cast_instruction_operand(self.result().operand_mut()).virtual_register(),
        )
        .base;
    }

    #[inline]
    pub unsafe fn add_register(&self, reg: Register) {
        rt::dcheck!(!self.use_double_register());
        self.registers_with_result.set(reg);
    }

    #[inline]
    pub unsafe fn add_register_xmm_register(&self, reg: XMMRegister) {
        rt::dcheck!(self.use_double_register());
        self.double_registers_with_result().set(reg);
    }

    #[inline]
    pub unsafe fn remove_register(&self, reg: Register) {
        rt::dcheck!(!self.use_double_register());
        self.registers_with_result.clear(reg);
    }

    #[inline]
    pub unsafe fn remove_register_xmm_register(&self, reg: XMMRegister) {
        rt::dcheck!(self.use_double_register());
        self.double_registers_with_result().clear(reg);
    }

    #[inline]
    pub unsafe fn num_registers(&self) -> i32 {
        if self.use_double_register() {
            return self.double_registers_with_result().count() as i32;
        }
        self.registers_with_result.count() as i32
    }

    #[inline]
    pub unsafe fn has_register(&self) -> bool {
        if self.use_double_register() {
            return (*self.double_registers_with_result()).ne(EMPTY_DOUBLE_REG_LIST);
        }
        self.registers_with_result.ne(EMPTY_REG_LIST)
    }

    #[inline]
    // DCHECK(!use_double_register());
    pub unsafe fn result_registers_register(&self) -> RegListBase<Register> { self.registers_with_result }

    #[inline]
    // DCHECK(use_double_register());
    pub unsafe fn result_registers_xmm_register(&self) -> RegListBase<XMMRegister> {
        *self.double_registers_with_result()
    }

    #[inline]
    pub unsafe fn result(&self) -> Ptr<ValueLocation> { self.result.p() }

    #[inline]
    pub unsafe fn allocation(&self) -> InstructionOperand {
        if self.has_register() {
            return AllocatedOperand::new(LocationKind::REGISTER, self.representation, self.first_register_code())
                .base
                .base;
        }
        check!(self.is_loadable(), c"is_loadable()");
        self.loadable_slot()
    }

    #[inline]
    pub unsafe fn has_hint(&self) -> bool { !self.hint.is_invalid() }

    #[inline]
    pub unsafe fn clear_hint(&self) { self.m().hint = InstructionOperand::new(); }

    #[inline]
    pub unsafe fn set_hint(&self, hint: InstructionOperand) { self.m().hint = hint; }

    #[inline]
    // DCHECK(hint.is_invalid() || hint.is_unallocated());
    pub unsafe fn hint(&self) -> Ptr<InstructionOperand> { self.hint.p() }

    #[inline]
    pub unsafe fn get_register_hint<RegisterT: Copy>(&self) -> RegisterT
    where
        Ptr<InstructionOperand>: GetRegisterHint<RegisterT>,
    {
        <Ptr<InstructionOperand> as GetRegisterHint<RegisterT>>::get_register_hint(self.hint.p())
    }

    #[inline]
    pub unsafe fn use_double_register(&self) -> bool { matches!(self.representation, MachineRepresentation::Float64) }

    #[inline]
    pub unsafe fn first_register_code(&self) -> i32 {
        if self.use_double_register() {
            return self.double_registers_with_result().first().code() as i32;
        }
        self.registers_with_result.first().code() as i32
    }
}

rt::forward!(RegallocValueNodeInfo as RemoveRegister<Register>: remove_register(&self, reg: Register) = Self::remove_register);
rt::forward!(RegallocValueNodeInfo as RemoveRegister<XMMRegister>: remove_register(&self, reg: XMMRegister) = Self::remove_register_xmm_register);
rt::forward!(RegallocValueNodeInfo as ResultRegisters<Register>: result_registers(&self) -> RegListBase<Register> = Self::result_registers_register);
rt::forward!(RegallocValueNodeInfo as ResultRegisters<XMMRegister>: result_registers(&self) -> RegListBase<XMMRegister> = Self::result_registers_xmm_register);

pub trait GetRegisterHint<RegisterT>: Sized {
    unsafe fn get_register_hint(hint: Ptr<InstructionOperand>) -> RegisterT;
}

impl RegallocValueNodeInfo {
    #[inline]
    // DCHECK(!use_double_register());
    pub unsafe fn clear_registers(&self) -> RegListBase<Register> {
        exchange_2(self.registers_with_result.p(), EMPTY_REG_LIST)
    }
}

rt::forward!(RegallocValueNodeInfo as ClearRegisters<Register>: clear_registers(&self) -> RegListBase<Register> = Self::clear_registers);

impl RegallocValueNodeInfo {
    #[inline]
    // DCHECK(use_double_register());
    pub unsafe fn clear_registers_xmm_register(&self) -> RegListBase<XMMRegister> {
        exchange_2(self.double_registers_with_result(), EMPTY_DOUBLE_REG_LIST)
    }
}

rt::forward!(RegallocValueNodeInfo as ClearRegisters<XMMRegister>: clear_registers(&self) -> RegListBase<XMMRegister> = Self::clear_registers_xmm_register);
