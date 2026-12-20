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
    AllocatedOperand, BasicPolicy, ConstantOperand, ExtendedPolicy, InstructionOperand, LocationKind, New,
    UnallocatedOperand, UnallocatedOperandLifetime,
};
use crate::src::zone::zone::Zone;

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
    pub unsafe fn set_unallocated<T: Copy>(this: *mut Self, args: T, args_2: i32)
    where
        UnallocatedOperand: New<T>,
    {
        (*this).operand = <UnallocatedOperand as New<T>>::new(args, args_2).base;
    }

    #[inline]
    pub unsafe fn set_allocated(this: *mut Self, args: AllocatedOperand) { (*this).operand = args.base.base; }

    #[inline]
    pub unsafe fn set_unallocated_u32(this: *mut Self, args: BasicPolicy, args_2: u32, args_3: i32) {
        (*this).operand = UnallocatedOperand::with_policy_basic_policy(args, args_2 as i32, args_3).base;
    }

    #[inline]
    pub unsafe fn set_unallocated_i8(this: *mut Self, args: ExtendedPolicy, args_2: i8, args_3: i32) {
        (*this).operand = UnallocatedOperand::with_policy_and_virtual_register(args, args_2 as i32, args_3).base;
    }

    #[inline]
    pub unsafe fn set_unallocated_extended_policy(
        this: *mut Self,
        args: ExtendedPolicy,
        args_2: i8,
        args_3: UnallocatedOperandLifetime,
        args_4: i32,
    ) {
        (*this).operand =
            UnallocatedOperand::with_policy_and_lifetime_and_index(args, args_2 as i32, args_3, args_4).base;
    }

    #[inline]
    pub unsafe fn set_unallocated_unallocated_operand_lifetime(
        this: *mut Self,
        args: ExtendedPolicy,
        args_2: UnallocatedOperandLifetime,
        args_3: i32,
    ) {
        (*this).operand = UnallocatedOperand::with_policy_and_lifetime(args, args_2, args_3).base;
    }

    /// Only to be used on inputs that inherit allocation.
    #[inline]
    pub unsafe fn inject_location(this: *mut Self, location: InstructionOperand) { (*this).operand = location; }

    /// We use USED_AT_START to indicate that the input will be clobbered.
    #[inline]
    pub unsafe fn cloberred(this: *mut Self) -> bool {
        UnallocatedOperand::cast_instruction_operand(&raw const (*this).operand).is_used_at_start()
    }

    #[inline]
    pub unsafe fn assigned_general_register(this: *const Self) -> Register {
        AllocatedOperand::cast_instruction_operand(&raw const (*this).operand).base.get_register()
    }

    #[inline]
    pub unsafe fn assigned_double_register(this: *const Self) -> XMMRegister {
        AllocatedOperand::cast_instruction_operand(&raw const (*this).operand).base.get_double_register()
    }

    #[inline]
    pub unsafe fn is_any_register(this: *const Self) -> bool {
        InstructionOperand::is_any_register(&raw const (*this).operand)
    }

    #[inline]
    pub unsafe fn is_general_register(this: *const Self) -> bool {
        InstructionOperand::is_register(&raw const (*this).operand)
    }

    #[inline]
    pub unsafe fn is_double_register(this: *const Self) -> bool {
        InstructionOperand::is_double_register(&raw const (*this).operand)
    }

    #[inline]
    pub unsafe fn operand(this: *const Self) -> *const InstructionOperand { &raw const (*this).operand }

    #[inline]
    pub unsafe fn operand_mut(this: *mut Self) -> *const InstructionOperand { &raw const (*this).operand }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputLocation {
    pub base: ValueLocation,
    pub next_use_id: u32,
}

impl InputLocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ValueLocation::new(), next_use_id: INVALID_NODE_ID } }

    #[inline]
    pub unsafe fn next_use_id(self) -> u32 { self.next_use_id }

    /// Used in ValueNode::mark_use
    #[inline]
    pub unsafe fn get_next_use_id_address(this: *mut Self) -> *mut u32 { &raw mut (*this).next_use_id }
}

pub trait GetRegisterHint<RegisterT>: Sized {
    unsafe fn get_register_hint(hint: *const InstructionOperand) -> RegisterT;
}

