// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-regalloc.cc, src/maglev/maglev-regalloc.h

use std::marker::PhantomData;
use crate::imports::cout;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::map;
use crate::lib::algorithm::{lower_bound_with_comp_2, sort_with_comp_ptr_2, upper_bound};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, ne};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::ranges::eq_iterator;
use crate::lib::utility::swap_mut;
use crate::lib::vector::vector;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_48, BIT_FIELD_SHIFT_50, BitField};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_eq, check_ge, check_gt, unreachable};
use crate::src::base::pointer_with_payload::RegisterState;
use crate::src::base::small_vector::SmallVector;
use crate::src::codegen::reglist_base;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::register_base::{New, RegisterBase, print_register, print_xmm_register};
use crate::src::codegen::reglist_base::{Clear, RegListBase, Set};
use crate::src::codegen::x64::register_x64::{RETURN_REGISTER0, Register, XMMRegister};
use crate::src::common::globals::{DOUBLE_SIZE, SYSTEM_POINTER_SIZE};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, BasicPolicy, ExtendedPolicy, InstructionOperand, LocationKind, UnallocatedOperand,
    print_instruction_operand,
};
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::{to_double_register_value_location, to_register_value_location};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNodeLabel, print_print_node_label};
use crate::src::maglev::maglev_graph_printer::{MaglevPrintingVisitor, OpShl};
use crate::src::maglev::maglev_graph_processor::ProcessingState;
use crate::src::maglev::maglev_interpreter_frame_state::MergePointRegisterState;
use crate::src::maglev::maglev_ir::{
    CheckpointedJump, ConditionalControlNode, ConstInput, ConstantGapMove, ControlNode, EagerDeoptInfo, GapMove, Input,
    InputAllocationPolicy, Jump, JumpLoop, LazyDeoptInfo, NO_VREG, Node, NodeBase, NodeTMixin, Phi, RegisterSnapshot,
    Switch, UnconditionalControlNode, ValueNode, ValueRepresentation, is_double_representation,
};
use crate::src::maglev::maglev_phase::MaglevPhase;
use crate::src::maglev::maglev_regalloc_data::{
    AllocatableRegistersRegister, AllocatableRegistersXMMRegister, RegisterMerge, RegisterStateFlags,
    load_merge_state_value_node,
};
use crate::src::maglev::maglev_regalloc_node_info::{
    GetRegisterHint, InputLocation, RegallocNodeInfo, RegallocValueNodeInfo,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapRegallocLoopInfo};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{eq_2, raw_hash_set_2};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::maglev::maglev_ir::is_constant_node};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocBlockInfo {
    pub loop_info: FlatHashMapRegallocLoopInfo,
}

impl RegallocBlockInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { loop_info: FlatHashMapRegallocLoopInfo::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.loop_info.destroy::<40>(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocLoopInfo {
    /// Hints about which nodes should be in registers or spilled when entering
    /// a loop.
    pub reload_hints: ZoneList<Ptr<ValueNode>>,
    pub spill_hints: ZoneList<Ptr<ValueNode>>,
}

impl RegallocLoopInfo {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        Self { reload_hints: ZoneList::new(0, zone), spill_hints: ZoneList::new(0, zone) }
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.reload_hints.construct_move(other.reload_hints.p());
        self.spill_hints.construct_move(other.spill_hints.p());
    }
}

impl rt::Destroy for RegallocBlockInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegallocBlockInfo) { RegallocBlockInfo::destroy(&*this) }
}

rt::forward!(RegallocLoopInfo as NewWithZone<Ptr<Zone>, false, (), (), (), false>: new(zone: Ptr<Zone>) -> Self = Self::new);

/// Represents the state of the register frame during register allocation,
/// including current register values, and the state of each register.
///
/// Register state encodes two orthogonal concepts:
///
///   1. Used/free registers: Which registers currently hold a valid value,
///   2. Blocked/unblocked registers: Which registers can be modified during the
///      current allocation.
///
/// The combination of these encodes values in different states:
///
///  Free + unblocked: Completely unused registers which can be used for
///                    anything.
///  Used + unblocked: Live values that can be spilled if there is register
///                    pressure.
///  Used + blocked:   Values that are in a register and are used as an input in
///                    the current allocation.
///  Free + blocked:   Unused registers that are reserved as temporaries, or
///                    inputs that will get clobbered during the execution of the
///                    node being allocated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFrameState<RegisterT> {
    pub values: [Ptr<ValueNode>; 16],
    pub free: RegListBase<RegisterT>,
    pub blocked: RegListBase<RegisterT>,
    pub _of: PhantomData<RegisterT>,
}

impl RegisterFrameState<Register> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().free = Self::ALLOCATABLE_REGISTERS;
        self.m().blocked = Self::EMPTY_REG_LIST;
    }

    pub const ALLOCATABLE_REGISTERS: RegListBase<Register> = AllocatableRegistersRegister::REGISTERS;

    pub const EMPTY_REG_LIST: RegListBase<Register> = RegListBase::<Register> { regs: 0, _of: PhantomData };

    #[inline]
    pub unsafe fn empty(&self) -> RegListBase<Register> { Self::EMPTY_REG_LIST }

    #[inline]
    pub unsafe fn used(&self) -> RegListBase<Register> {
        // Only allocatable registers should be free.
        // DCHECK_EQ(free, free & ALLOCATABLE_REGISTERS);
        Self::ALLOCATABLE_REGISTERS.bitxor(self.free)
    }

    #[inline]
    pub unsafe fn for_each_used_register_register(&self, f: impl Fn(Register, Ptr<ValueNode>) + Copy) {
        let range = self.used();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            f(reg, self.get_value(reg));
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn set_value(&self, reg: Register, node: Ptr<ValueNode>) {
        // DCHECK(!free.has(reg));
        // DCHECK(!blocked.has(reg));
        *self.values.p().cast::<Ptr<ValueNode>>().offset(reg.code() as isize).m() = node;
        self.block(reg);
        node.regalloc_info().add_register(reg);
    }

    #[inline]
    pub unsafe fn set_value_without_blocking(&self, reg: Register, node: Ptr<ValueNode>) {
        // DCHECK(!free.has(reg));
        // DCHECK(!blocked.has(reg));
        *self.values.p().cast::<Ptr<ValueNode>>().offset(reg.code() as isize).m() = node;
        node.regalloc_info().add_register(reg);
    }

    #[inline]
    pub unsafe fn get_value(&self, reg: Register) -> Ptr<ValueNode> {
        // DCHECK(!free.has(reg));
        let node = *self.values.p().cast::<Ptr<ValueNode>>().offset(reg.code() as isize);
        // DCHECK_NOT_NULL(node);
        node
    }

    #[inline]
    pub unsafe fn clear_blocked(&self) { self.m().blocked = Self::EMPTY_REG_LIST; }
}

impl RegisterFrameState<XMMRegister> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().free = Self::ALLOCATABLE_REGISTERS;
        self.m().blocked = Self::EMPTY_REG_LIST;
    }

    pub const ALLOCATABLE_REGISTERS: RegListBase<XMMRegister> = AllocatableRegistersXMMRegister::REGISTERS;

    pub const EMPTY_REG_LIST: RegListBase<XMMRegister> = RegListBase::<XMMRegister> { regs: 0, _of: PhantomData };

    #[inline]
    pub unsafe fn empty(&self) -> RegListBase<XMMRegister> { Self::EMPTY_REG_LIST }

    #[inline]
    pub unsafe fn used(&self) -> RegListBase<XMMRegister> {
        // Only allocatable registers should be free.
        // DCHECK_EQ(free, free & ALLOCATABLE_REGISTERS);
        Self::ALLOCATABLE_REGISTERS.bitxor(self.free)
    }

    #[inline]
    pub unsafe fn set_value(&self, reg: XMMRegister, node: Ptr<ValueNode>) {
        // DCHECK(!free.has(reg));
        // DCHECK(!blocked.has(reg));
        *self.values.p().cast::<Ptr<ValueNode>>().offset(reg.code() as isize).m() = node;
        self.block(reg);
        node.regalloc_info().add_register_xmm_register(reg);
    }

    #[inline]
    pub unsafe fn set_value_without_blocking(&self, reg: XMMRegister, node: Ptr<ValueNode>) {
        // DCHECK(!free.has(reg));
        // DCHECK(!blocked.has(reg));
        *self.values.p().cast::<Ptr<ValueNode>>().offset(reg.code() as isize).m() = node;
        node.regalloc_info().add_register_xmm_register(reg);
    }

    #[inline]
    pub unsafe fn get_value(&self, reg: XMMRegister) -> Ptr<ValueNode> {
        // DCHECK(!free.has(reg));
        let node = *self.values.p().cast::<Ptr<ValueNode>>().offset(reg.code() as isize);
        // DCHECK_NOT_NULL(node);
        node
    }

    #[inline]
    pub unsafe fn clear_blocked(&self) { self.m().blocked = Self::EMPTY_REG_LIST; }
}

impl<RegisterT: Copy> RegisterFrameState<RegisterT> {
    #[inline]
    pub unsafe fn free(&self) -> RegListBase<RegisterT> { self.free }

    #[inline]
    pub unsafe fn unblocked_free(&self) -> RegListBase<RegisterT> { self.free.sub(self.blocked) }

    #[inline]
    pub unsafe fn unblocked_free_is_empty(&self) -> bool { self.unblocked_free().is_empty() }

    #[inline]
    pub unsafe fn for_each_used_register(&self, f: Ptr<SpillRegistersClosure>)
    where
        Self: Used<RegisterT> + GetValue<RegisterT>,
        RegisterT: New,
        RegListBase<RegisterT>: Clear<RegisterT>,
    {
        let range = <Self as Used<RegisterT>>::used(self);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            f.call(reg, <Self as GetValue<RegisterT>>::get_value(self, reg));
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn for_each_used_register_print_live_regs_closure(&self, f: Ptr<PrintLiveRegsClosure>)
    where
        Self: Used<RegisterT> + GetValue<RegisterT>,
        RegisterT: New,
        Ptr<ostream>: OpShl<RegisterT>,
        RegListBase<RegisterT>: Clear<RegisterT>,
    {
        let range = <Self as Used<RegisterT>>::used(self);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            f.call(reg, <Self as GetValue<RegisterT>>::get_value(self, reg));
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn for_each_used_register_allocate_node_closure(&self, f: Ptr<AllocateNodeClosure>)
    where
        Self: Used<RegisterT> + GetValue<RegisterT>,
        RegisterT: New,
        RegListBase<RegisterT>: Clear<RegisterT>,
    {
        let range = <Self as Used<RegisterT>>::used(self);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            f.call(reg, <Self as GetValue<RegisterT>>::get_value(self, reg));
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn remove_from_free(&self, reg: RegisterT)
    where
        RegListBase<RegisterT>: Clear<RegisterT>,
    {
        <RegListBase<RegisterT> as Clear<RegisterT>>::clear(&self.free, reg);
    }

    #[inline]
    pub unsafe fn add_to_free(&self, reg: RegisterT)
    where
        RegListBase<RegisterT>: Set<RegisterT>,
    {
        <RegListBase<RegisterT> as Set<RegisterT>>::set(&self.free, reg);
    }

    #[inline]
    pub unsafe fn free_registers_used_by(&self, node: Ptr<ValueNode>)
    where
        RegallocValueNodeInfo: ClearRegisters<RegisterT>,
    {
        let list = <RegallocValueNodeInfo as ClearRegisters<RegisterT>>::clear_registers(&node.regalloc_info());
        // DCHECK_EQ(free & list, EMPTY_REG_LIST);
        self.free.bitor_assign(list);
    }

    #[inline]
    pub unsafe fn blocked(&self) -> RegListBase<RegisterT> { self.blocked }

    #[inline]
    pub unsafe fn block(&self, reg: RegisterT)
    where
        RegListBase<RegisterT>: Set<RegisterT>,
    {
        <RegListBase<RegisterT> as Set<RegisterT>>::set(&self.blocked, reg);
    }

    #[inline]
    pub unsafe fn unblock(&self, reg: RegisterT)
    where
        RegListBase<RegisterT>: Clear<RegisterT>,
    {
        <RegListBase<RegisterT> as Clear<RegisterT>>::clear(&self.blocked, reg);
    }

    pub unsafe fn try_choose_input_register(
        &self,
        node: Ptr<ValueNode>,
        hint: Ptr<InstructionOperand>,
    ) -> InstructionOperand
    where
        RegallocValueNodeInfo: ResultRegisters<RegisterT>,
        Ptr<InstructionOperand>: GetRegisterHint<RegisterT>,
        RegListBase<RegisterT>: Has<RegisterT> + Set<RegisterT>,
        RegisterT: New,
        Ptr<ValueNode>: OperandForNodeRegister<RegisterT>,
    {
        let result_registers =
            <RegallocValueNodeInfo as ResultRegisters<RegisterT>>::result_registers(&node.regalloc_info());
        if result_registers.is_empty() {
            return InstructionOperand::new();
        }
        // Prefer to return an existing blocked register.
        let blocked_result_registers = result_registers.bitand(self.blocked);
        if !blocked_result_registers.is_empty() {
            let mut reg = <Ptr<InstructionOperand> as GetRegisterHint<RegisterT>>::get_register_hint(hint);
            if !<RegListBase<RegisterT> as Has<RegisterT>>::has(&blocked_result_registers, reg) {
                reg = blocked_result_registers.first();
            }
            return <Ptr<ValueNode> as OperandForNodeRegister<RegisterT>>::operand_for_node_register(node, reg)
                .base
                .base;
        }
        let mut reg = result_registers.first();
        self.block(reg);
        <Ptr<ValueNode> as OperandForNodeRegister<RegisterT>>::operand_for_node_register(node, reg).base.base
    }

    pub unsafe fn try_choose_unblocked_input_register(&self, node: Ptr<ValueNode>) -> InstructionOperand
    where
        RegallocValueNodeInfo: ResultRegisters<RegisterT>,
        RegisterT: New,
        RegListBase<RegisterT>: Set<RegisterT>,
        Ptr<ValueNode>: OperandForNodeRegister<RegisterT>,
    {
        let result_excl_blocked =
            <RegallocValueNodeInfo as ResultRegisters<RegisterT>>::result_registers(&node.regalloc_info())
                .sub(self.blocked);
        if result_excl_blocked.is_empty() {
            return InstructionOperand::new();
        }
        let reg = result_excl_blocked.first();
        self.block(reg);
        <Ptr<ValueNode> as OperandForNodeRegister<RegisterT>>::operand_for_node_register(node, reg).base.base
    }

    pub unsafe fn allocate_register(&self, node: Ptr<ValueNode>, hint: Ptr<InstructionOperand>) -> AllocatedOperand
    where
        Ptr<InstructionOperand>: GetRegisterHint<RegisterT>,
        RegListBase<RegisterT>: Has<RegisterT> + Clear<RegisterT>,
        RegisterT: New,
        Self: SetValue<RegisterT>,
        Ptr<ValueNode>: OperandForNodeRegister<RegisterT>,
    {
        // DCHECK(!unblocked_free().is_empty());
        let mut reg = <Ptr<InstructionOperand> as GetRegisterHint<RegisterT>>::get_register_hint(hint);
        if !<RegListBase<RegisterT> as Has<RegisterT>>::has(&self.unblocked_free(), reg) {
            reg = self.unblocked_free().first();
        }
        self.remove_from_free(reg);
        // Allocation succeeded. This might have found an existing allocation.
        // Simply update the state anyway.
        <Self as SetValue<RegisterT>>::set_value(self, reg, node);
        <Ptr<ValueNode> as OperandForNodeRegister<RegisterT>>::operand_for_node_register(node, reg)
    }
}

rt::forward!(RegisterFrameState<Register> as Empty<Register>: empty(&self) -> RegListBase<Register> = Self::empty);
rt::forward!(RegisterFrameState<XMMRegister> as Empty<XMMRegister>: empty(&self) -> RegListBase<XMMRegister> = Self::empty);
rt::forward!(RegisterFrameState<Register> as Used<Register>: used(&self) -> RegListBase<Register> = Self::used);
rt::forward!(RegisterFrameState<XMMRegister> as Used<XMMRegister>: used(&self) -> RegListBase<XMMRegister> = Self::used);

pub trait ClearRegisters<T>: Sized {
    unsafe fn clear_registers(&self) -> RegListBase<T>;
}

rt::forward!(RegisterFrameState<Register> as SetValue<Register>: set_value(&self, reg: Register, node: Ptr<ValueNode>) = Self::set_value);
rt::forward!(RegisterFrameState<XMMRegister> as SetValue<XMMRegister>: set_value(&self, reg: XMMRegister, node: Ptr<ValueNode>) = Self::set_value);
rt::forward!(RegisterFrameState<Register> as GetValue<Register>: get_value(&self, reg: Register) -> Ptr<ValueNode> = Self::get_value);
rt::forward!(RegisterFrameState<XMMRegister> as GetValue<XMMRegister>: get_value(&self, reg: XMMRegister) -> Ptr<ValueNode> = Self::get_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator {
    pub general_registers: RegisterFrameState<Register>,
    pub double_registers: RegisterFrameState<XMMRegister>,
    pub untagged: SpillSlots,
    pub tagged: SpillSlots,
    pub compilation_info: Ptr<MaglevCompilationInfo>,
    pub printing_visitor: unique_ptr<MaglevPrintingVisitor, default_delete<MaglevPrintingVisitor>>,
    pub graph: Ptr<Graph>,
    pub patches: ZoneVector<BlockPatch>,
    pub current_block_id: i32,
    pub node_it: Ptr<Ptr<Node>>,
    /// The current node, whether a Node in the body or the ControlNode.
    pub current_node: Ptr<NodeBase>,
    pub regalloc_info: Ptr<RegallocBlockInfo>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpillSlotInfo {
    pub slot_index: u32,
    pub freed_at_position: u32,
    pub double_slot: bool,
}

impl SpillSlotInfo {
    #[inline]
    pub unsafe fn new(slot_index: u32, freed_at_position: u32, double_slot: bool) -> Self {
        Self { slot_index, freed_at_position, double_slot }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpillSlots {
    pub top: i32,
    /// Sorted from earliest freed_at_position to latest freed_at_position.
    pub free_slots: vector<SpillSlotInfo, allocator<SpillSlotInfo>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockPatch {
    pub diff: isize,
    pub new_node: Ptr<Node>,
}

impl SpillSlots {
    #[inline]
    pub unsafe fn new() -> Self { Self { top: 0, free_slots: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.free_slots.destroy(); }
}

impl StraightForwardRegisterAllocator {
    #[inline]
    pub unsafe fn update_use(&self, input: Input) { self.update_use_value_node(input.node(), input.location()); }

    #[inline]
    pub unsafe fn spill_and_clear_registers_with_registers<RegisterT: Copy>(
        &self,
        registers: Ptr<RegisterFrameState<RegisterT>>,
    ) where
        RegisterFrameState<RegisterT>: Used<RegisterT> + Empty<RegisterT> + GetValue<RegisterT>,
        RegisterT: New,
        RegallocValueNodeInfo: ClearRegisters<RegisterT>,
    {
        self.clear_registers_with_registers_spill(registers);
    }

    pub unsafe fn drop_register_value_at_end<RegisterT: Copy>(&self, reg: RegisterT, force_spill: bool)
    where
        Self: GetRegisterFrameState<RegisterT> + DropRegisterValue<RegisterT>,
        RegListBase<RegisterT>: Clear<RegisterT> + Has<RegisterT> + Set<RegisterT>,
        RegisterFrameState<RegisterT>: GetValue<RegisterT>,
        RegallocValueNodeInfo: RemoveRegister<RegisterT>,
    {
        let list = <Self as GetRegisterFrameState<RegisterT>>::get_register_frame_state(self);
        list.unblock(reg);
        if !<RegListBase<RegisterT> as Has<RegisterT>>::has(&list.free(), reg) {
            let node = <RegisterFrameState<RegisterT> as GetValue<RegisterT>>::get_value(&list, reg);
            // If the register is not live after the current node, just remove its
            // value.
            if self.is_current_node_last_use_of(node) {
                <RegallocValueNodeInfo as RemoveRegister<RegisterT>>::remove_register(&node.regalloc_info(), reg);
            } else {
                <Self as DropRegisterValue<RegisterT>>::drop_register_value(self, list, reg, force_spill);
            }
            list.add_to_free(reg);
        }
    }

    pub unsafe fn clear_registers_with_registers<RegisterT: Copy>(&self, registers: Ptr<RegisterFrameState<RegisterT>>)
    where
        RegisterFrameState<RegisterT>: Used<RegisterT> + Empty<RegisterT> + GetValue<RegisterT>,
        RegisterT: New,
        RegallocValueNodeInfo: ClearRegisters<RegisterT>,
    {
        while <RegisterFrameState<RegisterT> as Used<RegisterT>>::used(&registers)
            .ne(<RegisterFrameState<RegisterT> as Empty<RegisterT>>::empty(&registers))
        {
            let reg = <RegisterFrameState<RegisterT> as Used<RegisterT>>::used(&registers).first();
            let node = <RegisterFrameState<RegisterT> as GetValue<RegisterT>>::get_value(&registers, reg);
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_print_node_label(
                        print_str(self.printing_visitor.os(), c"  clearing registers with ".p()),
                        Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                    ),
                    c"\n".p(),
                );
            }
            registers.free_registers_used_by(node);
            // DCHECK(!registers.used().has(reg));
        }
    }

    pub unsafe fn clear_registers_with_registers_spill<RegisterT: Copy>(
        &self,
        registers: Ptr<RegisterFrameState<RegisterT>>,
    ) where
        RegisterFrameState<RegisterT>: Used<RegisterT> + Empty<RegisterT> + GetValue<RegisterT>,
        RegisterT: New,
        RegallocValueNodeInfo: ClearRegisters<RegisterT>,
    {
        while <RegisterFrameState<RegisterT> as Used<RegisterT>>::used(&registers)
            .ne(<RegisterFrameState<RegisterT> as Empty<RegisterT>>::empty(&registers))
        {
            let reg = <RegisterFrameState<RegisterT> as Used<RegisterT>>::used(&registers).first();
            let node = <RegisterFrameState<RegisterT> as GetValue<RegisterT>>::get_value(&registers, reg);
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_print_node_label(
                        print_str(self.printing_visitor.os(), c"  clearing registers with ".p()),
                        Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                    ),
                    c"\n".p(),
                );
            }
            self.spill(node);
            registers.free_registers_used_by(node);
            // DCHECK(!registers.used().has(reg));
        }
    }

    pub unsafe fn pick_register_to_free<RegisterT: Copy>(&self, reserved: RegListBase<RegisterT>) -> RegisterT
    where
        Self: GetRegisterFrameState<RegisterT>,
        RegisterT: New,
        RegisterFrameState<RegisterT>: Used<RegisterT> + GetValue<RegisterT>,
        RegListBase<RegisterT>: Clear<RegisterT>,
        Ptr<ostream>: OpShl<RegisterT>,
    {
        let registers = <Self as GetRegisterFrameState<RegisterT>>::get_register_frame_state(self);
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(self.printing_visitor.os(), c"  need to free a register... ".p());
        }
        let mut furthest_use: i32 = 0;
        let mut best = RegisterBase::<RegisterT>::no_reg();
        let range = <RegisterFrameState<RegisterT> as Used<RegisterT>>::used(&registers).sub(reserved);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            let value = <RegisterFrameState<RegisterT> as GetValue<RegisterT>>::get_value(&registers, reg);
            // The cheapest register to clear is a register containing a value that's
            // contained in another register as well. Since we found the register while
            // looping over unblocked registers, we can simply use this register.
            if value.regalloc_info().num_registers() > 1 {
                best = reg;
                break;
            }
            let use_ = value.regalloc_info().current_next_use() as i32;
            if use_ > furthest_use {
                furthest_use = use_;
                best = reg;
            }
            begin.inc();
        }
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(
                print_str(
                    <Ptr<ostream> as OpShl<RegisterT>>::op_shl(
                        print_str(self.printing_visitor.os(), c"  chose ".p()),
                        best,
                    ),
                    c" with next use ".p(),
                )
                .shl_i32(furthest_use),
                c"\n".p(),
            );
        }
        best
    }

    pub unsafe fn free_unblocked_register<RegisterT: Copy>(&self, reserved: RegListBase<RegisterT>) -> RegisterT
    where
        Self: GetRegisterFrameState<RegisterT> + DropRegisterValue<RegisterT>,
        RegisterT: New,
        RegisterFrameState<RegisterT>: Used<RegisterT> + GetValue<RegisterT>,
        RegListBase<RegisterT>: Clear<RegisterT> + Set<RegisterT>,
        Ptr<ostream>: OpShl<RegisterT>,
    {
        let registers = <Self as GetRegisterFrameState<RegisterT>>::get_register_frame_state(self);
        let best = self.pick_register_to_free(registers.blocked().bitor(reserved));
        // DCHECK(best.is_valid());
        // DCHECK(!registers.is_blocked(best));
        <Self as DropRegisterValue<RegisterT>>::drop_register_value(self, registers, best, false);
        registers.add_to_free(best);
        best
    }

    pub unsafe fn ensure_free_register_at_end<RegisterT: Copy>(&self, hint: Ptr<InstructionOperand>)
    where
        Self: GetRegisterFrameState<RegisterT> + DropRegisterValue<RegisterT>,
        Ptr<InstructionOperand>: GetRegisterHint<RegisterT>,
        RegListBase<RegisterT>: Has<RegisterT> + Clear<RegisterT> + Set<RegisterT>,
        RegisterFrameState<RegisterT>: GetValue<RegisterT> + Used<RegisterT> + Empty<RegisterT>,
        RegallocValueNodeInfo: RemoveRegister<RegisterT>,
        RegisterT: New,
        Ptr<ostream>: OpShl<RegisterT>,
    {
        let registers = <Self as GetRegisterFrameState<RegisterT>>::get_register_frame_state(self);
        // If we still have free registers, pick one of those.
        if !registers.unblocked_free().is_empty() {
            return;
        }
        // If the current node is a last use of an input, pick a register containing
        // the input. Prefer the hint register if available.
        let hint_reg = <Ptr<InstructionOperand> as GetRegisterHint<RegisterT>>::get_register_hint(hint);
        if !<RegListBase<RegisterT> as Has<RegisterT>>::has(&registers.free(), hint_reg)
            && <RegListBase<RegisterT> as Has<RegisterT>>::has(&registers.blocked(), hint_reg)
            && self.is_current_node_last_use_of(<RegisterFrameState<RegisterT> as GetValue<RegisterT>>::get_value(
                &registers, hint_reg,
            ))
        {
            self.drop_register_value_at_end(hint_reg, false);
            return;
        }
        // Only search in the used-blocked list, since we don't want to assign the
        // result register to a temporary (free + blocked).
        let range = registers.blocked().sub(registers.free());
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            if self.is_current_node_last_use_of(<RegisterFrameState<RegisterT> as GetValue<RegisterT>>::get_value(
                &registers, reg,
            )) {
                self.drop_register_value_at_end(reg, false);
                return;
            }
            begin.inc();
        }
        // Pick any input-blocked register based on regular heuristics.
        let reg: RegisterT = if hint.is_invalid() {
            self.pick_register_to_free(<RegisterFrameState<RegisterT> as Empty<RegisterT>>::empty(&registers))
        } else {
            <Ptr<InstructionOperand> as GetRegisterHint<RegisterT>>::get_register_hint(hint)
        };
        self.drop_register_value_at_end(reg, false);
    }

    #[inline]
    pub unsafe fn get_register_frame_state_register(&self) -> Ptr<RegisterFrameState<Register>> {
        self.general_registers.p()
    }

    #[inline]
    pub unsafe fn get_register_frame_state_xmm_register(&self) -> Ptr<RegisterFrameState<XMMRegister>> {
        self.double_registers.p()
    }

    #[inline]
    pub unsafe fn graph_labeller(&self) -> Ptr<MaglevGraphLabeller> { self.graph.graph_labeller() }
}

impl rt::Destroy for StraightForwardRegisterAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut StraightForwardRegisterAllocator) { StraightForwardRegisterAllocator::destroy(&*this) }
}

