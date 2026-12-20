// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-regalloc-node-info.h

use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::codegen::register_base::{RegisterBase_Register_16, RegisterBase_XMMRegister_16};
use crate::src::codegen::reglist::{kEmptyDoubleRegList, kEmptyRegList};
use crate::src::codegen::reglist_base::{RegListBase_Register, RegListBase_XMMRegister};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, InstructionOperand, LocationOperand, UnallocatedOperand,
    UnallocatedOperand_BasicPolicy, UnallocatedOperand_ExtendedPolicy, UnallocatedOperand_Lifetime,
};
use crate::src::copies::lib::__utility::exchange::{exchange_259f, exchange_e872};
use crate::src::zone::zone::Zone;

pub const kInvalidNodeId: u32 = 0;

pub const kFirstValidNodeId: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange {
    pub start: u32,
    pub end: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueLocation {
    pub operand_: InstructionOperand,
}

impl ValueLocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { operand_: InstructionOperand::new() } }

    #[inline]
    pub unsafe fn SetUnallocated_i32_ref_i32(this: *mut Self, args: i32, args_2: i32) {
        (*this).operand_ = UnallocatedOperand::new_i32_i32(args, args_2).base;
    }

    #[inline]
    pub unsafe fn SetUnallocated_ExtendedPolicy_ref_i32_ref(
        this: *mut Self,
        args: UnallocatedOperand_ExtendedPolicy,
        args_2: i32,
    ) {
        (*this).operand_ = UnallocatedOperand::new_ExtendedPolicy_i32(args, args_2).base;
    }

    #[inline]
    pub unsafe fn SetUnallocated_BasicPolicy_u32_i32_ref(
        this: *mut Self,
        args: UnallocatedOperand_BasicPolicy,
        args_2: u32,
        args_3: i32,
    ) {
        (*this).operand_ = UnallocatedOperand::new_BasicPolicy(args, args_2 as i32, args_3).base;
    }

    #[inline]
    pub unsafe fn SetUnallocated_ExtendedPolicy_i32_ref(
        this: *mut Self,
        args: UnallocatedOperand_ExtendedPolicy,
        args_2: i32,
    ) {
        (*this).operand_ = UnallocatedOperand::new_ExtendedPolicy_i32(args, args_2).base;
    }

    #[inline]
    pub unsafe fn SetUnallocated_ExtendedPolicy_i8_i32_ref(
        this: *mut Self,
        args: UnallocatedOperand_ExtendedPolicy,
        args_2: i8,
        args_3: i32,
    ) {
        (*this).operand_ = UnallocatedOperand::new_ExtendedPolicy_i32_i32(args, args_2 as i32, args_3).base;
    }

    #[inline]
    pub unsafe fn SetUnallocated_ExtendedPolicy_e1eb(
        this: *mut Self,
        args: UnallocatedOperand_ExtendedPolicy,
        args_2: i8,
        args_3: UnallocatedOperand_Lifetime,
        args_4: i32,
    ) {
        (*this).operand_ =
            UnallocatedOperand::new_ExtendedPolicy_i32_Lifetime_i32(args, args_2 as i32, args_3, args_4).base;
    }

    #[inline]
    pub unsafe fn SetUnallocated_ExtendedPolicy_Lifetime_i32_ref(
        this: *mut Self,
        args: UnallocatedOperand_ExtendedPolicy,
        args_2: UnallocatedOperand_Lifetime,
        args_3: i32,
    ) {
        (*this).operand_ = UnallocatedOperand::new_ExtendedPolicy_Lifetime_i32(args, args_2, args_3).base;
    }

    #[inline]
    pub unsafe fn SetAllocated_AllocatedOperand_ref(this: *mut Self, args: AllocatedOperand) {
        (*this).operand_ = args.base.base;
    }

    #[inline]
    pub unsafe fn SetAllocated_AllocatedOperand(this: *mut Self, args: AllocatedOperand) {
        (*this).operand_ = args.base.base;
    }

    // Only to be used on inputs that inherit allocation.
    #[inline]
    pub unsafe fn InjectLocation(this: *mut Self, location: InstructionOperand) { (*this).operand_ = location; }

    // We use USED_AT_START to indicate that the input will be clobbered.
    #[inline]
    pub unsafe fn Cloberred(this: *mut Self) -> bool {
        UnallocatedOperand::cast_InstructionOperand_ref(&raw const (*this).operand_).IsUsedAtStart()
    }

    #[inline]
    pub unsafe fn AssignedGeneralRegister(this: *const Self) -> Register {
        AllocatedOperand::cast_InstructionOperand_ref(&raw const (*this).operand_).base.GetRegister()
    }

    #[inline]
    pub unsafe fn AssignedDoubleRegister(this: *const Self) -> XMMRegister {
        AllocatedOperand::cast_InstructionOperand_ref(&raw const (*this).operand_).base.GetDoubleRegister()
    }

    #[inline]
    pub unsafe fn IsAnyRegister(this: *const Self) -> bool {
        InstructionOperand::IsAnyRegister(&raw const (*this).operand_)
    }

    #[inline]
    pub unsafe fn IsGeneralRegister(this: *const Self) -> bool {
        InstructionOperand::IsRegister(&raw const (*this).operand_)
    }

    #[inline]
    pub unsafe fn IsDoubleRegister(this: *const Self) -> bool {
        InstructionOperand::IsDoubleRegister(&raw const (*this).operand_)
    }

    #[inline]
    pub unsafe fn operand_const(this: *const Self) -> *const InstructionOperand { &raw const (*this).operand_ }

    #[inline]
    pub unsafe fn operand(this: *mut Self) -> *const InstructionOperand { &raw const (*this).operand_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputLocation {
    pub base: ValueLocation,
    pub next_use_id_: u32,
}

impl InputLocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ValueLocation::new(), next_use_id_: kInvalidNodeId } }

    #[inline]
    pub unsafe fn next_use_id(self) -> u32 { self.next_use_id_ }

    // Used in ValueNode::mark_use
    #[inline]
    pub unsafe fn get_next_use_id_address(this: *mut Self) -> *mut u32 { &raw mut (*this).next_use_id_ }
}