#[inline]
pub unsafe fn get_register_hint_register(hint: *const InstructionOperand) -> Register {
    if (*hint).is_invalid() {
        return RegisterBase::<Register>::no_reg();
    }
    let operand = UnallocatedOperand::cast_instruction_operand(hint);
    if operand.has_fixed_register_policy() {
        return RegisterBase::<Register>::from_code(operand.fixed_register_index() as i8);
    }
    RegisterBase::<Register>::no_reg()
}

#[inline]
pub unsafe fn get_register_hint_xmm_register(hint: *const InstructionOperand) -> XMMRegister {
    if (*hint).is_invalid() {
        return RegisterBase::<XMMRegister>::no_reg();
    }
    let operand = UnallocatedOperand::cast_instruction_operand(hint);
    if operand.has_fixed_fp_register_policy() {
        return RegisterBase::<XMMRegister>::from_code(operand.fixed_register_index() as i8);
    }
    RegisterBase::<XMMRegister>::no_reg()
}

impl GetRegisterHint<Register> for *const InstructionOperand {
    #[inline(always)]
    unsafe fn get_register_hint(hint: Self) -> Register { get_register_hint_register(hint) }
}

impl GetRegisterHint<XMMRegister> for *const InstructionOperand {
    #[inline(always)]
    unsafe fn get_register_hint(hint: Self) -> XMMRegister { get_register_hint_xmm_register(hint) }
}

/// RegallocNodeInfo holds information about a node during register allocation.
/// It stores an (ordered) id for live analysis and the temporary registers
/// needed for the node's codegen.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocNodeInfo {
    pub id: u32,
    pub temporaries: RegListBase<Register>,
    pub double_temporaries: RegListBase<XMMRegister>,
    pub input_locations: *mut InputLocation,
}

impl RegallocNodeInfo {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, input_count: i32) -> Self {
        let this = Self {
            id: INVALID_NODE_ID,
            temporaries: RegListBase::<Register>::new(),
            double_temporaries: RegListBase::<XMMRegister>::new(),
            input_locations: Zone::allocate_array::<InputLocation>(zone, input_count as usize),
        };
        for i in 0..input_count {
            rt::new_at(this.input_locations.offset(i as isize), InputLocation::new());
        }
        this
    }

    #[inline]
    pub unsafe fn id(self) -> u32 { self.id }

    #[inline]
    pub unsafe fn set_id(this: *mut Self, id: u32) { (*this).id = id; }

    #[inline]
    pub unsafe fn temporaries_register(this: *mut Self) -> *mut RegListBase<Register> { &raw mut (*this).temporaries }

    #[inline]
    pub unsafe fn temporaries_xmm_register(this: *mut Self) -> *mut RegListBase<XMMRegister> {
        &raw mut (*this).double_temporaries
    }

    #[inline]
    pub unsafe fn general_temporaries(this: *mut Self) -> *mut RegListBase<Register> {
        Self::temporaries_register(this)
    }

    #[inline]
    pub unsafe fn double_temporaries(this: *mut Self) -> *mut RegListBase<XMMRegister> {
        Self::temporaries_xmm_register(this)
    }

    #[inline]
    pub unsafe fn input_location(this: *mut Self, index: i32) -> *mut InputLocation {
        (*this).input_locations.offset(index as isize)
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
    /// Pointer to the current last use's next_use_id field. Most of the time
    /// this will be a pointer to an Input's next_use_id field, but it's
    /// initialized to this node's next_use to track the first use.
    /// Only used by LiveRangeAndNextUseProcessor.
    pub last_uses_next_use_id: *mut u32,
    /// TODO(victorgomes): These have the location of the node?
    pub result: ValueLocation,
    pub registers_with_result: RegListBase<Register>,
    pub hint: InstructionOperand,
}

impl RegallocValueNodeInfo {
    /// Only used by RegAlloc.
    #[inline(always)]
    pub unsafe fn spill_value(&self) -> *mut InstructionOperand {
        &raw const self.last_uses_next_use_id as *mut InstructionOperand
    }

    #[inline(always)]
    pub unsafe fn double_registers_with_result(&self) -> *mut RegListBase<XMMRegister> {
        &raw const self.registers_with_result as *mut RegListBase<XMMRegister>
    }
}