rt::forward!(StraightForwardRegisterAllocator as GetRegisterFrameState<Register>: get_register_frame_state(&self) -> Ptr<RegisterFrameState<Register>> = Self::get_register_frame_state_register);
rt::forward!(StraightForwardRegisterAllocator as GetRegisterFrameState<XMMRegister>: get_register_frame_state(&self) -> Ptr<RegisterFrameState<XMMRegister>> = Self::get_register_frame_state_xmm_register);

pub const INITIALIZED_NODE: RegisterStateFlags = RegisterStateFlags { is_initialized: true, is_merge: false };

pub const INITIALIZED_MERGE: RegisterStateFlags = RegisterStateFlags { is_initialized: true, is_merge: true };

/// A target is a fallthrough of a control node if its ID is the next ID
/// after the control node.
///
/// TODO(leszeks): Consider using the block iterator instead.
pub unsafe fn is_target_of_node_fallthrough(node: Ptr<ControlNode>, target: Ptr<BasicBlock>) -> bool {
    node.id().wrapping_add(1) == target.first_id()
}

pub unsafe fn nearest_post_dominating_hole(node: Ptr<ControlNode>) -> Ptr<ControlNode> {
    // Conditional control nodes don't cause holes themselves. So, the nearest
    // post-dominating hole is the conditional control node's next post-dominating
    // hole.
    if node.is_branch_control_node() {
        return node.next_post_dominating_hole();
    }
    // If the node is a Jump, it may be a hole, but only if it is not a
    // fallthrough (jump to the immediately next block). Otherwise, it will point
    // to the nearest post-dominating hole in its own "next" field.
    if node.is::<{ NodeBase::OPCODE_OF_JUMP as u16 }>() || node.is::<{ NodeBase::OPCODE_OF_CHECKPOINTED_JUMP as u16 }>()
    {
        let jmp = node.try_cast_mut::<Jump, { NodeBase::OPCODE_OF_JUMP as u16 }>();
        let target: Ptr<BasicBlock> =
            if !jmp.is_null() { jmp.target() } else { (*node).cast_mut::<CheckpointedJump>().target() };
        if is_target_of_node_fallthrough(node, target) {
            return node.next_post_dominating_hole();
        }
    }
    // If the node is a Switch, it can only have a hole if there is no
    // fallthrough.
    let _switch = node.try_cast_mut::<Switch, { NodeBase::OPCODE_OF_SWITCH as u16 }>();
    if !_switch.is_null() {
        if _switch.has_fallthrough() {
            return _switch.next_post_dominating_hole();
        }
    }
    node
}

pub unsafe fn highest_post_dominating_hole_control_node(
    mut first: Ptr<ControlNode>,
    mut second: Ptr<ControlNode>,
) -> Ptr<ControlNode> {
    // Either find the merge-point of both branches, or the highest reachable
    // control-node of the longest branch after the last node of the shortest
    // branch.

    // As long as there's no merge-point.
    while first != second {
        // Walk the highest branch to find where it goes.
        if first.id() > second.id() {
            swap_mut(first.p(), second.p());
        }
        // If the first branch terminates or jumps back, we've found highest
        // reachable control-node of the longest branch (the second control
        // node).
        if first.is_terminal_control_node() || first.is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>() {
            return second;
        }
        // Continue one step along the highest branch. This may cross over the
        // lowest branch in case it returns or loops. If labelled blocks are
        // involved such swapping of which branch is the highest branch can
        // occur multiple times until a return/jumploop/merge is discovered.
        first = first.next_post_dominating_hole();
    }
    // Once the branches merged, we've found the gap-chain that's relevant
    // for the control node.
    first
}

pub unsafe fn highest_post_dominating_hole(holes: Ptr<SmallVector<Ptr<ControlNode>, 16>>) -> Ptr<ControlNode> {
    // Sort them from highest to shortest.
    sort_with_comp_ptr_2(holes.begin_mut(), holes.end_mut(), |first: Ptr<ControlNode>, second: Ptr<ControlNode>| {
        first.id() > second.id()
    });
    // DCHECK_GT(holes.size(), 1);
    // Find the highest post dominating hole.
    let mut post_dominating_hole = *holes.back_mut();
    holes.pop_back(1);
    while holes.size() > 0 {
        let next_hole = *holes.back_mut();
        holes.pop_back(1);
        post_dominating_hole = highest_post_dominating_hole_control_node(post_dominating_hole, next_hole);
    }
    post_dominating_hole
}

pub unsafe fn is_live_at_target(node: Ptr<ValueNode>, source: Ptr<ControlNode>, target: Ptr<BasicBlock>) -> bool {
    rt::dcheck!(!node.is_null());
    rt::dcheck!(!node.regalloc_info().has_no_more_uses());
    // If we're looping, a value can only be live if it was live before the loop.
    if target.control_node().id() <= source.id() {
        // Gap moves may already be inserted in the target, so skip over those.
        return node.id() < target.first_non_gap_move_id();
    }
    // Drop all values on resumable loop headers.
    if target.is_loop() && target.state().is_resumable_loop() {
        return false;
    }
    // TODO(verwaest): This should be true but isn't because we don't yet
    // eliminate dead code.
    // DCHECK_GT(node->next_use, source->id());
    // TODO(verwaest): Since we don't support deopt yet we can only deal with
    // direct branches. Add support for holes.
    node.live_range().end >= target.first_id()
}