#[inline]
pub unsafe fn GetRegisterHint_Register(hint: *const InstructionOperand) -> Register {
    if (*hint).IsInvalid() {
        return RegisterBase_Register_16::no_reg();
    }
    let operand = UnallocatedOperand::cast_InstructionOperand_ref(hint);
    if operand.HasFixedRegisterPolicy() {
        return RegisterBase_Register_16::from_code(operand.fixed_register_index() as i8);
    }
    RegisterBase_Register_16::no_reg()
}

#[inline]
pub unsafe fn GetRegisterHint_XMMRegister(hint: *const InstructionOperand) -> XMMRegister {
    if (*hint).IsInvalid() {
        return RegisterBase_XMMRegister_16::no_reg();
    }
    let operand = UnallocatedOperand::cast_InstructionOperand_ref(hint);
    if operand.HasFixedFPRegisterPolicy() {
        return RegisterBase_XMMRegister_16::from_code(operand.fixed_register_index() as i8);
    }
    RegisterBase_XMMRegister_16::no_reg()
}

// RegallocNodeInfo holds information about a node during register allocation.
// It stores an (ordered) id for live analysis and the temporary registers
// needed for the node's codegen.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocNodeInfo {
    pub id_: u32,
    pub temporaries_: RegListBase_Register,
    pub double_temporaries_: RegListBase_XMMRegister,
    pub input_locations_: *mut InputLocation,
}

impl RegallocNodeInfo {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, input_count: i32) -> Self {
        let this = Self {
            id_: kInvalidNodeId,
            temporaries_: RegListBase_Register::new(),
            double_temporaries_: RegListBase_XMMRegister::new(),
            input_locations_: Zone::AllocateArray_InputLocation_b9f3(zone, input_count as usize),
        };
        for i in 0..input_count {
            rt::new_at(this.input_locations_.offset(i as isize), InputLocation::new());
        }
        this
    }

    #[inline]
    pub unsafe fn id(self) -> u32 { self.id_ }

    #[inline]
    pub unsafe fn set_id(this: *mut Self, id: u32) { (*this).id_ = id; }

    #[inline]
    pub unsafe fn temporaries_Register(this: *mut Self) -> *mut RegListBase_Register { &raw mut (*this).temporaries_ }

    #[inline]
    pub unsafe fn temporaries_XMMRegister(this: *mut Self) -> *mut RegListBase_XMMRegister {
        &raw mut (*this).double_temporaries_
    }

    #[inline]
    pub unsafe fn general_temporaries(this: *mut Self) -> *mut RegListBase_Register { Self::temporaries_Register(this) }

    #[inline]
    pub unsafe fn double_temporaries(this: *mut Self) -> *mut RegListBase_XMMRegister {
        Self::temporaries_XMMRegister(this)
    }

    #[inline]
    pub unsafe fn input_location(this: *mut Self, index: i32) -> *mut InputLocation {
        (*this).input_locations_.offset(index as isize)
    }
}