impl RegallocValueNodeInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, input_count: i32, representation: MachineRepresentation) {
        *(this as *mut RegallocNodeInfo) = RegallocNodeInfo::new(zone, input_count);
        (*this).end_id = INVALID_NODE_ID;
        (*this).next_use = INVALID_NODE_ID;
        (*this).representation = representation;
        (*this).last_uses_next_use_id = &raw mut (*this).next_use;
        (*this).result = ValueLocation::new();
        (*this).hint = InstructionOperand::new();
        if Self::use_double_register(this) {
            *(*this).double_registers_with_result() = EMPTY_DOUBLE_REG_LIST;
        } else {
            (*this).registers_with_result = EMPTY_REG_LIST;
        }
    }

    /// Called by the LiveRangeAndNextUseProcessor to update the node live range.
    #[inline]
    pub unsafe fn record_next_use(this: *mut Self, id: u32, input_location: *mut InputLocation) {
        (*this).end_id = id;
        *(*this).last_uses_next_use_id = id;
        (*this).last_uses_next_use_id = InputLocation::get_next_use_id_address(input_location);
    }

    #[inline]
    pub unsafe fn has_valid_live_range(this: *const Self) -> bool { (*this).end_id != INVALID_NODE_ID }

    #[inline]
    pub unsafe fn live_range(this: *const Self) -> LiveRange {
        LiveRange { start: (*this).base.id, end: (*this).end_id }
    }

    /// The following methods should only be used during register allocation, to
    /// mark the _current_ state according to the register allocator.
    #[inline]
    pub unsafe fn advance_next_use(this: *mut Self, use_: u32) { (*this).next_use = use_; }

    #[inline]
    pub unsafe fn current_next_use(this: *const Self) -> u32 { (*this).next_use }

    #[inline]
    pub unsafe fn has_no_more_uses(this: *const Self) -> bool { (*this).next_use == INVALID_NODE_ID }

    #[inline]
    pub unsafe fn is_loadable(this: *const Self) -> bool {
        (*(*this).spill_value()).is_constant() || InstructionOperand::is_any_stack_slot((*this).spill_value())
    }

    #[inline]
    pub unsafe fn is_spilled(this: *const Self) -> bool { InstructionOperand::is_any_stack_slot((*this).spill_value()) }

    #[inline]
    pub unsafe fn loadable_slot(this: *const Self) -> InstructionOperand { *(*this).spill_value() }

    #[inline]
    pub unsafe fn spill_slot(this: *const Self) -> AllocatedOperand {
        AllocatedOperand::cast_instruction_operand(&Self::loadable_slot(this))
    }

    #[inline]
    pub unsafe fn spill(this: *mut Self, operand: AllocatedOperand) { *(*this).spill_value() = operand.base.base; }

    #[inline]
    pub unsafe fn set_no_spill(this: *mut Self) { *(*this).spill_value() = InstructionOperand::new(); }

    #[inline]
    pub unsafe fn set_constant_location(this: *mut Self) {
        *(*this).spill_value() = ConstantOperand::new(
            UnallocatedOperand::cast_instruction_operand(ValueLocation::operand_mut(Self::result(this)))
                .virtual_register(),
        )
        .base;
    }

    #[inline]
    pub unsafe fn add_register(this: *mut Self, reg: Register) {
        RegListBase::<Register>::set(&raw mut (*this).registers_with_result, reg);
    }

    #[inline]
    pub unsafe fn add_register_xmm_register(this: *mut Self, reg: XMMRegister) {
        RegListBase::<XMMRegister>::set((*this).double_registers_with_result(), reg);
    }

    #[inline]
    pub unsafe fn remove_register(this: *mut Self, reg: Register) {
        RegListBase::<Register>::clear(&raw mut (*this).registers_with_result, reg);
    }

    #[inline]
    pub unsafe fn remove_register_xmm_register(this: *mut Self, reg: XMMRegister) {
        RegListBase::<XMMRegister>::clear((*this).double_registers_with_result(), reg);
    }

    #[inline]
    pub unsafe fn num_registers(this: *const Self) -> i32 {
        if Self::use_double_register(this) {
            return (*(*this).double_registers_with_result()).count() as i32;
        }
        (*this).registers_with_result.count() as i32
    }

    #[inline]
    pub unsafe fn has_register(this: *const Self) -> bool {
        if Self::use_double_register(this) {
            return (*(*this).double_registers_with_result()).ne(EMPTY_DOUBLE_REG_LIST);
        }
        (*this).registers_with_result.ne(EMPTY_REG_LIST)
    }

    #[inline]
    pub unsafe fn result_registers_register(this: *mut Self) -> RegListBase<Register> { (*this).registers_with_result }

    #[inline]
    pub unsafe fn result_registers_xmm_register(this: *mut Self) -> RegListBase<XMMRegister> {
        *(*this).double_registers_with_result()
    }

    #[inline]
    pub unsafe fn result(this: *mut Self) -> *mut ValueLocation { &raw mut (*this).result }

    #[inline]
    pub unsafe fn allocation(this: *const Self) -> InstructionOperand {
        if Self::has_register(this) {
            return AllocatedOperand::new(
                LocationKind::REGISTER,
                (*this).representation,
                Self::first_register_code(this),
            )
            .base
            .base;
        }
        check!(Self::is_loadable(this), c"is_loadable()");
        Self::loadable_slot(this)
    }

    #[inline]
    pub unsafe fn has_hint(this: *mut Self) -> bool { !(*this).hint.is_invalid() }

    #[inline]
    pub unsafe fn clear_hint(this: *mut Self) { (*this).hint = InstructionOperand::new(); }

    #[inline]
    pub unsafe fn set_hint(this: *mut Self, hint: InstructionOperand) { (*this).hint = hint; }

    #[inline]
    pub unsafe fn hint(this: *const Self) -> *const InstructionOperand { &raw const (*this).hint }

    #[inline]
    pub unsafe fn get_register_hint<RegisterT: Copy>(this: *mut Self) -> RegisterT
    where
        *const InstructionOperand: GetRegisterHint<RegisterT>,
    {
        <*const InstructionOperand as GetRegisterHint<RegisterT>>::get_register_hint(&raw const (*this).hint)
    }

    #[inline]
    pub unsafe fn use_double_register(this: *const Self) -> bool {
        matches!((*this).representation, MachineRepresentation::Float64)
    }

    #[inline]
    pub unsafe fn first_register_code(this: *const Self) -> i32 {
        if Self::use_double_register(this) {
            return (*(*this).double_registers_with_result()).first().base.code() as i32;
        }
        (*this).registers_with_result.first().base.code() as i32
    }
}