pub unsafe fn is_dead_node_to_skip(node: Ptr<Node>) -> bool {
    if !node.is_value_node() {
        return false;
    }
    // TODO(victorgomes): Ideally the graph should not have identity nodes!
    if node.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
        return true;
    }
    let value = (*node).cast_mut::<ValueNode>();
    value.regalloc_info().has_no_more_uses() && !value.properties().is_required_when_unused()
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn apply_patches(&self, block: Ptr<BasicBlock>) {
        // TODO(verwaest): Perhaps don't actually merge these in but let the code
        // generator pick up the gap moves from a separate list.
        let mut diff = self.patches.size();
        if diff == 0 {
            return;
        }
        block.nodes().resize_usize(block.nodes().size().wrapping_add(diff));
        let mut patches_it = self.patches.end_mut().sub(1);
        let mut node_it = block.nodes().end_mut().sub(1).offset((diff as isize).wrapping_neg());
        while node_it >= block.nodes().begin_mut() {
            *node_it.add(diff).m() = *node_it;
            while patches_it.diff == rt::ptr_diff(node_it, block.nodes().begin_mut()) {
                diff = diff.wrapping_sub(1);
                *node_it.add(diff).m() = patches_it.new_node;
                if diff == 0 {
                    self.patches.resize_usize_2(0);
                    return;
                }
                patches_it = patches_it.sub(1);
            }
            node_it = node_it.sub(1);
        }
        unreachable!()
    }

    pub unsafe fn get_current_state(&self, ret: Ptr<ProcessingState>) {
        *ret.m() = ProcessingState::new(self.graph, self.current_block_id, ProcessingState::NO_NODE_INDEX);
    }

    pub unsafe fn construct(
        &self,
        compilation_info: Ptr<MaglevCompilationInfo>,
        graph: Ptr<Graph>,
        regalloc_info: Ptr<RegallocBlockInfo>,
    ) {
        self.general_registers.construct();
        self.double_registers.construct();
        self.m().untagged = SpillSlots::new();
        self.m().tagged = SpillSlots::new();
        self.m().compilation_info = compilation_info;
        self.m().printing_visitor = unique_ptr::<MaglevPrintingVisitor, default_delete<MaglevPrintingVisitor>>::new();
        self.m().graph = graph;
        self.m().patches = ZoneVector::<BlockPatch>::new(self.compilation_info.zone());
        self.m().regalloc_info = regalloc_info;
        self.compute_post_dominating_holes();
        self.allocate_registers();
        let mut tagged_stack_slots = self.tagged.top as u32;
        let mut untagged_stack_slots = self.untagged.top as u32;
        if self.graph.is_osr() {
            // Fix our stack frame to be compatible with the source stack frame of this
            // OSR transition:
            // 1) Ensure the section with tagged slots is big enough to receive all
            //    live OSR-in values.
            let range = self.graph.osr_values();
            for val in rt::values(range.begin_mut(), range.end_mut()) {
                // If an OSR value has no uses, then the node was removed from the graph.
                if val.is_unused() {
                    continue;
                }
                if val.result().operand_mut().is_allocated() && val.stack_slot() >= tagged_stack_slots {
                    tagged_stack_slots = val.stack_slot().wrapping_add(1);
                }
            }
            // 2) Ensure we never have to shrink stack frames when OSR'ing into Maglev.
            //    We don't grow tagged slots or they might end up being uninitialized.
            let source_frame_size = self.graph.min_maglev_stackslots_for_unoptimized_frame_size();
            let target_frame_size = tagged_stack_slots.wrapping_add(untagged_stack_slots);
            if source_frame_size > target_frame_size {
                untagged_stack_slots =
                    untagged_stack_slots.wrapping_add(source_frame_size.wrapping_sub(target_frame_size));
            }
        }
        self.graph.set_tagged_stack_slots(tagged_stack_slots);
        self.graph.set_untagged_stack_slots(untagged_stack_slots);
    }

    pub unsafe fn destroy(&self) {
        self.printing_visitor.destroy::<(), (), (), ()>();
        self.tagged.destroy();
        self.untagged.destroy();
    }

    /// Compute, for all forward control nodes (i.e. excluding Return and JumpLoop) a
    /// tree of post-dominating control flow holes.
    ///
    /// Control flow which interrupts linear control flow fallthrough for basic
    /// blocks is considered to introduce a control flow "hole".
    ///
    ///                   A──────┐                │
    ///                   │ Jump │                │
    ///                   └──┬───┘                │
    ///                  {   │  B──────┐          │
    ///     Control flow {   │  │ Jump │          │ Linear control flow
    ///     hole after A {   │  └─┬────┘          │
    ///                  {   ▼    ▼ Fallthrough   │
    ///                     C──────┐              │
    ///                     │Return│              │
    ///                     └──────┘              ▼
    ///
    /// It is interesting, for each such hole, to know what the next hole will be
    /// that we will unconditionally reach on our way to an exit node. Such
    /// subsequent holes are in "post-dominators" of the current block.
    ///
    /// As an example, consider the following CFG, with the annotated holes. The
    /// post-dominating hole tree is the transitive closure of the post-dominator
    /// tree, up to nodes which are holes (in this example, A, D, F and H).
    ///
    ///                       CFG               Immediate       Post-dominating
    ///                                      post-dominators          holes
    ///                   A──────┐
    ///                   │ Jump │               A                 A
    ///                   └──┬───┘               │                 │
    ///                  {   │  B──────┐         │                 │
    ///     Control flow {   │  │ Jump │         │   B             │       B
    ///     hole after A {   │  └─┬────┘         │   │             │       │
    ///                  {   ▼    ▼              │   │             │       │
    ///                     C──────┐             │   │             │       │
    ///                     │Branch│             └►C◄┘             │   C   │
    ///                     └┬────┬┘               │               │   │   │
    ///                      ▼    │                │               │   │   │
    ///                   D──────┐│                │               │   │   │
    ///                   │ Jump ││              D │               │ D │   │
    ///                   └──┬───┘▼              │ │               │ │ │   │
    ///                  {   │  E──────┐         │ │               │ │ │   │
    ///     Control flow {   │  │ Jump │         │ │ E             │ │ │ E │
    ///     hole after D {   │  └─┬────┘         │ │ │             │ │ │ │ │
    ///                  {   ▼    ▼              │ │ │             │ │ │ │ │
    ///                     F──────┐             │ ▼ │             │ │ ▼ │ │
    ///                     │ Jump │             └►F◄┘             └─┴►F◄┴─┘
    ///                     └─────┬┘               │                   │
    ///                  {        │  G──────┐      │                   │
    ///     Control flow {        │  │ Jump │      │ G                 │ G
    ///     hole after F {        │  └─┬────┘      │ │                 │ │
    ///                  {        ▼    ▼           │ │                 │ │
    ///                          H──────┐          ▼ │                 ▼ │
    ///                          │Return│          H◄┘                 H◄┘
    ///                          └──────┘
    ///
    /// Since we only care about forward control, loop jumps are treated the same as
    /// returns -- they terminate the post-dominating hole chain.
    pub unsafe fn compute_post_dominating_holes(&self) {
        // For all blocks, find the list of jumps that jump over code unreachable from
        // the block. Such a list of jumps terminates in return or jumploop.
        let range = reversed(self.graph);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            'next: {
                let block = *begin.deref();
                let control = block.control_node();
                let unconditional_control = control.try_cast_mut_unconditional_control_node();
                if !unconditional_control.is_null() {
                    // If the current control node is a jump, prepend it to the list of jumps
                    // at the target.
                    control.set_next_post_dominating_hole(nearest_post_dominating_hole(
                        unconditional_control.target().control_node(),
                    ));
                } else {
                    let branch = control.try_cast_mut_branch_control_node();
                    if !branch.is_null() {
                        let first = nearest_post_dominating_hole(branch.if_true().control_node());
                        let second = nearest_post_dominating_hole(branch.if_false().control_node());
                        control.set_next_post_dominating_hole(highest_post_dominating_hole_control_node(first, second));
                    } else {
                        let switch_node = control.try_cast_mut::<Switch, { NodeBase::OPCODE_OF_SWITCH as u16 }>();
                        if !switch_node.is_null() {
                            let num_targets =
                                switch_node.size().wrapping_add(if switch_node.has_fallthrough() { 1 } else { 0 });
                            if num_targets == 1 {
                                // If we have a single target, the next post dominating hole
                                // is the same one as the target.
                                rt::dcheck!(!switch_node.has_fallthrough());
                                control.set_next_post_dominating_hole(nearest_post_dominating_hole(
                                    switch_node.targets().add(0).block_ptr().control_node(),
                                ));
                                break 'next;
                            }
                            // Calculate the post dominating hole for each target.
                            rt::object!(
                                SmallVector<Ptr<ControlNode>, 16>,
                                holes = <SmallVector<Ptr<ControlNode>, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(
                                    num_targets as usize,
                                    rt::zeroed!(allocator<Ptr<ControlNode>>)
                                )
                            );
                            let mut i: i32 = 0;
                            while i < switch_node.size() {
                                *holes.index_mut(i as usize).m() = nearest_post_dominating_hole(
                                    switch_node.targets().offset(i as isize).block_ptr().control_node(),
                                );
                                i += 1;
                            }
                            if switch_node.has_fallthrough() {
                                *holes.index_mut(switch_node.size() as usize).m() =
                                    nearest_post_dominating_hole(switch_node.fallthrough().control_node());
                            }
                            control.set_next_post_dominating_hole(highest_post_dominating_hole(holes));
                        }
                    }
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn print_live_regs(&self) {
        let mut first = true;
        let mut print = PrintLiveRegsClosure { first: first.p(), this_: self.p() };
        self.general_registers.for_each_used_register_print_live_regs_closure(print.p());
        self.double_registers.for_each_used_register_print_live_regs_closure(print.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintLiveRegsClosure {
    pub first: Ptr<bool>,
    pub this_: Ptr<StraightForwardRegisterAllocator>,
}

impl PrintLiveRegsClosure {
    #[inline]
    pub unsafe fn call<reg_auto: Copy>(&self, reg: reg_auto, node: Ptr<ValueNode>)
    where
        Ptr<ostream>: OpShl<reg_auto>,
    {
        if *self.first {
            *self.first.m() = false;
        } else {
            print_str(self.this_.printing_visitor.os(), c", ".p());
        }
        print_str(<Ptr<ostream> as OpShl<reg_auto>>::op_shl(self.this_.printing_visitor.os(), reg), c"=v".p())
            .shl_u32(node.id());
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn allocate_registers(&self) {
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            self.printing_visitor.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<MaglevPrintingVisitor>()).cast::<MaglevPrintingVisitor>();
                p.construct(cout.p(), self.graph, MaglevPhase::RegAlloc);
                p
            });
            self.printing_visitor.pre_process_graph(self.graph);
        }
        // LINT.IfChange(maglev_constant_nodes)
        let range = self.graph.heap_constants();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while map::ne(begin, end) {
            let parts = begin.deref();
            let constant = parts.second.p();
            ValueNode::regalloc_info(&*(*constant)).set_constant_location();
            begin.inc();
        }
        let range_2 = self.graph.root();
        let begin_2 = range_2.begin_mut();
        let end_2 = range_2.end_mut();
        while map::ne(begin_2, end_2) {
            let parts = begin_2.deref();
            let constant = parts.second.p();
            (*constant).cast::<ValueNode>().regalloc_info().set_constant_location();
            begin_2.inc();
        }
        let range_3 = self.graph.smi();
        let begin_3 = range_3.begin_mut();
        let end_3 = range_3.end_mut();
        while map::ne(begin_3, end_3) {
            let parts = begin_3.deref();
            let constant = parts.second.p();
            ValueNode::regalloc_info(&*(*constant)).set_constant_location();
            begin_3.inc();
        }
        let range_4 = self.graph.tagged_index();
        let begin_4 = range_4.begin_mut();
        let end_4 = range_4.end_mut();
        while map::ne(begin_4, end_4) {
            let parts = begin_4.deref();
            let constant = parts.second.p();
            ValueNode::regalloc_info(&*(*constant)).set_constant_location();
            begin_4.inc();
        }
        let range_5 = self.graph.int32();
        let begin_5 = range_5.begin_mut();
        let end_5 = range_5.end_mut();
        while map::ne(begin_5, end_5) {
            let parts = begin_5.deref();
            let constant = parts.second.p();
            (*constant).cast::<ValueNode>().regalloc_info().set_constant_location();
            begin_5.inc();
        }
        let range_6 = self.graph.uint32();
        let begin_6 = range_6.begin_mut();
        let end_6 = range_6.end_mut();
        while map::ne(begin_6, end_6) {
            let parts = begin_6.deref();
            let constant = parts.second.p();
            (*constant).cast::<ValueNode>().regalloc_info().set_constant_location();
            begin_6.inc();
        }
        let range_7 = self.graph.intptr();
        let begin_7 = range_7.begin_mut();
        let end_7 = range_7.end_mut();
        while map::ne(begin_7, end_7) {
            let parts = begin_7.deref();
            let constant = parts.second.p();
            ValueNode::regalloc_info(&*(*constant)).set_constant_location();
            begin_7.inc();
        }
        let range_8 = self.graph.float64();
        let begin_8 = range_8.begin_mut();
        let end_8 = range_8.end_mut();
        while map::ne(begin_8, end_8) {
            let parts = begin_8.deref();
            let constant = parts.second.p();
            ValueNode::regalloc_info(&*(*constant)).set_constant_location();
            begin_8.inc();
        }
        let range_9 = self.graph.holey_float64();
        let begin_9 = range_9.begin_mut();
        let end_9 = range_9.end_mut();
        while map::ne(begin_9, end_9) {
            let parts = begin_9.deref();
            let constant = parts.second.p();
            ValueNode::regalloc_info(&*(*constant)).set_constant_location();
            begin_9.inc();
        }
        let range_10 = self.graph.heap_number();
        let begin_10 = range_10.begin_mut();
        let end_10 = range_10.end_mut();
        while map::ne(begin_10, end_10) {
            let parts = begin_10.deref();
            let constant = parts.second.p();
            ValueNode::regalloc_info(&*(*constant)).set_constant_location();
            begin_10.inc();
        }
        let range_11 = self.graph.trusted_constants();
        let begin_11 = range_11.begin_mut();
        let end_11 = range_11.end_mut();
        while map::ne(begin_11, end_11) {
            let parts = begin_11.deref();
            let constant = parts.second.p();
            ValueNode::regalloc_info(&*(*constant)).set_constant_location();
            begin_11.inc();
        }
        // LINT.ThenChange()

        self.m().current_block_id = 0;
        while self.current_block_id < self.graph.num_blocks() {
            let block = *self.graph.blocks().index_mut(self.current_block_id as usize);
            rt::dcheck!(!block.is_dead());
            self.m().current_node = Ptr::null();
            // Restore mergepoint state.
            if block.has_state() {
                if block.state().is_exception_handler() || block.state().is_unreachable_by_forward_edge() {
                    // Exceptions and loops only reachable from a JumpLoop (i.e., resumable
                    // loops with no fall-through edge) start with a blank state of register
                    // values.
                    self.clear_register_values();
                } else {
                    self.initialize_register_values(block.state().register_state());
                }
            } else if block.is_edge_split_block() {
                self.initialize_register_values(block.edge_split_block_register_state());
            }
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                self.printing_visitor.pre_process_basic_block(block);
                print_str(self.printing_visitor.os(), c"live regs: ".p());
                self.print_live_regs();
                let mut control = nearest_post_dominating_hole(block.control_node());
                if !control.is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>() {
                    print_str(self.printing_visitor.os(), c"\n[holes:".p());
                    loop {
                        if control.is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>() {
                            print_str(print_str(self.printing_visitor.os(), c" ".p()).shl_u32(control.id()), c"↰".p());
                            break;
                        } else if control.is_unconditional_control_node() {
                            let target = (*control).cast_mut::<UnconditionalControlNode>().target();
                            print_str(print_str(self.printing_visitor.os(), c" ".p()).shl_u32(control.id()), c"-".p())
                                .shl_u32(target.first_id());
                            control = control.next_post_dominating_hole();
                            rt::dcheck!(!control.is_null());
                            continue;
                        } else if control.is::<{ NodeBase::OPCODE_OF_SWITCH as u16 }>() {
                            let _switch = (*control).cast_mut::<Switch>();
                            rt::dcheck!(!_switch.has_fallthrough());
                            rt::dcheck!(_switch.size() >= 1);
                            let first_target = _switch.targets().add(0).block_ptr();
                            print_str(print_str(self.printing_visitor.os(), c" ".p()).shl_u32(control.id()), c"-".p())
                                .shl_u32(first_target.first_id());
                            control = control.next_post_dominating_hole();
                            rt::dcheck!(!control.is_null());
                            continue;
                        } else if control.is::<{ NodeBase::OPCODE_OF_RETURN as u16 }>() {
                            print_str(print_str(self.printing_visitor.os(), c" ".p()).shl_u32(control.id()), c".".p());
                            break;
                        } else if control.is_terminal_control_node() {
                            print_str(print_str(self.printing_visitor.os(), c" ".p()).shl_u32(control.id()), c"✖️".p());
                            break;
                        }
                        unreachable!();
                    }
                    print_str(self.printing_visitor.os(), c"]".p());
                }
                self.printing_visitor.os().shl(Some(endl_plain));
            }
            // Activate phis.
            if block.has_phi() {
                let phis = block.phis();
                // Firstly, make the phi live, and try to assign it to an input
                // location.
                let mut phi_it = phis.begin_mut();
                while !{
                    let a = phis.end_mut();
                    phi_it.eq(a)
                } {
                    let phi = *phi_it.deref();
                    if !phi.cast::<ValueNode>().has_valid_live_range() {
                        // We might still have left over dead Phis, due to phis being kept
                        // alive by deopts that the representation analysis dropped. Clear
                        // them out now.
                        phi_it = phis.remove_at(phi_it);
                    } else {
                        rt::dcheck!(phi.cast::<ValueNode>().has_valid_live_range());
                        phi.cast::<ValueNode>().regalloc_info().set_no_spill();
                        self.try_allocate_to_input(phi);
                        phi_it.inc();
                    }
                }
                if block.is_exception_handler_block() {
                    // If we are in exception handler block, then we find the ExceptionPhi
                    // (the first one by default) that is marked with the
                    // virtual_accumulator and force RETURN_REGISTER0. This corresponds to
                    // the exception message object.
                    let begin_12 = phis.begin_mut();
                    let end_12 = phis.end_mut();
                    while !begin_12.eq(end_12) {
                        let phi = *begin_12.deref();
                        rt::dcheck!(NodeBase::input_count(&*phi) == 0);
                        rt::dcheck!(phi.is_exception_phi());
                        if phi.owner().eq(bytecode_register::Register::virtual_accumulator()) {
                            if !phi.cast::<ValueNode>().regalloc_info().has_no_more_uses() {
                                phi.result().set_allocated(self.force_allocate(RETURN_REGISTER0, phi.cast()));
                                if V8_FLAGS.trace_maglev_regalloc.to_value() {
                                    {
                                        rt::local!(t, ProcessingState);
                                        self.printing_visitor.process(phi, {
                                            self.get_current_state(t);
                                            t
                                        });
                                    }
                                    print_instruction_operand(
                                        print_str(self.printing_visitor.os(), c"phi (exception message object) ".p()),
                                        phi.result().operand_mut(),
                                    )
                                    .shl(Some(endl_plain));
                                }
                            }
                        }
                        begin_12.inc();
                    }
                }
                // Secondly try to assign the phi to a free register.
                let begin_12 = phis.begin_mut();
                let end_12 = phis.end_mut();
                while !begin_12.eq(end_12) {
                    'next: {
                        let phi = *begin_12.deref();
                        rt::dcheck!(phi.cast::<ValueNode>().has_valid_live_range());
                        if phi.result().operand_mut().is_allocated() {
                            break 'next;
                        }
                        if phi.cast::<ValueNode>().use_double_register() {
                            if !self.double_registers.unblocked_free_is_empty() {
                                let allocation = self
                                    .double_registers
                                    .allocate_register(phi.cast(), phi.cast::<ValueNode>().regalloc_info().hint());
                                phi.result().set_allocated(allocation);
                                self.set_loop_phi_register_hint_xmm_register(phi, allocation.get_double_register());
                                if V8_FLAGS.trace_maglev_regalloc.to_value() {
                                    {
                                        rt::local!(t, ProcessingState);
                                        self.printing_visitor.process(phi, {
                                            self.get_current_state(t);
                                            t
                                        });
                                    }
                                    print_instruction_operand(
                                        print_str(self.printing_visitor.os(), c"phi (new reg) ".p()),
                                        phi.result().operand_mut(),
                                    )
                                    .shl(Some(endl_plain));
                                }
                            }
                        } else {
                            // We'll use a general purpose register for this Phi.
                            if !self.general_registers.unblocked_free_is_empty() {
                                let allocation = self
                                    .general_registers
                                    .allocate_register(phi.cast(), phi.cast::<ValueNode>().regalloc_info().hint());
                                phi.result().set_allocated(allocation);
                                self.set_loop_phi_register_hint_register(phi, allocation.get_register());
                                if V8_FLAGS.trace_maglev_regalloc.to_value() {
                                    {
                                        rt::local!(t, ProcessingState);
                                        self.printing_visitor.process(phi, {
                                            self.get_current_state(t);
                                            t
                                        });
                                    }
                                    print_instruction_operand(
                                        print_str(self.printing_visitor.os(), c"phi (new reg) ".p()),
                                        phi.result().operand_mut(),
                                    )
                                    .shl(Some(endl_plain));
                                }
                            }
                        }
                    }
                    begin_12.inc();
                }
                // Then try to assign the phi to the stack slot of an input. This has to
                // come first for all phis, or one of them takes the slot of another's
                // input.
                let begin_13 = phis.begin_mut();
                let end_13 = phis.end_mut();
                while !begin_13.eq(end_13) {
                    'next: {
                        let phi = *begin_13.deref();
                        rt::dcheck!(phi.cast::<ValueNode>().has_valid_live_range());
                        if phi.result().operand_mut().is_allocated() {
                            break 'next;
                        }
                        if !self.try_allocate_to_input_spill_slot(phi) {
                            break 'next;
                        }
                        phi.result().set_allocated(phi.cast::<ValueNode>().regalloc_info().spill_slot());
                        if V8_FLAGS.trace_maglev_regalloc.to_value() {
                            {
                                rt::local!(t, ProcessingState);
                                self.printing_visitor.process(phi, {
                                    self.get_current_state(t);
                                    t
                                });
                            }
                            print_instruction_operand(
                                print_str(self.printing_visitor.os(), c"phi (reuse stack) ".p()),
                                phi.result().operand_mut(),
                            )
                            .shl(Some(endl_plain));
                        }
                    }
                    begin_13.inc();
                }
                // Finally just use a stack slot.
                let begin_14 = phis.begin_mut();
                let end_14 = phis.end_mut();
                while !begin_14.eq(end_14) {
                    'next: {
                        let phi = *begin_14.deref();
                        rt::dcheck!(phi.cast::<ValueNode>().has_valid_live_range());
                        if phi.result().operand_mut().is_allocated() {
                            break 'next;
                        }
                        self.allocate_spill_slot(phi.cast());
                        // TODO(verwaest): Will this be used at all?
                        phi.result().set_allocated(phi.cast::<ValueNode>().regalloc_info().spill_slot());
                        if V8_FLAGS.trace_maglev_regalloc.to_value() {
                            {
                                rt::local!(t, ProcessingState);
                                self.printing_visitor.process(phi, {
                                    self.get_current_state(t);
                                    t
                                });
                            }
                            print_instruction_operand(
                                print_str(self.printing_visitor.os(), c"phi (stack) ".p()),
                                phi.result().operand_mut(),
                            )
                            .shl(Some(endl_plain));
                        }
                    }
                    begin_14.inc();
                }
                if V8_FLAGS.trace_maglev_regalloc.to_value() {
                    print_str(self.printing_visitor.os(), c"live regs: ".p());
                    self.print_live_regs();
                    self.printing_visitor.os().shl(Some(endl_plain));
                }
                self.general_registers.clear_blocked();
                self.double_registers.clear_blocked();
            }
            // DCHECK(AllUsedRegistersLiveAt(block));
            self.verify_register_state();
            self.m().node_it = block.nodes().begin_mut();
            while self.node_it != block.nodes().end_mut() {
                'next: {
                    let node = *self.node_it;
                    if node.is_null() {
                        break 'next;
                    }
                    if is_dead_node_to_skip(node) {
                        // We remove unused pure nodes.
                        if V8_FLAGS.trace_maglev_regalloc.to_value() {
                            print_str(
                                print_print_node_label(
                                    print_str(self.printing_visitor.os(), c"Removing unused node ".p()),
                                    Ptr::to(&mut PrintNodeLabel::new(node.cast())),
                                ),
                                c"\n".p(),
                            );
                        }
                        if !node.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                            // Updating the uses of the inputs in order to free dead input
                            // registers. We don't do this for Identity nodes, because they were
                            // skipped during use marking, and their inputs are thus not aware
                            // that they were used by this node.
                            rt::dcheck!(!NodeBase::properties(&*node).can_deopt());
                            node.for_all_inputs_in_regalloc_assignment_order(
                                move |_: InputAllocationPolicy, input: Input| {
                                    self.update_use(input);
                                },
                            );
                        }
                        *self.node_it.m() = Ptr::null();
                        break 'next;
                    }
                    self.allocate_node(node.cast());
                }
                self.m().node_it = self.node_it.add(1);
            }
            self.allocate_control_node(block.control_node(), block);
            self.apply_patches(block);
            self.m().current_block_id = self.current_block_id.wrapping_add(1);
        }
        // Clean up remaining register allocations at the end
        self.clear_registers();
    }

    pub unsafe fn free_registers_used_by(&self, node: Ptr<ValueNode>) {
        if node.use_double_register() {
            self.double_registers.free_registers_used_by(node);
        } else {
            self.general_registers.free_registers_used_by(node);
        }
    }

    pub unsafe fn update_use_value_node(&self, node: Ptr<ValueNode>, input_location: Ptr<InputLocation>) {
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(
                print_print_node_label(
                    print_str(self.printing_visitor.os(), c"Using ".p()),
                    Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                ),
                c"...\n".p(),
            );
        }
        let node_info = node.regalloc_info();
        rt::dcheck!(!node_info.has_no_more_uses());
        // Update the next use.
        node_info.advance_next_use(input_location.next_use_id());
        if !node_info.has_no_more_uses() {
            return;
        }
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(
                print_print_node_label(
                    print_str(self.printing_visitor.os(), c"  freeing ".p()),
                    Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                ),
                c"\n".p(),
            );
        }
        // If a value is dead, make sure it's cleared.
        self.free_registers_used_by(node);
        // If the stack slot is a local slot, free it so it can be reused.
        if node_info.is_spilled() {
            let slot = node_info.spill_slot();
            if slot.index() > 0 {
                let slots: Ptr<SpillSlots> = if matches!(slot.representation(), MachineRepresentation::Tagged) {
                    self.tagged.p()
                } else {
                    self.untagged.p()
                };
                // DCHECK_IMPLIES(slots.free_slots.size() > 0, slots.free_slots.back().freed_at_position <=
                //     node->live_range().end);
                let double_slot = is_double_representation(node.properties().value_representation());
                slots.free_slots.emplace_back_with_3_args_2::<i32, u32, Ptr<bool>, _, _, _>(
                    slot.index(),
                    node.live_range().end,
                    double_slot,
                );
            }
        }
    }

    pub unsafe fn allocate_eager_deopt(&self, deopt_info: Ptr<EagerDeoptInfo>) {
        let mut input = deopt_info.input_locations();
        deopt_info.for_each_input_closure_2({
            let input = input.p();
            move |node: Ptr<ValueNode>| {
                // DCHECK(!node->Is<Identity>());
                let node_info = node.regalloc_info();
                // We might have dropped this node without spilling it. Spill it now.
                if !node_info.has_register() && !node_info.is_loadable() {
                    self.spill(node);
                }
                (*input).inject_location(node_info.allocation());
                self.update_use_value_node(node, *input);
                *input.m() = (*input).add(1);
            }
        });
        check_eq!(input, deopt_info.input_locations_end(), c"input == deopt_info.input_locations_end()");
    }

    pub unsafe fn allocate_lazy_deopt(&self, deopt_info: Ptr<LazyDeoptInfo>) {
        let mut input = deopt_info.input_locations();
        deopt_info.for_each_input_closure_2({
            let input = input.p();
            move |node: Ptr<ValueNode>| {
                // DCHECK(!node->Is<Identity>());
                // Lazy deopts always need spilling, and should
                // always be loaded from their loadable slot.
                self.spill(node);
                (*input).inject_location(node.regalloc_info().loadable_slot());
                self.update_use_value_node(node, *input);
                *input.m() = (*input).add(1);
            }
        });
        check_eq!(input, deopt_info.input_locations_end(), c"input == deopt_info.input_locations_end()");
    }

    pub unsafe fn allocate_node(&self, node: Ptr<NodeBase>) {
        // DCHECK(node->Is<Node>() || node->Is<Throw>());
        // We shouldn't be visiting any gap moves during allocation, we should only
        // have inserted gap moves in past visits.
        // DCHECK(!node->Is<GapMove>());
        // DCHECK(!node->Is<ConstantGapMove>());
        self.m().current_node = node;
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(
                print_print_node_label(
                    print_str(self.printing_visitor.os(), c"Allocating ".p()),
                    Ptr::to(&mut PrintNodeLabel::new(node)),
                ),
                c" inputs...\n".p(),
            );
        }
        self.assign_inputs(node);
        self.verify_inputs(node);
        if node.properties().is_call() {
            self.spill_and_clear_registers();
        }
        // Allocate node output.
        if node.is_value_node() {
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(self.printing_visitor.os(), c"Allocating result...\n".p());
            }
            self.allocate_node_result((*node).cast_mut::<ValueNode>());
        }
        // Eager deopts might happen after the node result has been set, so allocate
        // them after result allocation.
        if node.properties().can_eager_deopt() {
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(self.printing_visitor.os(), c"Allocating eager deopt inputs...\n".p());
            }
            self.allocate_eager_deopt(node.eager_deopt_info_mut());
        }
        // Lazy deopts are semantically after the node, so allocate them last.
        if node.properties().can_lazy_deopt() {
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(self.printing_visitor.os(), c"Allocating lazy deopt inputs...\n".p());
            }
            // Ensure all values live from a throwing node across its catch block are
            // spilled so they can properly be merged after the catch block.
            if node.properties().can_throw() {
                let info = node.exception_handler_info_mut();
                if info.has_exception_handler() && !info.should_lazy_deopt() && !node.properties().is_call() {
                    let mut block = info.catch_block();
                    let mut spill = AllocateNodeClosure { block: block.p(), this_: self.p() };
                    self.general_registers.for_each_used_register_allocate_node_closure(spill.p());
                    self.double_registers.for_each_used_register_allocate_node_closure(spill.p());
                }
            }
            self.allocate_lazy_deopt(node.lazy_deopt_info_mut());
        }
        // Make sure to save snapshot after allocate eager deopt registers.
        if node.properties().needs_register_snapshot() {
            self.save_register_snapshot(node);
        }
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            {
                rt::local!(t, ProcessingState);
                self.printing_visitor.process_node_base(node, {
                    self.get_current_state(t);
                    t
                });
            }
            print_str(self.printing_visitor.os(), c"live regs: ".p());
            self.print_live_regs();
            print_str(self.printing_visitor.os(), c"\n".p());
        }
        // All the temporaries should be free by the end.
        // DCHECK_EQ(general_registers.free() | node->regalloc_info()->general_temporaries(),
        //     general_registers.free());
        // DCHECK_EQ(double_registers.free() | node->regalloc_info()->double_temporaries(), double_registers.free());
        self.general_registers.clear_blocked();
        self.double_registers.clear_blocked();
        self.verify_register_state();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateNodeClosure {
    pub block: Ptr<Ptr<BasicBlock>>,
    pub this_: Ptr<StraightForwardRegisterAllocator>,
}