// RegallocValueNodeInfo extends RegallocNodeInfo with information specific to
// ValueNodes. This includes the live range of the value, its location
// (registers, stack, or constant). It also stores temporary data and hints for
// the register allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocValueNodeInfo {
    pub base: RegallocNodeInfo,
    pub end_id_: u32,
    pub next_use_: u32,
    pub representation_: MachineRepresentation,
    // Pointer to the current last use's next_use_id field. Most of the time
    // this will be a pointer to an Input's next_use_id_ field, but it's
    // initialized to this node's next_use_ to track the first use.
    pub last_uses_next_use_id_: *mut u32,
    // TODO(victorgomes): These have the location of the node?
    pub result_: ValueLocation,
    pub registers_with_result_: RegListBase_Register,
    pub hint_: InstructionOperand,
}

impl RegallocValueNodeInfo {
    #[inline(always)]
    pub unsafe fn spill_(&self) -> *mut InstructionOperand {
        (&raw const *self as *mut u8).add(32) as *mut InstructionOperand
    }

    #[inline(always)]
    pub unsafe fn double_registers_with_result_(&self) -> *mut RegListBase_XMMRegister {
        (&raw const *self as *mut u8).add(48) as *mut RegListBase_XMMRegister
    }
}

impl RegallocValueNodeInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, input_count: i32, representation: MachineRepresentation) {
        *(this as *mut RegallocNodeInfo) = RegallocNodeInfo::new(zone, input_count);
        (*this).end_id_ = kInvalidNodeId;
        (*this).next_use_ = kInvalidNodeId;
        (*this).representation_ = representation;
        (*this).last_uses_next_use_id_ = &raw mut (*this).next_use_;
        (*this).result_ = ValueLocation::new();
        (*this).hint_ = InstructionOperand::new();
        if Self::use_double_register(this) {
            *(*this).double_registers_with_result_() = kEmptyDoubleRegList;
        } else {
            (*this).registers_with_result_ = kEmptyRegList;
        }
    }

    // Called by the LiveRangeAndNextUseProcessor to update the node live range.
    #[inline]
    pub unsafe fn record_next_use(this: *mut Self, id: u32, input_location: *mut InputLocation) {
        (*this).end_id_ = id;
        *(*this).last_uses_next_use_id_ = id;
        (*this).last_uses_next_use_id_ = InputLocation::get_next_use_id_address(input_location);
    }

    #[inline]
    pub unsafe fn has_valid_live_range(this: *const Self) -> bool { (*this).end_id_ != kInvalidNodeId }

    #[inline]
    pub unsafe fn live_range(this: *const Self) -> LiveRange {
        LiveRange { start: (*this).base.id_, end: (*this).end_id_ }
    }

    // The following methods should only be used during register allocation, to
    // mark the _current_ state according to the register allocator.
    #[inline]
    pub unsafe fn advance_next_use(this: *mut Self, use_: u32) { (*this).next_use_ = use_; }

    #[inline]
    pub unsafe fn current_next_use(this: *const Self) -> u32 { (*this).next_use_ }

    #[inline]
    pub unsafe fn has_no_more_uses(this: *const Self) -> bool { (*this).next_use_ == kInvalidNodeId }

    #[inline]
    pub unsafe fn is_loadable(this: *const Self) -> bool {
        (*(*this).spill_()).IsConstant() || InstructionOperand::IsAnyStackSlot((*this).spill_())
    }

    #[inline]
    pub unsafe fn is_spilled(this: *const Self) -> bool { InstructionOperand::IsAnyStackSlot((*this).spill_()) }

    #[inline]
    pub unsafe fn loadable_slot(this: *const Self) -> InstructionOperand { *(*this).spill_() }

    #[inline]
    pub unsafe fn spill_slot(this: *const Self) -> AllocatedOperand {
        AllocatedOperand::cast_InstructionOperand_ref(&Self::loadable_slot(this))
    }

    #[inline]
    pub unsafe fn Spill(this: *mut Self, operand: AllocatedOperand) { *(*this).spill_() = operand.base.base; }

    #[inline]
    pub unsafe fn SetNoSpill(this: *mut Self) { *(*this).spill_() = InstructionOperand::new(); }

    #[inline]
    pub unsafe fn SetConstantLocation(this: *mut Self) {
        *(*this).spill_() = ConstantOperand::new(
            UnallocatedOperand::cast_InstructionOperand_ref(ValueLocation::operand(Self::result(this)))
                .virtual_register(),
        )
        .base;
    }

    #[inline]
    pub unsafe fn AddRegister(this: *mut Self, reg: Register) {
        RegListBase_Register::set(&raw mut (*this).registers_with_result_, reg);
    }

    #[inline]
    pub unsafe fn AddRegister_XMMRegister(this: *mut Self, reg: XMMRegister) {
        RegListBase_XMMRegister::set((*this).double_registers_with_result_(), reg);
    }

    #[inline]
    pub unsafe fn RemoveRegister(this: *mut Self, reg: Register) {
        RegListBase_Register::clear(&raw mut (*this).registers_with_result_, reg);
    }

    #[inline]
    pub unsafe fn RemoveRegister_XMMRegister(this: *mut Self, reg: XMMRegister) {
        RegListBase_XMMRegister::clear((*this).double_registers_with_result_(), reg);
    }

    #[inline]
    pub unsafe fn num_registers(this: *const Self) -> i32 {
        if Self::use_double_register(this) {
            return (*(*this).double_registers_with_result_()).Count() as i32;
        }
        (*this).registers_with_result_.Count() as i32
    }

    #[inline]
    pub unsafe fn has_register(this: *const Self) -> bool {
        if Self::use_double_register(this) {
            return (*(*this).double_registers_with_result_()).op_ne(kEmptyDoubleRegList);
        }
        (*this).registers_with_result_.op_ne(kEmptyRegList)
    }

    #[inline]
    pub unsafe fn result_registers_Register(this: *mut Self) -> RegListBase_Register { (*this).registers_with_result_ }

    #[inline]
    pub unsafe fn result_registers_XMMRegister(this: *mut Self) -> RegListBase_XMMRegister {
        *(*this).double_registers_with_result_()
    }

    #[inline]
    pub unsafe fn result(this: *mut Self) -> *mut ValueLocation { &raw mut (*this).result_ }

    #[inline]
    pub unsafe fn allocation(this: *const Self) -> InstructionOperand {
        if Self::has_register(this) {
            return AllocatedOperand::new(
                LocationOperand::REGISTER,
                (*this).representation_,
                Self::FirstRegisterCode(this),
            )
            .base
            .base;
        }
        rt::check!(Self::is_loadable(this), V8_Fatal, c"is_loadable()");
        Self::loadable_slot(this)
    }

    #[inline]
    pub unsafe fn has_hint(this: *mut Self) -> bool { !(*this).hint_.IsInvalid() }

    #[inline]
    pub unsafe fn clear_hint(this: *mut Self) { (*this).hint_ = InstructionOperand::new(); }

    #[inline]
    pub unsafe fn set_hint(this: *mut Self, hint: InstructionOperand) { (*this).hint_ = hint; }

    #[inline]
    pub unsafe fn hint(this: *const Self) -> *const InstructionOperand { &raw const (*this).hint_ }

    #[inline]
    pub unsafe fn GetRegisterHint_Register(this: *mut Self) -> Register {
        GetRegisterHint_Register(&raw const (*this).hint_)
    }

    #[inline]
    pub unsafe fn GetRegisterHint_XMMRegister(this: *mut Self) -> XMMRegister {
        GetRegisterHint_XMMRegister(&raw const (*this).hint_)
    }

    #[inline]
    pub unsafe fn use_double_register(this: *const Self) -> bool {
        (*this).representation_ == machine_representation::kFloat64
    }

    #[inline]
    pub unsafe fn FirstRegisterCode(this: *const Self) -> i32 {
        if Self::use_double_register(this) {
            return (*(*this).double_registers_with_result_()).first().base.code() as i32;
        }
        (*this).registers_with_result_.first().base.code() as i32
    }

    #[inline]
    pub unsafe fn ClearRegisters_Register(this: *mut Self) -> RegListBase_Register {
        exchange_e872(&raw mut (*this).registers_with_result_, kEmptyRegList)
    }

    #[inline]
    pub unsafe fn ClearRegisters_XMMRegister(this: *mut Self) -> RegListBase_XMMRegister {
        exchange_259f((*this).double_registers_with_result_(), kEmptyDoubleRegList)
    }
}