pub trait ResultRegisters<T>: Sized {
    unsafe fn result_registers(this: *mut RegallocValueNodeInfo) -> RegListBase<T>;
}

impl ResultRegisters<Register> for RegallocValueNodeInfo {
    #[inline(always)]
    unsafe fn result_registers(this: *mut Self) -> RegListBase<Register> {
        RegallocValueNodeInfo::result_registers_register(this)
    }
}

impl ResultRegisters<XMMRegister> for RegallocValueNodeInfo {
    #[inline(always)]
    unsafe fn result_registers(this: *mut Self) -> RegListBase<XMMRegister> {
        RegallocValueNodeInfo::result_registers_xmm_register(this)
    }
}

pub trait ClearRegisters<T>: Sized {
    unsafe fn clear_registers(this: *mut RegallocValueNodeInfo) -> RegListBase<T>;
}

impl RegallocValueNodeInfo {
    #[inline]
    pub unsafe fn clear_registers(this: *mut Self) -> RegListBase<Register> {
        exchange_2::<RegListBase<Register>>(&raw mut (*this).registers_with_result, EMPTY_REG_LIST)
    }
}

impl ClearRegisters<Register> for RegallocValueNodeInfo {
    #[inline(always)]
    unsafe fn clear_registers(this: *mut Self) -> RegListBase<Register> { RegallocValueNodeInfo::clear_registers(this) }
}

impl RegallocValueNodeInfo {
    #[inline]
    pub unsafe fn clear_registers_xmm_register(this: *mut Self) -> RegListBase<XMMRegister> {
        exchange_2::<RegListBase<XMMRegister>>((*this).double_registers_with_result(), EMPTY_DOUBLE_REG_LIST)
    }
}

impl ClearRegisters<XMMRegister> for RegallocValueNodeInfo {
    #[inline(always)]
    unsafe fn clear_registers(this: *mut Self) -> RegListBase<XMMRegister> {
        RegallocValueNodeInfo::clear_registers_xmm_register(this)
    }
}