impl AllocateNodeClosure {
    #[inline]
    pub unsafe fn call<reg_auto: Copy>(&self, reg: reg_auto, node: Ptr<ValueNode>) {
        if node.live_range().end < (*self.block).first_id() {
            return;
        }
        self.this_.spill(node);
    }
}

pub trait Has<RegisterT>: Sized {
    unsafe fn has(&self, reg: RegisterT) -> bool;
}

pub trait RemoveRegister<T>: Sized {
    unsafe fn remove_register(&self, reg: T);
}

pub trait DropRegisterValue<RegisterT>: Sized {
    unsafe fn drop_register_value(
        &self,
        registers: Ptr<RegisterFrameState<RegisterT>>,
        reg: RegisterT,
        force_spill: bool,
    );
}

pub trait GetValue<RegisterT>: Sized {
    unsafe fn get_value(&self, reg: RegisterT) -> Ptr<ValueNode>;
}

pub trait GetRegisterFrameState<RegisterT>: Sized {
    unsafe fn get_register_frame_state(&self) -> Ptr<RegisterFrameState<RegisterT>>;
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn allocate_node_result(&self, node: Ptr<ValueNode>) {
        // DCHECK(!node->Is<Phi>());
        node.regalloc_info().set_no_spill();
        let operand = UnallocatedOperand::cast_instruction_operand(node.result().operand_mut());
        if matches!(operand.basic_policy(), BasicPolicy::FIXED_SLOT) {
            // DCHECK(node->Is<InitialValue>());
            rt::dcheck!(!!self.graph.is_osr() || operand.fixed_slot_index() < 0);
            // Set the stack slot to exactly where the value is.
            let location = AllocatedOperand::new(
                LocationKind::STACK_SLOT,
                node.get_machine_representation(),
                operand.fixed_slot_index(),
            );
            node.result().set_allocated(location);
            node.regalloc_info().spill(location);
            let idx = operand.fixed_slot_index();
            if idx > 0 {
                // Reserve this slot by increasing the top and also marking slots below as
                // free. Assumes slots are processed in increasing order.
                check!(node.is_tagged(), c"node->is_tagged()");
                check_ge!(idx, self.tagged.top, c"idx >= tagged_.top");
                let mut i = self.tagged.top;
                while i < idx {
                    let double_slot = is_double_representation(node.properties().value_representation());
                    self.tagged.free_slots.emplace_back_with_3_args_2::<Ptr<i32>, u32, Ptr<bool>, _, _, _>(
                        i,
                        node.live_range().start,
                        double_slot,
                    );
                    i = i.wrapping_add(1);
                }
                self.m().tagged.top = idx.wrapping_add(1);
            }
            return;
        }
        match operand.extended_policy() {
            ExtendedPolicy::FIXED_REGISTER => {
                let r = RegisterBase::<Register>::from_code(operand.fixed_register_index() as i8);
                self.drop_register_value_at_end(r, false);
                node.result().set_allocated(self.force_allocate(r, node));
            }
            ExtendedPolicy::MUST_HAVE_REGISTER => {
                node.result().set_allocated(self.allocate_register_at_end(node));
            }
            ExtendedPolicy::SAME_AS_INPUT => {
                let input = node.input_mut(operand.input_index());
                node.result().set_allocated(self.force_allocate_const_input(ConstInput::new(input), node));
                // Clear any hint that (probably) comes from this constraint.
                if node.regalloc_info().has_hint() {
                    input.node().regalloc_info().clear_hint();
                }
            }
            ExtendedPolicy::FIXED_FP_REGISTER => {
                let r = RegisterBase::<XMMRegister>::from_code(operand.fixed_register_index() as i8);
                self.drop_register_value_at_end(r, false);
                node.result().set_allocated(self.force_allocate_xmm_register(r, node));
            }
            // DCHECK(is_constant_node(node->opcode()));
            ExtendedPolicy::NONE => {}
            ExtendedPolicy::MUST_HAVE_SLOT
            | ExtendedPolicy::REGISTER_OR_SLOT
            | ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT => {
                unreachable!();
            }
        }
        // Immediately kill the register use if the node doesn't have a valid
        // live-range.
        // TODO(verwaest): Remove once we can avoid allocating such registers.
        if !node.has_valid_live_range() && node.result().operand_mut().is_any_register() {
            rt::dcheck!(node.regalloc_info().has_register());
            self.free_registers_used_by(node);
            rt::dcheck!(!node.regalloc_info().has_register());
            rt::dcheck!(node.regalloc_info().has_no_more_uses());
        }
    }

    pub unsafe fn drop_register_value_register_frame_state_register(
        &self,
        registers: Ptr<RegisterFrameState<Register>>,
        reg: Register,
        force_spill: bool,
    ) {
        // The register should not already be free.
        // DCHECK(!registers.free().has(reg));
        let node = registers.get_value(reg);
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(
                print_print_node_label(
                    print_str(
                        print_register(print_str(self.printing_visitor.os(), c"  dropping ".p()), reg),
                        c" value ".p(),
                    ),
                    Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                ),
                c"\n".p(),
            );
        }
        let mach_repr = node.get_machine_representation();
        // Remove the register from the node's list.
        node.regalloc_info().remove_register(reg);
        // Return if the removed value already has another register or is loadable
        // from memory.
        if node.regalloc_info().has_register() || node.regalloc_info().is_loadable() {
            return;
        }
        // Try to move the value to another register. Do so without blocking that
        // register, as we may still want to use it elsewhere.
        if !registers.unblocked_free_is_empty() && !force_spill {
            let mut target_reg = registers.unblocked_free().first();
            let hint_reg = node.regalloc_info().get_register_hint::<Register>();
            if hint_reg.is_valid() && registers.unblocked_free().has(hint_reg) {
                target_reg = hint_reg;
            }
            registers.remove_from_free(target_reg);
            registers.set_value_without_blocking(target_reg, node);
            // Emit a gapmove.
            let source = AllocatedOperand::new(LocationKind::REGISTER, mach_repr, reg.code() as i32);
            let target = AllocatedOperand::new(LocationKind::REGISTER, mach_repr, target_reg.code() as i32);
            self.add_move_before_current_node(node, source.base.base, target);
            return;
        }
        // If all else fails, spill the value.
        self.spill(node);
    }

    pub unsafe fn drop_register_value_register_frame_state_xmm_register(
        &self,
        registers: Ptr<RegisterFrameState<XMMRegister>>,
        reg: XMMRegister,
        force_spill: bool,
    ) {
        // The register should not already be free.
        // DCHECK(!registers.free().has(reg));
        let node = registers.get_value(reg);
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(
                print_print_node_label(
                    print_str(
                        print_xmm_register(print_str(self.printing_visitor.os(), c"  dropping ".p()), reg),
                        c" value ".p(),
                    ),
                    Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                ),
                c"\n".p(),
            );
        }
        let mach_repr = node.get_machine_representation();
        // Remove the register from the node's list.
        node.regalloc_info().remove_register_xmm_register(reg);
        // Return if the removed value already has another register or is loadable
        // from memory.
        if node.regalloc_info().has_register() || node.regalloc_info().is_loadable() {
            return;
        }
        // Try to move the value to another register. Do so without blocking that
        // register, as we may still want to use it elsewhere.
        if !registers.unblocked_free_is_empty() && !force_spill {
            let mut target_reg = registers.unblocked_free().first();
            let hint_reg = node.regalloc_info().get_register_hint::<XMMRegister>();
            if hint_reg.is_valid() && registers.unblocked_free().has(hint_reg) {
                target_reg = hint_reg;
            }
            registers.remove_from_free(target_reg);
            registers.set_value_without_blocking(target_reg, node);
            // Emit a gapmove.
            let source = AllocatedOperand::new(LocationKind::REGISTER, mach_repr, reg.code() as i32);
            let target = AllocatedOperand::new(LocationKind::REGISTER, mach_repr, target_reg.code() as i32);
            self.add_move_before_current_node(node, source.base.base, target);
            return;
        }
        // If all else fails, spill the value.
        self.spill(node);
    }
}

rt::forward!(StraightForwardRegisterAllocator as DropRegisterValue<Register>: drop_register_value(&self, registers: Ptr<RegisterFrameState<Register>>, reg: Register, force_spill: bool) = Self::drop_register_value_register_frame_state_register);
rt::forward!(StraightForwardRegisterAllocator as DropRegisterValue<XMMRegister>: drop_register_value(&self, registers: Ptr<RegisterFrameState<XMMRegister>>, reg: XMMRegister, force_spill: bool) = Self::drop_register_value_register_frame_state_xmm_register);

impl StraightForwardRegisterAllocator {
    pub unsafe fn drop_register_value(&self, reg: Register) {
        self.drop_register_value_register_frame_state_register(self.general_registers.p(), reg, false);
    }

    pub unsafe fn drop_register_value_xmm_register(&self, reg: XMMRegister) {
        self.drop_register_value_register_frame_state_xmm_register(self.double_registers.p(), reg, false);
    }

    pub unsafe fn initialize_branch_target_phis(&self, predecessor_id: i32, target: Ptr<BasicBlock>) {
        rt::dcheck!(!target.is_edge_split_block());
        if !target.has_phi() {
            return;
        }
        // Phi moves are emitted by resolving all phi moves as a single parallel move,
        // which means we shouldn't update register state as we go (as if we were
        // emitting a series of serialised moves) but rather take 'old' register
        // state as the phi input.
        let phis = target.phis();
        let mut phi_it = phis.begin_mut();
        while !{
            let a = phis.end_mut();
            phi_it.eq(a)
        } {
            let phi = *phi_it.deref();
            if !phi.cast::<ValueNode>().has_valid_live_range() {
                // We might still have left over dead Phis, due to phis being kept
                // alive by deopts that the representation analysis dropped. Clear
                // them out now.
                phi_it = phis.remove_at(phi_it);
            } else {
                let input = phi.input_mut(predecessor_id);
                input.location().inject_location(input.node().regalloc_info().allocation());
                phi_it.inc();
            }
        }
    }

    pub unsafe fn initialize_conditional_branch_target(
        &self,
        control_node: Ptr<ConditionalControlNode>,
        target: Ptr<BasicBlock>,
    ) {
        rt::dcheck!(!target.has_phi());
        if target.has_state() {
            // Not a fall-through branch, copy the state over.
            self.initialize_branch_target_register_values(control_node.cast(), target);
            return;
        }
        if target.is_edge_split_block() {
            self.initialize_empty_block_register_values(control_node.cast(), target);
        }
        // DCHECK_EQ(control_node->id() + 1, target->first_id());
        // DCHECK(AllUsedRegistersLiveAt(control_node, target));
    }

    pub unsafe fn allocate_control_node(&self, node: Ptr<ControlNode>, block: Ptr<BasicBlock>) {
        self.m().current_node = node.cast();
        // Only Throw can lazy deopt and throw so far.
        // DCHECK_EQ(node->properties().can_lazy_deopt(), node->Is<Throw>());
        // DCHECK_EQ(node->properties().can_throw(), node->Is<Throw>());
        if node.is::<{ NodeBase::OPCODE_OF_ABORT as u16 }>() {
            // Do nothing.
            // DCHECK(node->regalloc_info()->general_temporaries().is_empty());
            // DCHECK(node->regalloc_info()->double_temporaries().is_empty());
            // DCHECK_EQ(node->num_temporaries_needed<Register>(), 0);
            // DCHECK_EQ(node->num_temporaries_needed<DoubleRegister>(), 0);
            rt::dcheck!(NodeBase::input_count(&*node) == 0);
            // Either there are no special properties, or there's a call but it doesn't
            // matter because we'll abort anyway.
            // DCHECK_IMPLIES(node->properties() != OpProperties(0), node->properties() == OpProperties::Call() &&
            //     node->Is<Abort>());
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                rt::local!(t, ProcessingState);
                self.printing_visitor.process_control_node(node, {
                    self.get_current_state(t);
                    t
                });
            }
        } else if node.is::<{ NodeBase::OPCODE_OF_DEOPT as u16 }>() {
            // No temporaries.
            // DCHECK(node->regalloc_info()->general_temporaries().is_empty());
            // DCHECK(node->regalloc_info()->double_temporaries().is_empty());
            // DCHECK_EQ(node->num_temporaries_needed<Register>(), 0);
            // DCHECK_EQ(node->num_temporaries_needed<DoubleRegister>(), 0);
            rt::dcheck!(NodeBase::input_count(&*node) == 0);
            // DCHECK_EQ(node->properties(), OpProperties::EagerDeopt());
            self.allocate_eager_deopt(node.eager_deopt_info_mut());
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                rt::local!(t, ProcessingState);
                self.printing_visitor.process_control_node(node, {
                    self.get_current_state(t);
                    t
                });
            }
        } else if node.is::<{ NodeBase::OPCODE_OF_THROW as u16 }>() {
            self.allocate_node(node.cast());
        } else {
            let unconditional = node.try_cast_mut_unconditional_control_node();
            if !unconditional.is_null() {
                // No temporaries.
                // DCHECK(node->regalloc_info()->general_temporaries().is_empty());
                // DCHECK(node->regalloc_info()->double_temporaries().is_empty());
                // DCHECK_EQ(node->num_temporaries_needed<Register>(), 0);
                // DCHECK_EQ(node->num_temporaries_needed<DoubleRegister>(), 0);
                rt::dcheck!(NodeBase::input_count(&*node) == 0);
                rt::dcheck!(!NodeBase::properties(&*node).can_eager_deopt());
                rt::dcheck!(!NodeBase::properties(&*node).can_lazy_deopt());
                rt::dcheck!(!NodeBase::properties(&*node).needs_register_snapshot());
                rt::dcheck!(!NodeBase::properties(&*node).is_call());
                let predecessor_id = block.predecessor_id();
                let target = unconditional.target();
                if target.has_state() {
                    // Not a fallthrough.
                    self.initialize_branch_target_phis(predecessor_id, target);
                    self.merge_register_values(unconditional.cast(), target, predecessor_id);
                    if target.has_phi() {
                        let range = target.phis();
                        let begin = range.begin_mut();
                        let end = range.end_mut();
                        while !begin.eq(end) {
                            let phi = *begin.deref();
                            self.update_use(phi.input_mut(predecessor_id));
                            begin.inc();
                        }
                    }
                } else if target.is_edge_split_block() {
                    // MaglevOptimizer can rewrite control flow when folding conditionals.
                    // This can make a spurious edge split block connected by unconditional
                    // jumps.
                    // TODO(victorgomes): consider eliminating those empty blocks before
                    // regalloc.
                    self.initialize_empty_block_register_values(node, target);
                } else {
                    // Fallthrough.
                    // DCHECK_EQ(unconditional->id() + 1, target->first_id());
                    // DCHECK(AllUsedRegistersLiveAt(target));
                }
                // For JumpLoops, now update the uses of any node used in, but not defined
                // in the loop. This makes sure that such nodes' lifetimes are extended to
                // the entire body of the loop. This must be after phi initialisation so
                // that value dropping in the phi initialisation doesn't think these
                // extended lifetime nodes are dead.
                let jump_loop = node.try_cast_mut::<JumpLoop, { NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>();
                if !jump_loop.is_null() {
                    let range = jump_loop.used_nodes();
                    for mut input_pair in rt::values(range.begin(), range.end()) {
                        let input_node = input_pair.first;
                        let input_location = input_pair.second.p();
                        if !input_node.regalloc_info().has_register() && !input_node.regalloc_info().is_loadable() {
                            // If the value isn't loadable by the end of a loop (this can happen
                            // e.g. when a deferred throw doesn't spill it, and an exception
                            // handler drops the value)
                            self.spill(input_node);
                        }
                        self.update_use_value_node(input_node, input_location);
                    }
                }
                if V8_FLAGS.trace_maglev_regalloc.to_value() {
                    rt::local!(t, ProcessingState);
                    self.printing_visitor.process_control_node(node, {
                        self.get_current_state(t);
                        t
                    });
                }
            } else {
                // DCHECK(node->Is<ConditionalControlNode>() || node->Is<Return>());
                self.assign_inputs(node.cast());
                self.verify_inputs(node.cast());
                rt::dcheck!(!NodeBase::properties(&*node).can_eager_deopt());
                rt::dcheck!(!NodeBase::properties(&*node).can_lazy_deopt());
                if node.properties().is_call() {
                    self.spill_and_clear_registers();
                }
                rt::dcheck!(!NodeBase::properties(&*node).needs_register_snapshot());
                // DCHECK_EQ(general_registers.free() | node->regalloc_info()->general_temporaries(),
                //     general_registers.free());
                // DCHECK_EQ(double_registers.free() | node->regalloc_info()->double_temporaries(), double_registers.free());
                self.general_registers.clear_blocked();
                self.double_registers.clear_blocked();
                self.verify_register_state();
                if V8_FLAGS.trace_maglev_regalloc.to_value() {
                    rt::local!(t, ProcessingState);
                    self.printing_visitor.process_control_node(node, {
                        self.get_current_state(t);
                        t
                    });
                }
                // Finally, initialize the merge states of branch targets, including the
                // fallthrough, with the final state after all allocation
                let conditional = node.try_cast_mut_branch_control_node();
                if !conditional.is_null() {
                    self.initialize_conditional_branch_target(conditional.cast(), conditional.if_true());
                    self.initialize_conditional_branch_target(conditional.cast(), conditional.if_false());
                } else {
                    let control_node = node.try_cast_mut::<Switch, { NodeBase::OPCODE_OF_SWITCH as u16 }>();
                    if !control_node.is_null() {
                        let targets = control_node.targets();
                        let mut i: i32 = 0;
                        while i < control_node.size() {
                            self.initialize_conditional_branch_target(
                                control_node.base.base.base.p(),
                                targets.offset(i as isize).block_ptr(),
                            );
                            i += 1;
                        }
                        if control_node.has_fallthrough() {
                            self.initialize_conditional_branch_target(
                                control_node.base.base.base.p(),
                                control_node.fallthrough(),
                            );
                        }
                    }
                }
            }
        }
        self.verify_register_state();
    }

    pub unsafe fn set_loop_phi_register_hint_register(&self, phi: Ptr<Phi>, reg: Register) {
        let hint = UnallocatedOperand::with_policy_and_virtual_register(
            ExtendedPolicy::FIXED_REGISTER,
            reg.code() as i32,
            NO_VREG,
        );
        let range = phi.inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let input = begin.deref();
            if input.node().id() > phi.id() {
                input.node().set_hint(hint.base);
            }
            begin.inc();
        }
    }

    pub unsafe fn set_loop_phi_register_hint_xmm_register(&self, phi: Ptr<Phi>, reg: XMMRegister) {
        let hint = UnallocatedOperand::with_policy_and_virtual_register(
            ExtendedPolicy::FIXED_FP_REGISTER,
            reg.code() as i32,
            NO_VREG,
        );
        let range = phi.inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let input = begin.deref();
            if input.node().id() > phi.id() {
                input.node().set_hint(hint.base);
            }
            begin.inc();
        }
    }

    pub unsafe fn try_allocate_to_input(&self, phi: Ptr<Phi>) {
        // Try allocate phis to a register used by any of the inputs.
        let range = phi.inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let input = begin.deref();
            if input.operand().is_register() {
                // We assume Phi nodes only point to tagged values, and so they use a
                // general register.
                let reg = input.location().assigned_general_register();
                if self.general_registers.unblocked_free().has(reg) {
                    phi.result().set_allocated(self.force_allocate(reg, phi.cast()));
                    self.set_loop_phi_register_hint_register(phi, reg);
                    rt::dcheck!(self.general_registers.get_value(reg) == phi.cast());
                    if V8_FLAGS.trace_maglev_regalloc.to_value() {
                        {
                            rt::local!(t, ProcessingState);
                            self.printing_visitor.process(phi, {
                                self.get_current_state(t);
                                t
                            });
                        }
                        print_instruction_operand(
                            print_str(self.printing_visitor.os(), c"phi (reuse) ".p()),
                            input.operand(),
                        )
                        .shl(Some(endl_plain));
                    }
                    return;
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn try_allocate_to_input_spill_slot(&self, phi: Ptr<Phi>) -> bool {
        if !V8_FLAGS.maglev_reuse_stack_slots.to_value() {
            return false;
        }
        let double_slot = is_double_representation(
            phi.cast::<NodeTMixin<ValueNode, Phi>>().properties::<NodeBase>().value_representation(),
        );
        // Double slots aren't reused if they are larger than others.
        if double_slot && DOUBLE_SIZE != SYSTEM_POINTER_SIZE {
            return false;
        }
        // An input that dies at the jumps to this block leaves its slot to the phi,
        // and then there is nothing to move for it. Prefer the one that was defined
        // first: on most of the ways to a merge, a variable still has the value that
        // it had before they parted.
        let mut first: Ptr<ValueNode> = Ptr::null();
        let range = phi.inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            'next: {
                let input = begin.deref();
                let node = input.node();
                // The inputs from the back edge of a loop come later, and others can live
                // on after the phi.
                if node.id() >= phi.id() || node.live_range().end >= phi.id() {
                    break 'next;
                }
                if !first.is_null() && node.id() >= first.id() {
                    break 'next;
                }
                if node.regalloc_info().is_spilled() {
                    first = node;
                }
            }
            begin.inc();
        }
        if first.is_null() {
            return false;
        }
        let is_tagged = matches!(
            phi.cast::<NodeTMixin<ValueNode, Phi>>().properties::<NodeBase>().value_representation(),
            ValueRepresentation::Tagged
        );
        let slot = first.regalloc_info().spill_slot();
        if is_tagged != matches!(slot.representation(), MachineRepresentation::Tagged) {
            return false;
        }
        // The slot can already belong to another value.
        let slots: Ptr<SpillSlots> = if is_tagged { self.tagged.p() } else { self.untagged.p() };
        let freed_at = first.live_range().end;
        let it = lower_bound_with_comp_2(
            slots.free_slots.begin_mut(),
            slots.free_slots.end_mut(),
            freed_at.p(),
            |info: SpillSlotInfo, id: u32| info.freed_at_position < id,
        );
        while !eq_wrap_iter(it, slots.free_slots.end_mut())
            && it.freed_at_position == freed_at
            && it.slot_index != slot.index() as u32
        {
            it.inc();
        }
        if eq_wrap_iter(it, slots.free_slots.end_mut())
            || it.freed_at_position != freed_at
            || it.double_slot != double_slot
        {
            return false;
        }
        check_gt!(phi.cast::<ValueNode>().live_range().start, freed_at, c"phi->live_range().start > freed_at");
        slots.free_slots.erase_spill_slot_info(__wrap_iter::from_ptr(it));
        phi.cast::<ValueNode>().regalloc_info().spill(AllocatedOperand::new(
            LocationKind::STACK_SLOT,
            phi.cast::<ValueNode>().get_machine_representation(),
            slot.index(),
        ));
        true
    }

    pub unsafe fn add_move_before_current_node(
        &self,
        mut node: Ptr<ValueNode>,
        source: InstructionOperand,
        mut target: AllocatedOperand,
    ) {
        let mut gap_move: Ptr<Node> = if source.is_constant() {
            rt::dcheck!(is_constant_node(NodeBase::opcode(&*node)));
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_print_node_label(
                    print_str(
                        print_instruction_operand(
                            print_str(self.printing_visitor.os(), c"  constant gap move: ".p()),
                            target.base.base.p(),
                        ),
                        c" ← ".p(),
                    ),
                    Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                )
                .shl(Some(endl_plain));
            }
            NodeBase::make_usize_with_2_args::<
                ConstantGapMove,
                Ptr<Ptr<ValueNode>>,
                Ptr<AllocatedOperand>,
                _,
                _,
                0,
                { NodeBase::OPCODE_OF_CONSTANT_GAP_MOVE as u16 },
            >(self.compilation_info.zone(), 0, node.p(), target.p())
            .cast()
        } else {
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_instruction_operand(
                    print_str(
                        print_print_node_label(
                            print_str(
                                print_instruction_operand(
                                    print_str(self.printing_visitor.os(), c"  gap move: ".p()),
                                    target.base.base.p(),
                                ),
                                c" ← ".p(),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                        ),
                        c":".p(),
                    ),
                    source.p(),
                )
                .shl(Some(endl_plain));
            }
            NodeBase::make_usize_with_2_args::<
                GapMove,
                AllocatedOperand,
                Ptr<AllocatedOperand>,
                _,
                _,
                0,
                { NodeBase::OPCODE_OF_GAP_MOVE as u16 },
            >(
                self.compilation_info.zone(),
                0,
                Ptr::to(&mut AllocatedOperand::cast_instruction_operand(source.p())),
                target.p(),
            )
            .cast()
        };
        gap_move.set_regalloc_info(
            self.compilation_info
                .zone()
                .make(RegallocNodeInfo::new(self.compilation_info.zone(), gap_move.input_count())),
        );
        if self.compilation_info.has_graph_labeller() {
            self.graph_labeller().register_node(gap_move.cast());
        }
        let block = *self.graph.blocks().index_mut(self.current_block_id as usize);
        if self.node_it == block.nodes().end_mut() {
            rt::dcheck!(self.current_node.is_control_node());
            // We're at the control node, so append instead.
            block.nodes().push_back_copy(gap_move.p());
            self.m().node_it = block.nodes().end_mut();
        } else {
            // We should not add any gap move before a GetSecondReturnedValue.
            self.patches.emplace_back_block_patch(
                Ptr::to(&mut rt::ptr_diff(self.node_it, block.nodes().begin_mut())),
                gap_move.p(),
            );
        }
    }

    pub unsafe fn spill(&self, node: Ptr<ValueNode>) {
        if node.regalloc_info().is_loadable() {
            return;
        }
        self.allocate_spill_slot(node);
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_print_node_label(
                print_str(
                    print_instruction_operand(
                        print_str(self.printing_visitor.os(), c"  spill: ".p()),
                        Ptr::to(&mut node.regalloc_info().spill_slot().base.base),
                    ),
                    c" ← ".p(),
                ),
                Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
            )
            .shl(Some(endl_plain));
        }
    }

    pub unsafe fn assign_fixed_input(&self, input: Input) {
        let operand = UnallocatedOperand::cast_instruction_operand(input.operand());
        let node = input.node();
        let location = node.regalloc_info().allocation();
        match operand.extended_policy() {
            ExtendedPolicy::MUST_HAVE_REGISTER => {
                // Allocated in assign_arbitrary_register_input.
                if V8_FLAGS.trace_maglev_regalloc.to_value() {
                    print_str(
                        print_print_node_label(
                            print_str(self.printing_visitor.os(), c"- ".p()),
                            Ptr::to(&mut PrintNodeLabel::new(input.node().base.base.p())),
                        ),
                        c" has arbitrary register\n".p(),
                    );
                }
                return;
            }
            ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT => {
                // Allocated in assign_any_input.
                if V8_FLAGS.trace_maglev_regalloc.to_value() {
                    print_str(
                        print_print_node_label(
                            print_str(self.printing_visitor.os(), c"- ".p()),
                            Ptr::to(&mut PrintNodeLabel::new(input.node().base.base.p())),
                        ),
                        c" has arbitrary location\n".p(),
                    );
                }
                return;
            }
            ExtendedPolicy::FIXED_REGISTER => {
                let reg = RegisterBase::<Register>::from_code(operand.fixed_register_index() as i8);
                input.location().set_allocated(self.force_allocate(reg, node));
            }
            ExtendedPolicy::FIXED_FP_REGISTER => {
                let reg = RegisterBase::<XMMRegister>::from_code(operand.fixed_register_index() as i8);
                input.location().set_allocated(self.force_allocate_xmm_register(reg, node));
            }
            ExtendedPolicy::REGISTER_OR_SLOT
            | ExtendedPolicy::SAME_AS_INPUT
            | ExtendedPolicy::NONE
            | ExtendedPolicy::MUST_HAVE_SLOT => {
                unreachable!();
            }
        }
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(
                print_instruction_operand(
                    print_str(
                        print_print_node_label(
                            print_str(self.printing_visitor.os(), c"- ".p()),
                            Ptr::to(&mut PrintNodeLabel::new(input.node().base.base.p())),
                        ),
                        c" in forced ".p(),
                    ),
                    input.operand(),
                ),
                c"\n".p(),
            );
        }
        let allocated = AllocatedOperand::cast_instruction_operand(input.operand());
        if location.ne(allocated.base.base.p()) {
            self.add_move_before_current_node(node, location, allocated);
        }
        self.update_use(input);
        // Clear any hint that (probably) comes from this fixed use.
        input.node().regalloc_info().clear_hint();
    }

    pub unsafe fn mark_as_clobbered(&self, node: Ptr<ValueNode>, location: Ptr<AllocatedOperand>) {
        if node.use_double_register() {
            let reg = location.get_double_register();
            // DCHECK(double_registers.is_blocked(reg));
            self.drop_register_value_xmm_register(reg);
            self.double_registers.add_to_free(reg);
        } else {
            let reg = location.get_register();
            // DCHECK(general_registers.is_blocked(reg));
            self.drop_register_value(reg);
            self.general_registers.add_to_free(reg);
        }
    }
}

pub unsafe fn same_as_input(node: Ptr<ValueNode>, input: Input) -> bool {
    let operand = UnallocatedOperand::cast_instruction_operand(node.result().operand_mut());
    operand.has_same_as_input_policy() && input.eq(node.input_mut(operand.input_index()))
}

pub unsafe fn input_hint(node: Ptr<NodeBase>, input: Input) -> InstructionOperand {
    let value_node = node.try_cast_mut_value_node();
    if value_node.is_null() {
        return *input.node().regalloc_info().hint();
    }
    rt::dcheck!(Node::result(&*value_node).operand_mut().is_unallocated());
    if same_as_input(value_node, input) {
        *value_node.regalloc_info().hint()
    } else {
        *input.node().regalloc_info().hint()
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn assign_arbitrary_register_input(&self, result_node: Ptr<NodeBase>, input: Input) {
        // Already assigned in assign_fixed_input
        if !input.operand().is_unallocated() {
            return;
        }
        let operand = UnallocatedOperand::cast_instruction_operand(input.operand());
        if matches!(operand.extended_policy(), ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT) {
            // Allocated in assign_any_input.
            return;
        }
        rt::dcheck!(matches!(operand.extended_policy(), ExtendedPolicy::MUST_HAVE_REGISTER));
        let node = input.node();
        let is_clobbered = input.location().cloberred();
        let location: AllocatedOperand = 'at_once: {
            let hint = input_hint(result_node, input);
            let existing_register_location: InstructionOperand = if is_clobbered {
                // For clobbered inputs, we want to pick a different register than
                // non-clobbered inputs, so that we don't clobber those.
                if node.use_double_register() {
                    self.double_registers.try_choose_unblocked_input_register(node)
                } else {
                    self.general_registers.try_choose_unblocked_input_register(node)
                }
            } else {
                let value_node = result_node.try_cast_mut_value_node();
                // Only use the hint if it helps with the result's allocation due to
                // same-as-input policy. Otherwise this doesn't affect regalloc.
                let result_hint: InstructionOperand = if !value_node.is_null() && same_as_input(value_node, input) {
                    *value_node.regalloc_info().hint()
                } else {
                    InstructionOperand::new()
                };
                if node.use_double_register() {
                    self.double_registers.try_choose_input_register(node, result_hint.p())
                } else {
                    self.general_registers.try_choose_input_register(node, result_hint.p())
                }
            };
            // Reuse an existing register if possible.
            if existing_register_location.is_any_location_operand() {
                if V8_FLAGS.trace_maglev_regalloc.to_value() {
                    print_str(
                        print_instruction_operand(
                            print_str(
                                print_str(
                                    print_print_node_label(
                                        print_str(self.printing_visitor.os(), c"- ".p()),
                                        Ptr::to(&mut PrintNodeLabel::new(input.node().base.base.p())),
                                    ),
                                    c" in ".p(),
                                ),
                                if is_clobbered { c"clobbered ".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                            ),
                            existing_register_location.p(),
                        ),
                        c"\n".p(),
                    );
                }
                break 'at_once AllocatedOperand::cast_instruction_operand(existing_register_location.p());
            }
            // Otherwise, allocate a register for the node and load it in from there.
            let existing_location = node.regalloc_info().allocation();
            let allocation = self.allocate_register(node, hint.p());
            rt::dcheck!(existing_location.ne(allocation.base.base.p()));
            self.add_move_before_current_node(node, existing_location, allocation);
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_instruction_operand(
                                print_str(
                                    print_str(
                                        print_print_node_label(
                                            print_str(self.printing_visitor.os(), c"- ".p()),
                                            Ptr::to(&mut PrintNodeLabel::new(input.node().base.base.p())),
                                        ),
                                        c" in ".p(),
                                    ),
                                    if is_clobbered { c"clobbered ".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                                ),
                                allocation.base.base.p(),
                            ),
                            c" ← ".p(),
                        ),
                        Ptr::to(&mut node.regalloc_info().allocation()),
                    ),
                    c"\n".p(),
                );
            }
            allocation
        };
        input.location().set_allocated(location);
        self.update_use(input);
        // Only need to mark the location as clobbered if the node wasn't already
        // killed by update_use.
        if is_clobbered && !node.regalloc_info().has_no_more_uses() {
            self.mark_as_clobbered(node, location.p());
        }
        // Clobbered inputs should no longer be in the allocated location, as far as
        // the register allocator is concerned. This will happen either via
        // clobbering, or via this being the last use.
        // DCHECK_IMPLIES(is_clobbered, !IsInRegisterLocation(node, location));
    }

    pub unsafe fn assign_any_input(&self, input: Input) {
        // Already assigned in assign_fixed_input or assign_arbitrary_register_input.
        if !input.operand().is_unallocated() {
            return;
        }
        rt::dcheck!(matches!(
            UnallocatedOperand::cast_instruction_operand(input.operand()).extended_policy(),
            ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT
        ));
        let node = input.node();
        let location = node.regalloc_info().allocation();
        input.location().inject_location(location);
        if location.is_any_register() {
            let allocation = AllocatedOperand::cast_instruction_operand(location.p());
            if allocation.is_double_register() {
                self.double_registers.block(allocation.get_double_register());
            } else {
                self.general_registers.block(allocation.get_register());
            }
        }
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(
                print_instruction_operand(
                    print_str(
                        print_print_node_label(
                            print_str(self.printing_visitor.os(), c"- ".p()),
                            Ptr::to(&mut PrintNodeLabel::new(input.node().base.base.p())),
                        ),
                        c" in original ".p(),
                    ),
                    location.p(),
                ),
                c"\n".p(),
            );
        }
        self.update_use(input);
    }

    pub unsafe fn assign_inputs(&self, node: Ptr<NodeBase>) {
        // We allocate arbitrary register inputs after fixed inputs, since the fixed
        // inputs may clobber the arbitrarily chosen ones. Finally we assign the
        // location for the remaining inputs. Since inputs can alias a node, one of
        // the inputs could be assigned a register in assign_arbitrary_register_input
        // (and respectivelly its node location), therefore we wait until all
        // registers are allocated before assigning any location for these inputs.
        // TODO(dmercadier): consider using `for_all_inputs_in_regalloc_assignment_order` to
        // iterate the inputs. Since UseMarkingProcessor uses this helper to iterate
        // inputs, and it has to iterate them in the same order as this function,
        // using the iteration helper in both places would be better.
        let range = node.inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let input = begin.deref();
            self.assign_fixed_input(input);
            begin.inc();
        }
        self.assign_fixed_temporaries(node);
        let range_2 = node.inputs_mut();
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while !eq_iterator(begin_2, end_2) {
            let input = begin_2.deref();
            self.assign_arbitrary_register_input(node, input);
            begin_2.inc();
        }
        self.assign_arbitrary_temporaries(node);
        let range_3 = node.inputs_mut();
        let begin_3 = range_3.begin();
        let end_3 = range_3.end();
        while !eq_iterator(begin_3, end_3) {
            let input = begin_3.deref();
            self.assign_any_input(input);
            begin_3.inc();
        }
    }

    pub unsafe fn verify_inputs(&self, node: Ptr<NodeBase>) {}

    pub unsafe fn verify_register_state(&self) {}

    pub unsafe fn spill_registers(&self) {
        let mut spill = SpillRegistersClosure { this_: self.p() };
        self.general_registers.for_each_used_register(spill.p());
        self.double_registers.for_each_used_register(spill.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpillRegistersClosure {
    pub this_: Ptr<StraightForwardRegisterAllocator>,
}

impl SpillRegistersClosure {
    #[inline]
    pub unsafe fn call<reg_auto: Copy>(&self, reg: reg_auto, node: Ptr<ValueNode>) { self.this_.spill(node); }
}

pub trait Empty<RegisterT>: Sized {
    unsafe fn empty(&self) -> RegListBase<RegisterT>;
}

pub trait Used<RegisterT>: Sized {
    unsafe fn used(&self) -> RegListBase<RegisterT>;
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn spill_and_clear_registers(&self) {
        self.spill_and_clear_registers_with_registers(self.general_registers.p());
        self.spill_and_clear_registers_with_registers(self.double_registers.p());
    }

    pub unsafe fn clear_registers(&self) {
        self.clear_registers_with_registers(self.general_registers.p());
        self.clear_registers_with_registers(self.double_registers.p());
    }

    pub unsafe fn save_register_snapshot(&self, node: Ptr<NodeBase>) {
        let mut snapshot = RegisterSnapshot::new();
        self.general_registers.for_each_used_register_register({
            let snapshot = snapshot.p();
            move |reg: Register, node: Ptr<ValueNode>| {
                if matches!(node.properties().value_representation(), ValueRepresentation::Tagged) {
                    snapshot.live_tagged_registers.set(reg);
                }
            }
        });
        snapshot.live_registers = self.general_registers.used();
        snapshot.live_double_registers = self.double_registers.used();
        // If a value node, then the result register is removed from the snapshot.
        let value_node = node.try_cast_mut_value_node();
        if !value_node.is_null() {
            if value_node.use_double_register() {
                snapshot.live_double_registers.clear(to_double_register_value_location(value_node.result()));
            } else {
                let reg = to_register_value_location(value_node.result());
                snapshot.live_registers.clear(reg);
                snapshot.live_tagged_registers.clear(reg);
            }
        }
        if node.properties().can_eager_deopt() {
            // If we eagerly deopt after a deferred call, the registers saved by the
            // runtime call might not include the inputs into the eager deopt. Here, we
            // make sure that all the eager deopt registers are included in the
            // snapshot.
            let mut input = node.eager_deopt_info_mut().input_locations();
            node.eager_deopt_info_mut().for_each_input::<ValueNode>({
                let input = input.p();
                let snapshot = snapshot.p();
                move |node: Ptr<ValueNode>| {
                    if (*input).is_any_register() {
                        if (*input).is_double_register() {
                            snapshot.live_double_registers.set((*input).assigned_double_register());
                        } else {
                            snapshot.live_registers.set((*input).assigned_general_register());
                            if node.is_tagged() {
                                snapshot.live_tagged_registers.set((*input).assigned_general_register());
                            }
                        }
                    }
                    *input.m() = (*input).add(1);
                }
            });
            check_eq!(
                input,
                node.eager_deopt_info_mut().input_locations_end(),
                c"input == node->eager_deopt_info()->input_locations_end()"
            );
        }
        node.set_register_snapshot(snapshot);
    }

    pub unsafe fn allocate_spill_slot(&self, node: Ptr<ValueNode>) {
        rt::dcheck!(!node.regalloc_info().is_loadable());
        let phi = node.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
        if !phi.is_null() {
            if self.try_allocate_to_input_spill_slot(phi) {
                return;
            }
        }
        let is_tagged = matches!(node.properties().value_representation(), ValueRepresentation::Tagged);
        let slot_size: u32 = 1;
        let double_slot = is_double_representation(node.properties().value_representation());
        let slots: Ptr<SpillSlots> = if is_tagged { self.tagged.p() } else { self.untagged.p() };
        let representation = node.get_machine_representation();
        // TODO(victorgomes): We don't currently reuse double slots on arm.
        let free_slot: u32;
        if !V8_FLAGS.maglev_reuse_stack_slots.to_value() || slot_size > 1 || slots.free_slots.empty() {
            free_slot = (slots.top as u32).wrapping_add(slot_size).wrapping_sub(1);
            slots.m().top = slots.top.wrapping_add(slot_size as i32);
        } else {
            let start = node.live_range().start;
            let it = upper_bound(
                slots.free_slots.begin_mut(),
                slots.free_slots.end_mut(),
                start.p(),
                |s: u32, slot_info: SpillSlotInfo| slot_info.freed_at_position >= s,
            );
            // {it} points to the first invalid slot. Decrement it to get to the last
            // valid slot freed before {start}.
            if !eq_wrap_iter(it, slots.free_slots.begin_mut()) {
                it.dec();
            }
            // TODO(olivf): Currently we cannot mix double and normal stack slots since
            // the gap resolver treats them independently and cannot detect cycles via
            // shared slots.
            while !eq_wrap_iter(it, slots.free_slots.begin_mut()) {
                if it.double_slot == double_slot {
                    break;
                }
                it.dec();
            }
            if !eq_wrap_iter(it, slots.free_slots.begin_mut()) {
                check_eq!(double_slot, it.double_slot, c"double_slot == it->double_slot");
                check_gt!(start, it.freed_at_position, c"start > it->freed_at_position");
                free_slot = it.slot_index;
                slots.free_slots.erase_spill_slot_info(__wrap_iter::from_ptr(it));
            } else {
                let v = slots.top;
                slots.m().top = v.wrapping_add(1);
                free_slot = v as u32;
            }
        }
        node.regalloc_info().spill(AllocatedOperand::new(LocationKind::STACK_SLOT, representation, free_slot as i32));
    }

    pub unsafe fn allocate_register(&self, node: Ptr<ValueNode>, hint: Ptr<InstructionOperand>) -> AllocatedOperand {
        if node.use_double_register() {
            if self.double_registers.unblocked_free_is_empty() {
                self.free_unblocked_register(RegListBase::<XMMRegister>::new());
            }
            self.double_registers.allocate_register(node, hint)
        } else {
            if self.general_registers.unblocked_free_is_empty() {
                self.free_unblocked_register(RegListBase::<Register>::new());
            }
            self.general_registers.allocate_register(node, hint)
        }
    }

    pub unsafe fn is_current_node_last_use_of(&self, node: Ptr<ValueNode>) -> bool {
        node.live_range().end == self.current_node.id()
    }

    pub unsafe fn allocate_register_at_end(&self, node: Ptr<ValueNode>) -> AllocatedOperand {
        let hint = *node.regalloc_info().hint();
        if node.use_double_register() {
            self.ensure_free_register_at_end::<XMMRegister>(hint.p());
            self.double_registers.allocate_register(node, hint.p())
        } else {
            self.ensure_free_register_at_end::<Register>(hint.p());
            self.general_registers.allocate_register(node, hint.p())
        }
    }

    pub unsafe fn force_allocate_register_frame_state_register(
        &self,
        registers: Ptr<RegisterFrameState<Register>>,
        reg: Register,
        node: Ptr<ValueNode>,
    ) -> AllocatedOperand {
        // DCHECK(!registers.is_blocked(reg));
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(
                print_print_node_label(
                    print_str(
                        print_register(print_str(self.printing_visitor.os(), c"  forcing ".p()), reg),
                        c" to ".p(),
                    ),
                    Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                ),
                c"...\n".p(),
            );
        }
        if registers.free().has(reg) {
            // If it's already free, remove it from the free list.
            registers.remove_from_free(reg);
        } else if registers.get_value(reg) == node {
            registers.block(reg);
            return AllocatedOperand::new(LocationKind::REGISTER, node.get_machine_representation(), reg.code() as i32);
        } else {
            // DCHECK(!registers.is_blocked(reg));
            self.drop_register_value_register_frame_state_register(registers, reg, false);
        }
        // DCHECK(!registers.free().has(reg));
        registers.unblock(reg);
        registers.set_value(reg, node);
        AllocatedOperand::new(LocationKind::REGISTER, node.get_machine_representation(), reg.code() as i32)
    }

    pub unsafe fn force_allocate_register_frame_state_xmm_register(
        &self,
        registers: Ptr<RegisterFrameState<XMMRegister>>,
        reg: XMMRegister,
        node: Ptr<ValueNode>,
    ) -> AllocatedOperand {
        // DCHECK(!registers.is_blocked(reg));
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(
                print_print_node_label(
                    print_str(
                        print_xmm_register(print_str(self.printing_visitor.os(), c"  forcing ".p()), reg),
                        c" to ".p(),
                    ),
                    Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                ),
                c"...\n".p(),
            );
        }
        if registers.free().has(reg) {
            // If it's already free, remove it from the free list.
            registers.remove_from_free(reg);
        } else if registers.get_value(reg) == node {
            registers.block(reg);
            return AllocatedOperand::new(LocationKind::REGISTER, node.get_machine_representation(), reg.code() as i32);
        } else {
            // DCHECK(!registers.is_blocked(reg));
            self.drop_register_value_register_frame_state_xmm_register(registers, reg, false);
        }
        // DCHECK(!registers.free().has(reg));
        registers.unblock(reg);
        registers.set_value(reg, node);
        AllocatedOperand::new(LocationKind::REGISTER, node.get_machine_representation(), reg.code() as i32)
    }

    // DCHECK(!node->use_double_register());
    pub unsafe fn force_allocate(&self, reg: Register, node: Ptr<ValueNode>) -> AllocatedOperand {
        self.force_allocate_register_frame_state_register(self.general_registers.p(), reg, node)
    }

    // DCHECK(node->use_double_register());
    pub unsafe fn force_allocate_xmm_register(&self, reg: XMMRegister, node: Ptr<ValueNode>) -> AllocatedOperand {
        self.force_allocate_register_frame_state_xmm_register(self.double_registers.p(), reg, node)
    }

    pub unsafe fn force_allocate_const_input(&self, input: ConstInput, node: Ptr<ValueNode>) -> AllocatedOperand {
        if input.location().is_double_register() {
            let reg = input.location().assigned_double_register();
            self.drop_register_value_at_end(reg, false);
            self.force_allocate_xmm_register(reg, node)
        } else {
            let reg = input.location().assigned_general_register();
            self.drop_register_value_at_end(reg, false);
            self.force_allocate(reg, node)
        }
    }
}

pub unsafe fn operand_for_node_register_register(node: Ptr<ValueNode>, reg: Register) -> AllocatedOperand {
    AllocatedOperand::new(LocationKind::REGISTER, node.get_machine_representation(), reg.code() as i32)
}

pub unsafe fn operand_for_node_register_xmm_register(node: Ptr<ValueNode>, reg: XMMRegister) -> AllocatedOperand {
    AllocatedOperand::new(LocationKind::REGISTER, node.get_machine_representation(), reg.code() as i32)
}

rt::forward!(Ptr<ValueNode> as OperandForNodeRegister<Register>: operand_for_node_register(node: Self, reg: Register) -> AllocatedOperand = operand_for_node_register_register);
rt::forward!(Ptr<ValueNode> as OperandForNodeRegister<XMMRegister>: operand_for_node_register(node: Self, reg: XMMRegister) -> AllocatedOperand = operand_for_node_register_xmm_register);

pub trait ResultRegisters<T>: Sized {
    unsafe fn result_registers(&self) -> RegListBase<T>;
}

pub trait OperandForNodeRegister<RegisterT>: Sized {
    unsafe fn operand_for_node_register(node: Ptr<ValueNode>, reg: RegisterT) -> AllocatedOperand;
}

pub trait SetValue<RegisterT>: Sized {
    unsafe fn set_value(&self, reg: RegisterT, node: Ptr<ValueNode>);
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn assign_fixed_temporaries_register_frame_state_register(
        &self,
        registers: Ptr<RegisterFrameState<Register>>,
        node: Ptr<NodeBase>,
    ) {
        let fixed_temporaries = *node.regalloc_info().temporaries_register();
        // Make sure that any initially set temporaries are definitely free.
        let begin = fixed_temporaries.begin();
        let end = fixed_temporaries.end();
        while begin.ne(end) {
            let reg = begin.deref();
            // DCHECK(!registers.is_blocked(reg));
            if !registers.free().has(reg) {
                self.drop_register_value_register_frame_state_register(registers, reg, false);
                registers.add_to_free(reg);
            }
            registers.block(reg);
            begin.inc();
        }
        if V8_FLAGS.trace_maglev_regalloc.to_value() && !fixed_temporaries.is_empty() {
            print_str(
                reglist_base::print_register(
                    print_str(self.printing_visitor.os(), c"Fixed Temporaries: ".p()),
                    fixed_temporaries,
                ),
                c"\n".p(),
            );
        }
        // After allocating the specific/fixed temporary registers, we empty the node
        // set, so that it is used to allocate only the arbitrary/available temporary
        // register that is going to be inserted in the scratch scope.
        *node.regalloc_info().temporaries_register().m() = RegListBase::new();
    }

    pub unsafe fn assign_fixed_temporaries_register_frame_state_xmm_register(
        &self,
        registers: Ptr<RegisterFrameState<XMMRegister>>,
        node: Ptr<NodeBase>,
    ) {
        let fixed_temporaries = *node.regalloc_info().temporaries_xmm_register();
        // Make sure that any initially set temporaries are definitely free.
        let begin = fixed_temporaries.begin();
        let end = fixed_temporaries.end();
        while begin.ne(end) {
            let reg = begin.deref();
            // DCHECK(!registers.is_blocked(reg));
            if !registers.free().has(reg) {
                self.drop_register_value_register_frame_state_xmm_register(registers, reg, false);
                registers.add_to_free(reg);
            }
            registers.block(reg);
            begin.inc();
        }
        if V8_FLAGS.trace_maglev_regalloc.to_value() && !fixed_temporaries.is_empty() {
            print_str(
                reglist_base::print_xmm_register(
                    print_str(self.printing_visitor.os(), c"Fixed Double Temporaries: ".p()),
                    fixed_temporaries,
                ),
                c"\n".p(),
            );
        }
        // After allocating the specific/fixed temporary registers, we empty the node
        // set, so that it is used to allocate only the arbitrary/available temporary
        // register that is going to be inserted in the scratch scope.
        *node.regalloc_info().temporaries_xmm_register().m() = RegListBase::new();
    }

    pub unsafe fn assign_fixed_temporaries(&self, node: Ptr<NodeBase>) {
        self.assign_fixed_temporaries_register_frame_state_register(self.general_registers.p(), node);
        self.assign_fixed_temporaries_register_frame_state_xmm_register(self.double_registers.p(), node);
    }
}

pub unsafe fn get_reserved_registers<RegisterT: Copy, const N: u32>(node_base: Ptr<NodeBase>) -> RegListBase<RegisterT>
where
    RegListBase<RegisterT>: Set<RegisterT>,
    Ptr<InstructionOperand>: GetRegisterHint<RegisterT>,
    RegisterT: New,
{
    if !node_base.is_value_node() {
        return RegListBase::new();
    }
    let node = (*node_base).cast_mut::<ValueNode>();
    let operand = UnallocatedOperand::cast_instruction_operand(node.result().operand_mut());
    let reserved = RegListBase::<RegisterT>::from_initializer_list(initializer_list::of(&[node
        .regalloc_info()
        .get_register_hint::<RegisterT>(
    )]));
    if matches!(operand.basic_policy(), BasicPolicy::FIXED_SLOT) {
        // DCHECK(node->Is<InitialValue>());
        return reserved;
    }
    if operand.extended_policy() as u32 == N {
        <RegListBase<RegisterT> as Set<RegisterT>>::set(
            &reserved,
            RegisterBase::<RegisterT>::from_code(operand.fixed_register_index() as i8),
        );
    }
    reserved
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn assign_arbitrary_temporaries_register_frame_state_register(
        &self,
        registers: Ptr<RegisterFrameState<Register>>,
        node: Ptr<NodeBase>,
    ) {
        let num_temporaries_needed = node
            .num_temporaries_needed::<48, 2, { BitField::<u8, 48, 2, usize>::MASK_U8 }, { BIT_FIELD_SHIFT_48 }>()
            as i32;
        if num_temporaries_needed == 0 {
            return;
        }
        // DCHECK_GT(num_temporaries_needed, 0);
        let temporaries = *node.regalloc_info().temporaries_register();
        // DCHECK(temporaries.is_empty());
        let mut remaining_temporaries_needed = num_temporaries_needed;
        // If the node is a ValueNode with a fixed result register, we should not
        // assign a temporary to the result register, nor its hint.
        let reserved = get_reserved_registers::<Register, { ExtendedPolicy::FIXED_REGISTER as u32 }>(node);
        let range = registers.unblocked_free().sub(reserved);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            registers.block(reg);
            // DCHECK(!temporaries.has(reg));
            temporaries.set(reg);
            remaining_temporaries_needed = remaining_temporaries_needed.wrapping_sub(1);
            if remaining_temporaries_needed == 0 {
                break;
            }
            begin.inc();
        }
        // Free extra registers if necessary.
        for _ in 0..remaining_temporaries_needed {
            // DCHECK((registers.unblocked_free() - reserved).is_empty());
            let reg = self.free_unblocked_register(reserved);
            registers.block(reg);
            // DCHECK(!temporaries.has(reg));
            temporaries.set(reg);
        }
        // DCHECK_GE(temporaries.Count(), num_temporaries_needed);
        *node.regalloc_info().temporaries_register().m() = temporaries;
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(
                reglist_base::print_register(print_str(self.printing_visitor.os(), c"Temporaries: ".p()), temporaries),
                c"\n".p(),
            );
        }
    }

    pub unsafe fn assign_arbitrary_temporaries_register_frame_state_xmm_register(
        &self,
        registers: Ptr<RegisterFrameState<XMMRegister>>,
        node: Ptr<NodeBase>,
    ) {
        let num_temporaries_needed = node
            .num_temporaries_needed::<50, 1, { BitField::<u8, 50, 1, usize>::MASK_U8 }, { BIT_FIELD_SHIFT_50 }>()
            as i32;
        if num_temporaries_needed == 0 {
            return;
        }
        // DCHECK_GT(num_temporaries_needed, 0);
        let temporaries = *node.regalloc_info().temporaries_xmm_register();
        // DCHECK(temporaries.is_empty());
        let mut remaining_temporaries_needed = num_temporaries_needed;
        // If the node is a ValueNode with a fixed result register, we should not
        // assign a temporary to the result register, nor its hint.
        let reserved = get_reserved_registers::<XMMRegister, { ExtendedPolicy::FIXED_FP_REGISTER as u32 }>(node);
        let range = registers.unblocked_free().sub(reserved);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let reg = begin.deref();
            registers.block(reg);
            // DCHECK(!temporaries.has(reg));
            temporaries.set(reg);
            remaining_temporaries_needed = remaining_temporaries_needed.wrapping_sub(1);
            if remaining_temporaries_needed == 0 {
                break;
            }
            begin.inc();
        }
        // Free extra registers if necessary.
        for _ in 0..remaining_temporaries_needed {
            // DCHECK((registers.unblocked_free() - reserved).is_empty());
            let reg = self.free_unblocked_register(reserved);
            registers.block(reg);
            // DCHECK(!temporaries.has(reg));
            temporaries.set(reg);
        }
        // DCHECK_GE(temporaries.Count(), num_temporaries_needed);
        *node.regalloc_info().temporaries_xmm_register().m() = temporaries;
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(
                reglist_base::print_xmm_register(
                    print_str(self.printing_visitor.os(), c"Double Temporaries: ".p()),
                    temporaries,
                ),
                c"\n".p(),
            );
        }
    }

    pub unsafe fn assign_arbitrary_temporaries(&self, node: Ptr<NodeBase>) {
        self.assign_arbitrary_temporaries_register_frame_state_register(self.general_registers.p(), node);
        self.assign_arbitrary_temporaries_register_frame_state_xmm_register(self.double_registers.p(), node);
    }

    pub unsafe fn for_each_merge_point_register_state_initialize_register_values_closure(
        &self,
        merge_point_state: Ptr<MergePointRegisterState>,
        f: Ptr<InitializeRegisterValuesClosure>,
    ) {
        merge_point_state.for_each_general_register_closure(move |reg: Register, state: RegisterState| {
            f.call(self.general_registers.p(), reg, state);
        });
        merge_point_state.for_each_double_register_closure(move |reg: XMMRegister, state: RegisterState| {
            f.call(self.double_registers.p(), reg, state);
        });
    }

    pub unsafe fn for_each_merge_point_register_state_initialize_branch_target_register_values_closure(
        &self,
        merge_point_state: Ptr<MergePointRegisterState>,
        f: Ptr<InitializeBranchTargetRegisterValuesClosure>,
    ) {
        merge_point_state.for_each_general_register(move |reg: Register, state: Ptr<RegisterState>| {
            f.call(self.general_registers.p(), reg, state);
        });
        merge_point_state.for_each_double_register(move |reg: XMMRegister, state: Ptr<RegisterState>| {
            f.call(self.double_registers.p(), reg, state);
        });
    }

    pub unsafe fn for_each_merge_point_register_state_initialize_empty_block_register_values_closure(
        &self,
        merge_point_state: Ptr<MergePointRegisterState>,
        f: Ptr<InitializeEmptyBlockRegisterValuesClosure>,
    ) {
        merge_point_state.for_each_general_register(move |reg: Register, state: Ptr<RegisterState>| {
            f.call(self.general_registers.p(), reg, state);
        });
        merge_point_state.for_each_double_register(move |reg: XMMRegister, state: Ptr<RegisterState>| {
            f.call(self.double_registers.p(), reg, state);
        });
    }

    pub unsafe fn for_each_merge_point_register_state_merge_register_values_closure(
        &self,
        merge_point_state: Ptr<MergePointRegisterState>,
        f: Ptr<MergeRegisterValuesClosure>,
    ) {
        merge_point_state.for_each_general_register(move |reg: Register, state: Ptr<RegisterState>| {
            f.call_register(self.general_registers.p(), reg, state);
        });
        merge_point_state.for_each_double_register(move |reg: XMMRegister, state: Ptr<RegisterState>| {
            f.call_xmm_register(self.double_registers.p(), reg, state);
        });
    }

    pub unsafe fn clear_register_values(&self) {
        let clear_register_state = ClearRegisterValuesClosure { _empty: 0 };
        clear_register_state.call(self.general_registers.p());
        clear_register_state.call(self.double_registers.p());
        // All registers should be free by now.
        // DCHECK_EQ(general_registers.unblocked_free(), MaglevAssembler::get_allocatable_registers());
        // DCHECK_EQ(double_registers.unblocked_free(), MaglevAssembler::get_allocatable_double_registers());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearRegisterValuesClosure {
    pub _empty: u8,
}

impl ClearRegisterValuesClosure {
    #[inline]
    pub unsafe fn call<T: Copy>(&self, registers: Ptr<RegisterFrameState<T>>)
    where
        RegisterFrameState<T>: Used<T> + GetValue<T>,
        T: New,
        RegallocValueNodeInfo: ClearRegisters<T>,
    {
        while !<RegisterFrameState<T> as Used<T>>::used(&registers).is_empty() {
            let reg = <RegisterFrameState<T> as Used<T>>::used(&registers).first();
            let node = <RegisterFrameState<T> as GetValue<T>>::get_value(&registers, reg);
            registers.free_registers_used_by(node);
            // DCHECK(!registers.used().has(reg));
        }
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn initialize_register_values(&self, target_state: Ptr<MergePointRegisterState>) {
        // First clear the register state.
        self.clear_register_values();
        // Then fill it in with target information.
        let mut fill = InitializeRegisterValuesClosure { _empty: 0 };
        self.for_each_merge_point_register_state_initialize_register_values_closure(target_state, fill.p());
        // SetValue will have blocked registers, unblock them.
        self.general_registers.clear_blocked();
        self.double_registers.clear_blocked();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeRegisterValuesClosure {
    pub _empty: u8,
}

impl InitializeRegisterValuesClosure {
    #[inline]
    pub unsafe fn call<reg_auto: Copy>(
        &self,
        registers: Ptr<RegisterFrameState<reg_auto>>,
        reg: reg_auto,
        state: RegisterState,
    ) where
        RegListBase<reg_auto>: Clear<reg_auto>,
        RegisterFrameState<reg_auto>: SetValue<reg_auto>,
    {
        let mut node = Ptr::<ValueNode>::null();
        let mut merge = Ptr::<RegisterMerge>::null();
        load_merge_state_value_node(state, node.p(), merge.p());
        if !node.is_null() {
            registers.remove_from_free(reg);
            <RegisterFrameState<reg_auto> as SetValue<reg_auto>>::set_value(&registers, reg, node);
            // DCHECK(!state.get_payload().is_merge);
        }
    }
}

impl StraightForwardRegisterAllocator {
    /// If a node needs a register before the first call and after the last call of
    /// the loop, initialize the merge state with a register for this node to avoid
    /// an unnecessary spill + reload on every iteration.
    pub unsafe fn hoist_loop_reloads_register(
        &self,
        target: Ptr<BasicBlock>,
        registers: Ptr<RegisterFrameState<Register>>,
    ) {
        let info = raw_hash_set_2::<FlatHashMapPolicy<u32, RegallocLoopInfo>>::find_mut::<
            u32,
            map_slot_type<u32, RegallocLoopInfo>,
            Hash<u32>,
        >(&self.regalloc_info.loop_info, Ptr::to(&mut target.id()));
        if eq_2(
            info.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<u32, RegallocLoopInfo>>::end_mut::<
                map_slot_type<u32, RegallocLoopInfo>,
            >(&self.regalloc_info.loop_info)),
        ) {
            return;
        }
        let range = info.arrow().second.reload_hints.p();
        for node in rt::values(range.begin_mut(), range.end_mut()) {
            let node_info = node.regalloc_info();
            // DCHECK(general_registers.blocked().is_empty());
            if registers.free().is_empty() {
                break;
            }
            if node_info.has_register() {
                continue;
            }
            // The value is in a liveness hole, don't try to reload it.
            if !node_info.is_loadable() {
                continue;
            }
            if node.use_double_register() || (!node.use_double_register() && false) {
                continue;
            }
            let mut target_reg = node_info.get_register_hint::<Register>();
            if !registers.free().has(target_reg) {
                target_reg = registers.free().first();
            }
            let target_operand = AllocatedOperand::new(
                LocationKind::REGISTER,
                node.get_machine_representation(),
                target_reg.code() as i32,
            );
            registers.remove_from_free(target_reg);
            registers.set_value_without_blocking(target_reg, node);
            self.add_move_before_current_node(node, node_info.loadable_slot(), target_operand);
        }
    }

    pub unsafe fn hoist_loop_reloads_xmm_register(
        &self,
        target: Ptr<BasicBlock>,
        registers: Ptr<RegisterFrameState<XMMRegister>>,
    ) {
        let info = raw_hash_set_2::<FlatHashMapPolicy<u32, RegallocLoopInfo>>::find_mut::<
            u32,
            map_slot_type<u32, RegallocLoopInfo>,
            Hash<u32>,
        >(&self.regalloc_info.loop_info, Ptr::to(&mut target.id()));
        if eq_2(
            info.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<u32, RegallocLoopInfo>>::end_mut::<
                map_slot_type<u32, RegallocLoopInfo>,
            >(&self.regalloc_info.loop_info)),
        ) {
            return;
        }
        let range = info.arrow().second.reload_hints.p();
        for node in rt::values(range.begin_mut(), range.end_mut()) {
            let node_info = node.regalloc_info();
            // DCHECK(general_registers.blocked().is_empty());
            if registers.free().is_empty() {
                break;
            }
            if node_info.has_register() {
                continue;
            }
            // The value is in a liveness hole, don't try to reload it.
            if !node_info.is_loadable() {
                continue;
            }
            if !node.use_double_register() {
                continue;
            }
            let mut target_reg = node_info.get_register_hint::<XMMRegister>();
            if !registers.free().has(target_reg) {
                target_reg = registers.free().first();
            }
            let target_operand = AllocatedOperand::new(
                LocationKind::REGISTER,
                node.get_machine_representation(),
                target_reg.code() as i32,
            );
            registers.remove_from_free(target_reg);
            registers.set_value_without_blocking(target_reg, node);
            self.add_move_before_current_node(node, node_info.loadable_slot(), target_operand);
        }
    }

    /// Same as above with spills: if the node does not need a register before the
    /// first call and after the last call of the loop, keep it spilled in the merge
    /// state to avoid an unnecessary reload + spill on every iteration.
    pub unsafe fn hoist_loop_spills(&self, target: Ptr<BasicBlock>) {
        let info = raw_hash_set_2::<FlatHashMapPolicy<u32, RegallocLoopInfo>>::find_mut::<
            u32,
            map_slot_type<u32, RegallocLoopInfo>,
            Hash<u32>,
        >(&self.regalloc_info.loop_info, Ptr::to(&mut target.id()));
        if eq_2(
            info.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<u32, RegallocLoopInfo>>::end_mut::<
                map_slot_type<u32, RegallocLoopInfo>,
            >(&self.regalloc_info.loop_info)),
        ) {
            return;
        }
        let range = info.arrow().second.spill_hints.p();
        for node in rt::values(range.begin_mut(), range.end_mut()) {
            let node_info = node.regalloc_info();
            if !node_info.has_register() {
                continue;
            }
            // Do not move to a different register, the goal is to keep the value
            // spilled on the back-edge.
            let force_spill = true;
            if node.use_double_register() {
                let range_2 = node_info.result_registers_xmm_register();
                let begin = range_2.begin();
                let end = range_2.end();
                while begin.ne(end) {
                    let reg = begin.deref();
                    self.drop_register_value_at_end(reg, force_spill);
                    begin.inc();
                }
            } else {
                let range_2 = node_info.result_registers_register();
                let begin = range_2.begin();
                let end = range_2.end();
                while begin.ne(end) {
                    let reg = begin.deref();
                    self.drop_register_value_at_end(reg, force_spill);
                    begin.inc();
                }
            }
        }
    }

    pub unsafe fn initialize_branch_target_register_values(
        &self,
        mut source: Ptr<ControlNode>,
        mut target: Ptr<BasicBlock>,
    ) {
        rt::dcheck!(!target.state().has_register_state());
        let target_state = self.compilation_info.zone().make_merge_point_register_state();
        let mut init = InitializeBranchTargetRegisterValuesClosure { source: source.p(), target: target.p() };
        self.hoist_loop_reloads_register(target, self.general_registers.p());
        self.hoist_loop_reloads_xmm_register(target, self.double_registers.p());
        self.hoist_loop_spills(target);
        self.for_each_merge_point_register_state_initialize_branch_target_register_values_closure(
            target_state,
            init.p(),
        );
        target.state().set_register_state(target_state);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeBranchTargetRegisterValuesClosure {
    pub source: Ptr<Ptr<ControlNode>>,
    pub target: Ptr<Ptr<BasicBlock>>,
}

impl InitializeBranchTargetRegisterValuesClosure {
    #[inline]
    pub unsafe fn call<reg_auto: Copy>(
        &self,
        registers: Ptr<RegisterFrameState<reg_auto>>,
        reg: reg_auto,
        state: Ptr<RegisterState>,
    ) where
        RegListBase<reg_auto>: Has<reg_auto>,
        RegisterFrameState<reg_auto>: GetValue<reg_auto>,
    {
        let mut node: Ptr<ValueNode> = Ptr::null();
        // DCHECK(registers.blocked().is_empty());
        if !<RegListBase<reg_auto> as Has<reg_auto>>::has(&registers.free(), reg) {
            node = <RegisterFrameState<reg_auto> as GetValue<reg_auto>>::get_value(&registers, reg);
            if !is_live_at_target(node, *self.source, *self.target) {
                node = Ptr::null();
            }
        }
        *state.m() = RegisterState::with_pointer_and_payload::<rt::c_void>(node.cast(), INITIALIZED_NODE);
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn initialize_empty_block_register_values(
        &self,
        mut source: Ptr<ControlNode>,
        mut target: Ptr<BasicBlock>,
    ) {
        rt::dcheck!(target.is_edge_split_block());
        let register_state = self.compilation_info.zone().make_merge_point_register_state();
        let mut init = InitializeEmptyBlockRegisterValuesClosure { source: source.p(), target: target.p() };
        self.for_each_merge_point_register_state_initialize_empty_block_register_values_closure(
            register_state,
            init.p(),
        );
        target.set_edge_split_block_register_state(register_state);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeEmptyBlockRegisterValuesClosure {
    pub source: Ptr<Ptr<ControlNode>>,
    pub target: Ptr<Ptr<BasicBlock>>,
}

impl InitializeEmptyBlockRegisterValuesClosure {
    #[inline]
    pub unsafe fn call<reg_auto: Copy>(
        &self,
        registers: Ptr<RegisterFrameState<reg_auto>>,
        reg: reg_auto,
        state: Ptr<RegisterState>,
    ) where
        RegListBase<reg_auto>: Has<reg_auto>,
        RegisterFrameState<reg_auto>: GetValue<reg_auto>,
    {
        let mut node: Ptr<ValueNode> = Ptr::null();
        // DCHECK(registers.blocked().is_empty());
        if !<RegListBase<reg_auto> as Has<reg_auto>>::has(&registers.free(), reg) {
            node = <RegisterFrameState<reg_auto> as GetValue<reg_auto>>::get_value(&registers, reg);
            if !is_live_at_target(node, *self.source, *self.target) {
                node = Ptr::null();
            }
        }
        *state.m() = RegisterState::with_pointer_and_payload::<rt::c_void>(node.cast(), INITIALIZED_NODE);
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn merge_register_values(
        &self,
        mut control: Ptr<ControlNode>,
        mut target: Ptr<BasicBlock>,
        mut predecessor_id: i32,
    ) {
        if target.is_edge_split_block() {
            self.initialize_empty_block_register_values(control, target);
            return;
        }
        if !target.state().has_register_state() {
            // This is the first block we're merging, initialize the values.
            self.initialize_branch_target_register_values(control, target);
            return;
        }
        let target_state = target.state().register_state();
        if V8_FLAGS.trace_maglev_regalloc.to_value() {
            print_str(self.printing_visitor.os(), c"Merging registers...\n".p());
        }
        let mut predecessor_count = target.state().predecessor_count() as i32;
        let mut merge = MergeRegisterValuesClosure {
            control: control.p(),
            target: target.p(),
            this_: self.p(),
            predecessor_id: predecessor_id.p(),
            predecessor_count: predecessor_count.p(),
        };
        self.for_each_merge_point_register_state_merge_register_values_closure(target_state, merge.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeRegisterValuesClosure {
    pub control: Ptr<Ptr<ControlNode>>,
    pub target: Ptr<Ptr<BasicBlock>>,
    pub this_: Ptr<StraightForwardRegisterAllocator>,
    pub predecessor_id: Ptr<i32>,
    pub predecessor_count: Ptr<i32>,
}

impl MergeRegisterValuesClosure {
    #[inline]
    pub unsafe fn call_register(
        &self,
        registers: Ptr<RegisterFrameState<Register>>,
        reg: Register,
        state: Ptr<RegisterState>,
    ) {
        let mut node = Ptr::<ValueNode>::null();
        let mut merge = Ptr::<RegisterMerge>::null();
        load_merge_state_value_node(*state, node.p(), merge.p());
        // This isn't quite the right machine representation for Int32 nodes, but
        // those are stored in the same registers as Tagged nodes so in this case it
        // doesn't matter.
        let mach_repr = MachineRepresentation::Tagged;
        let register_info = AllocatedOperand::new(LocationKind::REGISTER, mach_repr, reg.code() as i32);
        let mut incoming: Ptr<ValueNode> = Ptr::null();
        // DCHECK(registers.blocked().is_empty());
        if !registers.free().has(reg) {
            incoming = registers.get_value(reg);
            if !is_live_at_target(incoming, *self.control, *self.target) {
                if V8_FLAGS.trace_maglev_regalloc.to_value() {
                    print_str(
                        print_print_node_label(
                            print_str(
                                print_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                                c" - incoming node ".p(),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(incoming.base.base.p())),
                        ),
                        c" dead at target\n".p(),
                    );
                }
                incoming = Ptr::null();
            }
        }
        if incoming == node {
            // We're using the same register as the target already has. If registers
            // are merged, add input information.
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                if !node.is_null() {
                    print_str(
                        print_print_node_label(
                            print_str(
                                print_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                                c" - incoming node same as node: ".p(),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                        ),
                        c"\n".p(),
                    );
                }
            }
            if !merge.is_null() {
                *merge.operand(*self.predecessor_id as usize).m() = register_info.base.base;
            }
            return;
        }
        if node.is_null() {
            // Don't load new nodes at loop headers.
            if (*self.control).is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>() {
                return;
            }
        } else if !node.regalloc_info().is_loadable() && !node.regalloc_info().has_register() {
            // If we have a node already, but can't load it here, we must be in a
            // liveness hole for it, so nuke the merge state.
            // This can only happen for conversion nodes, as they can split and take
            // over the liveness of the node they are converting.
            // TODO(v8:7700): Overeager DCHECK.
            // DCHECK(node->is_conversion());
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_print_node_label(
                        print_str(
                            print_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                            c" - can't load ".p(),
                        ),
                        Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                    ),
                    c", dropping the merge\n".p(),
                );
            }
            // We always need to be able to restore values on JumpLoop since the value
            // is definitely live at the loop header.
            check!(!(*self.control).is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(), c"!control->Is<JumpLoop>()");
            *state.m() = RegisterState::with_pointer_and_payload::<rt::c_void>(Ptr::null(), INITIALIZED_NODE);
            return;
        }
        if !merge.is_null() {
            // The register is already occupied with a different node. Figure out
            // where that node is allocated on the incoming branch.
            *merge.operand(*self.predecessor_id as usize).m() = node.regalloc_info().allocation();
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                                    c" - merge: loading ".p(),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                            ),
                            c" from ".p(),
                        ),
                        Ptr::to(&mut node.regalloc_info().allocation()),
                    ),
                    c" \n".p(),
                );
            }
            if !incoming.is_null() {
                // If {incoming} isn't loadable or available in a register, then we are
                // in a liveness hole, and none of its uses should be reachable from
                // {target} (for simplicity/speed, we only check the first and last use
                // though).
                // DCHECK_IMPLIES(!incoming->regalloc_info()->is_loadable() && !IsInRegister(target_state, incoming),
                //     !IsForwardReachable(target, incoming->regalloc_info()->current_next_use(), incoming->live_range().end));
            }
            return;
        }
        // DCHECK_IMPLIES(node == nullptr, incoming != nullptr);
        if node.is_null() && !incoming.regalloc_info().is_loadable() {
            // If the register is unallocated at the merge point, and the incoming
            // value isn't spilled, that means we must have seen it already in a
            // different register.
            // This maybe not be true for conversion nodes, as they can split and take
            // over the liveness of the node they are converting.
            // TODO(v8:7700): This DCHECK is overeager, {incoming} can be a Phi node
            // containing conversion nodes.
            // DCHECK_IMPLIES(!IsInRegister(target_state, incoming),
            //                incoming->is_conversion());
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_print_node_label(
                        print_str(
                            print_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                            c" - can't load incoming ".p(),
                        ),
                        Ptr::to(&mut PrintNodeLabel::new(incoming.base.base.p())),
                    ),
                    c", bailing out\n".p(),
                );
            }
            return;
        }
        let size: usize = size_of::<RegisterMerge>()
            .wrapping_add((*self.predecessor_count as usize).wrapping_mul(size_of::<AllocatedOperand>()));
        let buffer = self.this_.compilation_info.zone().allocate(size);
        merge = rt::new_at(buffer.cast::<RegisterMerge>(), rt::zeroed!(RegisterMerge));
        merge.m().node = if node.is_null() { incoming } else { node };
        // If the register is unallocated at the merge point, allocation so far
        // is the loadable slot for the incoming value. Otherwise all incoming
        // branches agree that the current node is in the register info.
        let info_so_far: InstructionOperand =
            if node.is_null() { incoming.regalloc_info().loadable_slot() } else { register_info.base.base };
        // Initialize the entire array with info_so_far since we don't know in
        // which order we've seen the predecessors so far. Predecessors we
        // haven't seen yet will simply overwrite their entry later.
        let mut i: i32 = 0;
        while i < *self.predecessor_count {
            *merge.operand(i as usize).m() = info_so_far;
            i += 1;
        }
        // If the register is unallocated at the merge point, fill in the
        // incoming value. Otherwise find the merge-point node in the incoming
        // state.
        if node.is_null() {
            *merge.operand(*self.predecessor_id as usize).m() = register_info.base.base;
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                                    c" - new merge: loading new ".p(),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(incoming.base.base.p())),
                            ),
                            c" from ".p(),
                        ),
                        register_info.base.base.p(),
                    ),
                    c" \n".p(),
                );
            }
        } else {
            *merge.operand(*self.predecessor_id as usize).m() = node.regalloc_info().allocation();
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                                    c" - new merge: loading ".p(),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                            ),
                            c" from ".p(),
                        ),
                        Ptr::to(&mut node.regalloc_info().allocation()),
                    ),
                    c" \n".p(),
                );
            }
        }
        *state.m() = RegisterState::with_pointer_and_payload::<rt::c_void>(merge.cast(), INITIALIZED_MERGE);
    }

    #[inline]
    pub unsafe fn call_xmm_register(
        &self,
        registers: Ptr<RegisterFrameState<XMMRegister>>,
        reg: XMMRegister,
        state: Ptr<RegisterState>,
    ) {
        let mut node = Ptr::<ValueNode>::null();
        let mut merge = Ptr::<RegisterMerge>::null();
        load_merge_state_value_node(*state, node.p(), merge.p());
        // This isn't quite the right machine representation for Int32 nodes, but
        // those are stored in the same registers as Tagged nodes so in this case it
        // doesn't matter.
        let mach_repr = MachineRepresentation::Float64;
        let register_info = AllocatedOperand::new(LocationKind::REGISTER, mach_repr, reg.code() as i32);
        let mut incoming: Ptr<ValueNode> = Ptr::null();
        // DCHECK(registers.blocked().is_empty());
        if !registers.free().has(reg) {
            incoming = registers.get_value(reg);
            if !is_live_at_target(incoming, *self.control, *self.target) {
                if V8_FLAGS.trace_maglev_regalloc.to_value() {
                    print_str(
                        print_print_node_label(
                            print_str(
                                print_xmm_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                                c" - incoming node ".p(),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(incoming.base.base.p())),
                        ),
                        c" dead at target\n".p(),
                    );
                }
                incoming = Ptr::null();
            }
        }
        if incoming == node {
            // We're using the same register as the target already has. If registers
            // are merged, add input information.
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                if !node.is_null() {
                    print_str(
                        print_print_node_label(
                            print_str(
                                print_xmm_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                                c" - incoming node same as node: ".p(),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                        ),
                        c"\n".p(),
                    );
                }
            }
            if !merge.is_null() {
                *merge.operand(*self.predecessor_id as usize).m() = register_info.base.base;
            }
            return;
        }
        if node.is_null() {
            // Don't load new nodes at loop headers.
            if (*self.control).is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>() {
                return;
            }
        } else if !node.regalloc_info().is_loadable() && !node.regalloc_info().has_register() {
            // If we have a node already, but can't load it here, we must be in a
            // liveness hole for it, so nuke the merge state.
            // This can only happen for conversion nodes, as they can split and take
            // over the liveness of the node they are converting.
            // TODO(v8:7700): Overeager DCHECK.
            // DCHECK(node->is_conversion());
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_print_node_label(
                        print_str(
                            print_xmm_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                            c" - can't load ".p(),
                        ),
                        Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                    ),
                    c", dropping the merge\n".p(),
                );
            }
            // We always need to be able to restore values on JumpLoop since the value
            // is definitely live at the loop header.
            check!(!(*self.control).is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(), c"!control->Is<JumpLoop>()");
            *state.m() = RegisterState::with_pointer_and_payload::<rt::c_void>(Ptr::null(), INITIALIZED_NODE);
            return;
        }
        if !merge.is_null() {
            // The register is already occupied with a different node. Figure out
            // where that node is allocated on the incoming branch.
            *merge.operand(*self.predecessor_id as usize).m() = node.regalloc_info().allocation();
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_xmm_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                                    c" - merge: loading ".p(),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                            ),
                            c" from ".p(),
                        ),
                        Ptr::to(&mut node.regalloc_info().allocation()),
                    ),
                    c" \n".p(),
                );
            }
            if !incoming.is_null() {
                // If {incoming} isn't loadable or available in a register, then we are
                // in a liveness hole, and none of its uses should be reachable from
                // {target} (for simplicity/speed, we only check the first and last use
                // though).
                // DCHECK_IMPLIES(!incoming->regalloc_info()->is_loadable() && !IsInRegister(target_state, incoming),
                //     !IsForwardReachable(target, incoming->regalloc_info()->current_next_use(), incoming->live_range().end));
            }
            return;
        }
        // DCHECK_IMPLIES(node == nullptr, incoming != nullptr);
        if node.is_null() && !incoming.regalloc_info().is_loadable() {
            // If the register is unallocated at the merge point, and the incoming
            // value isn't spilled, that means we must have seen it already in a
            // different register.
            // This maybe not be true for conversion nodes, as they can split and take
            // over the liveness of the node they are converting.
            // TODO(v8:7700): This DCHECK is overeager, {incoming} can be a Phi node
            // containing conversion nodes.
            // DCHECK_IMPLIES(!IsInRegister(target_state, incoming),
            //                incoming->is_conversion());
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_print_node_label(
                        print_str(
                            print_xmm_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                            c" - can't load incoming ".p(),
                        ),
                        Ptr::to(&mut PrintNodeLabel::new(incoming.base.base.p())),
                    ),
                    c", bailing out\n".p(),
                );
            }
            return;
        }
        let size: usize = size_of::<RegisterMerge>()
            .wrapping_add((*self.predecessor_count as usize).wrapping_mul(size_of::<AllocatedOperand>()));
        let buffer = self.this_.compilation_info.zone().allocate(size);
        merge = rt::new_at(buffer.cast::<RegisterMerge>(), rt::zeroed!(RegisterMerge));
        merge.m().node = if node.is_null() { incoming } else { node };
        // If the register is unallocated at the merge point, allocation so far
        // is the loadable slot for the incoming value. Otherwise all incoming
        // branches agree that the current node is in the register info.
        let info_so_far: InstructionOperand =
            if node.is_null() { incoming.regalloc_info().loadable_slot() } else { register_info.base.base };
        // Initialize the entire array with info_so_far since we don't know in
        // which order we've seen the predecessors so far. Predecessors we
        // haven't seen yet will simply overwrite their entry later.
        let mut i: i32 = 0;
        while i < *self.predecessor_count {
            *merge.operand(i as usize).m() = info_so_far;
            i += 1;
        }
        // If the register is unallocated at the merge point, fill in the
        // incoming value. Otherwise find the merge-point node in the incoming
        // state.
        if node.is_null() {
            *merge.operand(*self.predecessor_id as usize).m() = register_info.base.base;
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_xmm_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                                    c" - new merge: loading new ".p(),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(incoming.base.base.p())),
                            ),
                            c" from ".p(),
                        ),
                        register_info.base.base.p(),
                    ),
                    c" \n".p(),
                );
            }
        } else {
            *merge.operand(*self.predecessor_id as usize).m() = node.regalloc_info().allocation();
            if V8_FLAGS.trace_maglev_regalloc.to_value() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_xmm_register(print_str(self.this_.printing_visitor.os(), c"  ".p()), reg),
                                    c" - new merge: loading ".p(),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                            ),
                            c" from ".p(),
                        ),
                        Ptr::to(&mut node.regalloc_info().allocation()),
                    ),
                    c" \n".p(),
                );
            }
        }
        *state.m() = RegisterState::with_pointer_and_payload::<rt::c_void>(merge.cast(), INITIALIZED_MERGE);
    }
}
