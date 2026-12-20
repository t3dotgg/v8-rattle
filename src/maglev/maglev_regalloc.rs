// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-regalloc.cc, src/maglev/maglev-regalloc.h

use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::core_::tunable;
use crate::imports::cout;
use crate::lib::map;
use crate::lib::algorithm::{sort_with_comp_ptr, upper_bound_with_comp};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, ne, reverse_iterator};
use crate::lib::map::{
    MapFloat64Constant, MapHeapConstantHeapObjectRef, MapHeapConstantUsize, MapHoleyFloat64Constant, MapInt32Constant,
    MapIntPtrConstant, MapRootConstant, MapSmiConstant, MapTaggedIndexConstant, MapTrustedConstant, MapUint32Constant,
    __map_iterator,
};
use crate::lib::memory::{UniquePtrMaglevPrintingVisitor, allocator};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::ranges::{eq_iterator, transform_view, transform_view_iterator};
use crate::lib::tree::{
    TreeIteratorFloat64Constant, TreeIteratorHeapConstantHeapObjectRef, TreeIteratorHeapConstantUsize,
    TreeIteratorHoleyFloat64Constant, TreeIteratorInt32Constant, TreeIteratorIntPtrConstant, TreeIteratorRootConstant,
    TreeIteratorSmiConstant, TreeIteratorTaggedIndexConstant, TreeIteratorTrustedConstant, TreeIteratorUint32Constant,
    TreeNodeFloat64Constant, TreeNodeHeapConstantHeapObjectRef, TreeNodeHeapConstantUsize,
    TreeNodeHoleyFloat64Constant, TreeNodeInt32Constant, TreeNodeIntPtrConstant, TreeNodeRootConstant,
    TreeNodeSmiConstant, TreeNodeTaggedIndexConstant, TreeNodeTrustedConstant, TreeNodeUint32Constant,
};
use crate::lib::utility::{pair, swap_ref};
use crate::lib::vector::VectorSpillSlotInfo;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_48, BIT_FIELD_SHIFT_50, BitFieldU8_48_2, BitFieldU8_50};
use crate::src::base::iterator::reversed_ref;
use crate::src::base::logging::{check, check_eq_4, check_ge, unreachable, v8_fatal};
use crate::src::base::pointer_with_payload::PointerWithPayloadVoidRegisterStateFlags;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::codegen::reglist_base;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::register_base::{RegisterBase, print_register};
use crate::src::codegen::reglist_base::{Clear, RegListBase, RegListBaseIterator, Set};
use crate::src::codegen::x64::register_x64;
use crate::src::codegen::x64::register_x64::{RETURN_REGISTER0, Register, RegisterName, XMMRegister};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, BasicPolicy, ExtendedPolicy, InstructionOperand, LocationKind, UnallocatedOperand,
    print_instruction_operand,
};
use crate::src::compiler::heap_refs::HeapObjectRef;
use crate::src::copies::base::logging::{cmp_eq_impl_input_location, cmp_gt_impl_lhs_u32};
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::copies::lib::ostream::endl;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register;
use crate::src::maglev::{maglev_basic_block, maglev_code_generator, maglev_pre_regalloc_codegen_processors};
use crate::src::maglev::maglev_basic_block::{BasicBlock, Call_3};
use crate::src::maglev::maglev_code_gen_state::{to_double_register_value_location, to_register_value_location};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNodeLabel, print_print_node_label};
use crate::src::maglev::maglev_graph_printer::MaglevPrintingVisitor;
use crate::src::maglev::maglev_graph_processor::ProcessingState;
use crate::src::maglev::maglev_interpreter_frame_state::{MergePointInterpreterFrameState, MergePointRegisterState};
use crate::src::maglev::maglev_ir::{
    BasicBlockRef, BranchControlNode, CheckpointedJump, ConditionalControlNode, ConstInput, ConstantGapMove,
    ControlNode, DeoptInfo, EagerDeoptInfo, ExceptionHandlerInfo, Float64Constant, GapMove, HeapConstant,
    HoleyFloat64Constant, InitialValue, Input, InputAllocationPolicy, Int32Constant, IntPtrConstant, Jump, JumpLoop,
    LazyDeoptInfo, NO_VREG, Node, NodeBase, NodeBaseInputsClosure, Phi, RegisterSnapshot, RootConstant, SmiConstant,
    Switch, TaggedIndexConstant, TrustedConstant, Uint32Constant, UnconditionalControlNode, ValueNode,
    ValueRepresentation, is_double_representation,
};
use crate::src::maglev::maglev_phase::MaglevPhase;
use crate::src::maglev::maglev_regalloc_data::{
    AllocatableRegistersRegister, AllocatableRegistersXMMRegister, RegisterMerge, RegisterStateFlags,
    load_merge_state_value_node,
};
use crate::src::maglev::maglev_regalloc_node_info::{
    ClearRegisters, GetRegisterHint, InputLocation, RegallocNodeInfo, RegallocValueNodeInfo, ResultRegisters,
    ValueLocation, get_register_hint_register, get_register_hint_xmm_register,
};
use crate::src::roots::roots::RootIndex;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, FlatHashMapPolicyBase, FlatHashMapRegallocLoopInfo,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorU32FlatHashMapPolicyRegallocLoopInfo, RawHashSetRegallocLoopInfo, eq_4,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocBlockInfo {
    pub loop_info: FlatHashMapRegallocLoopInfo,
}

impl RegallocBlockInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { loop_info: FlatHashMapRegallocLoopInfo::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlatHashMapRegallocLoopInfo::destroy::<40>(&raw mut (*this).loop_info); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegallocLoopInfo {
    /// Hints about which nodes should be in registers or spilled when entering
    /// a loop.
    pub reload_hints: ZoneList<*mut ValueNode>,
    pub spill_hints: ZoneList<*mut ValueNode>,
}

impl RegallocLoopInfo {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            reload_hints: ZoneList::<*mut ValueNode>::new(0, zone),
            spill_hints: ZoneList::<*mut ValueNode>::new(0, zone),
        }
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        ZoneList::<*mut ValueNode>::construct_move(&raw mut (*this).reload_hints, &raw mut (*p1).reload_hints);
        ZoneList::<*mut ValueNode>::construct_move(&raw mut (*this).spill_hints, &raw mut (*p1).spill_hints);
    }
}

impl rt::Destroy for RegallocBlockInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegallocBlockInfo) { RegallocBlockInfo::destroy(this) }
}

impl ConstructCopy<*mut RegallocLoopInfo, 0, (), (), (), (), (), (), (), (), (), (), 0> for RegallocLoopInfo {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { RegallocLoopInfo::construct_move(this, p1) }
}

impl New<*mut Zone, false, (), (), (), false> for RegallocLoopInfo {
    #[inline(always)]
    unsafe fn new(zone: *mut Zone) -> Self { RegallocLoopInfo::new(zone) }
}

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
    pub values: [*mut ValueNode; 16],
    pub free: RegListBase<RegisterT>,
    pub blocked: RegListBase<RegisterT>,
    pub _of: std::marker::PhantomData<RegisterT>,
}

impl RegisterFrameState<Register> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).free = Self::ALLOCATABLE_REGISTERS;
        (*this).blocked = Self::EMPTY_REG_LIST;
    }

    pub const ALLOCATABLE_REGISTERS: RegListBase<Register> = AllocatableRegistersRegister::REGISTERS;

    pub const EMPTY_REG_LIST: RegListBase<Register> =
        RegListBase::<Register> { regs: 0, _of: std::marker::PhantomData };

    #[inline]
    pub unsafe fn empty(this: *const Self) -> RegListBase<Register> { Self::EMPTY_REG_LIST }

    #[inline]
    pub unsafe fn used(this: *const Self) -> RegListBase<Register> {
        // Only allocatable registers should be free.
        Self::ALLOCATABLE_REGISTERS.bitxor((*this).free)
    }

    #[inline]
    pub unsafe fn for_each_used_register_save_register_snapshot_closure(
        this: *const Self,
        f: *mut StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure_2,
    ) {
        let range = Self::used(this);
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::<Register>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<Register>::deref(&raw mut begin);
            StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure_2::call(f, reg, Self::get_value(this, reg));
            RegListBaseIterator::<Register>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, reg: Register, node: *mut ValueNode) {
        *(&raw mut (*this).values as *mut *mut ValueNode).offset(reg.base.code() as isize) = node;
        Self::block(this, reg);
        RegallocValueNodeInfo::add_register(ValueNode::regalloc_info(node), reg);
    }

    #[inline]
    pub unsafe fn set_value_without_blocking(this: *mut Self, reg: Register, node: *mut ValueNode) {
        *(&raw mut (*this).values as *mut *mut ValueNode).offset(reg.base.code() as isize) = node;
        RegallocValueNodeInfo::add_register(ValueNode::regalloc_info(node), reg);
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, reg: Register) -> *mut ValueNode {
        let node = *(&raw const (*this).values as *const *mut ValueNode).offset(reg.base.code() as isize);
        node
    }

    #[inline]
    pub unsafe fn clear_blocked(this: *mut Self) { (*this).blocked = Self::EMPTY_REG_LIST; }

    pub unsafe fn try_choose_input_register(
        this: *mut Self,
        node: *mut ValueNode,
        hint: *const InstructionOperand,
    ) -> InstructionOperand {
        let result_registers = RegallocValueNodeInfo::result_registers_register(ValueNode::regalloc_info(node));
        if result_registers.is_empty() {
            return InstructionOperand::new();
        }
        // Prefer to return an existing blocked register.
        let blocked_result_registers = result_registers.bitand((*this).blocked);
        if !blocked_result_registers.is_empty() {
            let mut reg = get_register_hint_register(hint);
            if !blocked_result_registers.has(reg) {
                reg = blocked_result_registers.first();
            }
            return operand_for_node_register_register(node, reg).base.base;
        }
        let mut reg = result_registers.first();
        Self::block(this, reg);
        operand_for_node_register_register(node, reg).base.base
    }

    pub unsafe fn allocate_register(
        this: *mut Self,
        node: *mut ValueNode,
        hint: *const InstructionOperand,
    ) -> AllocatedOperand {
        let mut reg = get_register_hint_register(hint);
        if !Self::unblocked_free(this).has(reg) {
            reg = Self::unblocked_free(this).first();
        }
        Self::remove_from_free(this, reg);
        // Allocation succeeded. This might have found an existing allocation.
        // Simply update the state anyway.
        Self::set_value(this, reg, node);
        operand_for_node_register_register(node, reg)
    }
}

impl RegisterFrameState<XMMRegister> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).free = Self::ALLOCATABLE_REGISTERS;
        (*this).blocked = Self::EMPTY_REG_LIST;
    }

    pub const ALLOCATABLE_REGISTERS: RegListBase<XMMRegister> = AllocatableRegistersXMMRegister::REGISTERS;

    pub const EMPTY_REG_LIST: RegListBase<XMMRegister> =
        RegListBase::<XMMRegister> { regs: 0, _of: std::marker::PhantomData };

    #[inline]
    pub unsafe fn empty(this: *const Self) -> RegListBase<XMMRegister> { Self::EMPTY_REG_LIST }

    #[inline]
    pub unsafe fn used(this: *const Self) -> RegListBase<XMMRegister> {
        // Only allocatable registers should be free.
        Self::ALLOCATABLE_REGISTERS.bitxor((*this).free)
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, reg: XMMRegister, node: *mut ValueNode) {
        *(&raw mut (*this).values as *mut *mut ValueNode).offset(reg.base.code() as isize) = node;
        Self::block(this, reg);
        RegallocValueNodeInfo::add_register_xmm_register(ValueNode::regalloc_info(node), reg);
    }

    #[inline]
    pub unsafe fn set_value_without_blocking(this: *mut Self, reg: XMMRegister, node: *mut ValueNode) {
        *(&raw mut (*this).values as *mut *mut ValueNode).offset(reg.base.code() as isize) = node;
        RegallocValueNodeInfo::add_register_xmm_register(ValueNode::regalloc_info(node), reg);
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, reg: XMMRegister) -> *mut ValueNode {
        let node = *(&raw const (*this).values as *const *mut ValueNode).offset(reg.base.code() as isize);
        node
    }

    #[inline]
    pub unsafe fn clear_blocked(this: *mut Self) { (*this).blocked = Self::EMPTY_REG_LIST; }

    pub unsafe fn try_choose_input_register(
        this: *mut Self,
        node: *mut ValueNode,
        hint: *const InstructionOperand,
    ) -> InstructionOperand {
        let result_registers = RegallocValueNodeInfo::result_registers_xmm_register(ValueNode::regalloc_info(node));
        if result_registers.is_empty() {
            return InstructionOperand::new();
        }
        // Prefer to return an existing blocked register.
        let blocked_result_registers = result_registers.bitand((*this).blocked);
        if !blocked_result_registers.is_empty() {
            let mut reg = get_register_hint_xmm_register(hint);
            if !blocked_result_registers.has(reg) {
                reg = blocked_result_registers.first();
            }
            return operand_for_node_register_xmm_register(node, reg).base.base;
        }
        let mut reg = result_registers.first();
        Self::block(this, reg);
        operand_for_node_register_xmm_register(node, reg).base.base
    }

    pub unsafe fn allocate_register(
        this: *mut Self,
        node: *mut ValueNode,
        hint: *const InstructionOperand,
    ) -> AllocatedOperand {
        let mut reg = get_register_hint_xmm_register(hint);
        if !Self::unblocked_free(this).has(reg) {
            reg = Self::unblocked_free(this).first();
        }
        Self::remove_from_free(this, reg);
        // Allocation succeeded. This might have found an existing allocation.
        // Simply update the state anyway.
        Self::set_value(this, reg, node);
        operand_for_node_register_xmm_register(node, reg)
    }
}

impl<RegisterT: Copy> RegisterFrameState<RegisterT> {
    #[inline]
    pub unsafe fn free(this: *const Self) -> RegListBase<RegisterT> { (*this).free }

    #[inline]
    pub unsafe fn unblocked_free(this: *const Self) -> RegListBase<RegisterT> { (*this).free.sub((*this).blocked) }

    #[inline]
    pub unsafe fn unblocked_free_is_empty(this: *const Self) -> bool { Self::unblocked_free(this).is_empty() }

    #[inline]
    pub unsafe fn for_each_used_register<T: Copy>(this: *const Self, f: *mut T)
    where
        Self: Used<RegisterT> + GetValue<RegisterT>,
        RegisterT: register_x64::New,
        T: Call_2<RegisterT>,
        RegListBase<RegisterT>: Clear<RegisterT>,
    {
        let range = <Self as Used<RegisterT>>::used(this);
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::<RegisterT>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<RegisterT>::deref(&raw mut begin);
            <T as Call_2<RegisterT>>::call(f, reg, <Self as GetValue<RegisterT>>::get_value(this, reg));
            RegListBaseIterator::<RegisterT>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn remove_from_free(this: *mut Self, reg: RegisterT)
    where
        RegListBase<RegisterT>: Clear<RegisterT>,
    {
        <RegListBase<RegisterT> as Clear<RegisterT>>::clear(&raw mut (*this).free, reg);
    }

    #[inline]
    pub unsafe fn add_to_free(this: *mut Self, reg: RegisterT)
    where
        RegListBase<RegisterT>: Set<RegisterT>,
    {
        <RegListBase<RegisterT> as Set<RegisterT>>::set(&raw mut (*this).free, reg);
    }

    #[inline]
    pub unsafe fn free_registers_used_by(this: *mut Self, node: *mut ValueNode)
    where
        RegallocValueNodeInfo: ClearRegisters<RegisterT>,
    {
        let list =
            <RegallocValueNodeInfo as ClearRegisters<RegisterT>>::clear_registers(ValueNode::regalloc_info(node));
        RegListBase::<RegisterT>::bitor_assign(&raw mut (*this).free, list);
    }

    #[inline]
    pub unsafe fn blocked(this: *const Self) -> RegListBase<RegisterT> { (*this).blocked }

    #[inline]
    pub unsafe fn block(this: *mut Self, reg: RegisterT)
    where
        RegListBase<RegisterT>: Set<RegisterT>,
    {
        <RegListBase<RegisterT> as Set<RegisterT>>::set(&raw mut (*this).blocked, reg);
    }

    #[inline]
    pub unsafe fn unblock(this: *mut Self, reg: RegisterT)
    where
        RegListBase<RegisterT>: Clear<RegisterT>,
    {
        <RegListBase<RegisterT> as Clear<RegisterT>>::clear(&raw mut (*this).blocked, reg);
    }

    pub unsafe fn try_choose_unblocked_input_register(this: *mut Self, node: *mut ValueNode) -> InstructionOperand
    where
        RegallocValueNodeInfo: ResultRegisters<RegisterT>,
        RegisterT: register_x64::New,
        RegListBase<RegisterT>: Set<RegisterT>,
        *mut ValueNode: OperandForNodeRegister<RegisterT>,
    {
        let result_excl_blocked =
            <RegallocValueNodeInfo as ResultRegisters<RegisterT>>::result_registers(ValueNode::regalloc_info(node))
                .sub((*this).blocked);
        if result_excl_blocked.is_empty() {
            return InstructionOperand::new();
        }
        let reg = result_excl_blocked.first();
        Self::block(this, reg);
        <*mut ValueNode as OperandForNodeRegister<RegisterT>>::operand_for_node_register(node, reg).base.base
    }
}

pub trait Empty<RegisterT>: Sized {
    unsafe fn empty(this: *const Self) -> RegListBase<RegisterT>;
}

impl Empty<Register> for RegisterFrameState<Register> {
    #[inline(always)]
    unsafe fn empty(this: *const Self) -> RegListBase<Register> { RegisterFrameState::<Register>::empty(this) }
}

impl Empty<XMMRegister> for RegisterFrameState<XMMRegister> {
    #[inline(always)]
    unsafe fn empty(this: *const Self) -> RegListBase<XMMRegister> { RegisterFrameState::<XMMRegister>::empty(this) }
}

pub trait Used<RegisterT>: Sized {
    unsafe fn used(this: *const Self) -> RegListBase<RegisterT>;
}

impl Used<Register> for RegisterFrameState<Register> {
    #[inline(always)]
    unsafe fn used(this: *const Self) -> RegListBase<Register> { RegisterFrameState::<Register>::used(this) }
}

impl Used<XMMRegister> for RegisterFrameState<XMMRegister> {
    #[inline(always)]
    unsafe fn used(this: *const Self) -> RegListBase<XMMRegister> { RegisterFrameState::<XMMRegister>::used(this) }
}

pub trait SetValue<RegisterT>: Sized {
    unsafe fn set_value(this: *mut Self, reg: RegisterT, node: *mut ValueNode);
}

impl SetValue<Register> for RegisterFrameState<Register> {
    #[inline(always)]
    unsafe fn set_value(this: *mut Self, reg: Register, node: *mut ValueNode) {
        RegisterFrameState::<Register>::set_value(this, reg, node)
    }
}

impl SetValue<XMMRegister> for RegisterFrameState<XMMRegister> {
    #[inline(always)]
    unsafe fn set_value(this: *mut Self, reg: XMMRegister, node: *mut ValueNode) {
        RegisterFrameState::<XMMRegister>::set_value(this, reg, node)
    }
}

pub trait GetValue<RegisterT>: Sized {
    unsafe fn get_value(this: *const Self, reg: RegisterT) -> *mut ValueNode;
}

impl GetValue<Register> for RegisterFrameState<Register> {
    #[inline(always)]
    unsafe fn get_value(this: *const Self, reg: Register) -> *mut ValueNode {
        RegisterFrameState::<Register>::get_value(this, reg)
    }
}

impl GetValue<XMMRegister> for RegisterFrameState<XMMRegister> {
    #[inline(always)]
    unsafe fn get_value(this: *const Self, reg: XMMRegister) -> *mut ValueNode {
        RegisterFrameState::<XMMRegister>::get_value(this, reg)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocator {
    pub general_registers: RegisterFrameState<Register>,
    pub double_registers: RegisterFrameState<XMMRegister>,
    pub untagged: SpillSlots,
    pub tagged: SpillSlots,
    pub compilation_info: *mut MaglevCompilationInfo,
    pub printing_visitor: UniquePtrMaglevPrintingVisitor,
    pub graph: *mut Graph,
    pub patches: ZoneVector<BlockPatch>,
    pub current_block_id: i32,
    pub node_it: *mut *mut Node,
    /// The current node, whether a Node in the body or the ControlNode.
    pub current_node: *mut NodeBase,
    pub regalloc_info: *mut RegallocBlockInfo,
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
    pub free_slots: VectorSpillSlotInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockPatch {
    pub diff: isize,
    pub new_node: *mut Node,
}

impl SpillSlots {
    #[inline]
    pub unsafe fn new() -> Self { Self { top: 0, free_slots: VectorSpillSlotInfo::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorSpillSlotInfo::destroy(&raw mut (*this).free_slots); }
}

impl StraightForwardRegisterAllocator {
    #[inline]
    pub unsafe fn update_use(this: *mut Self, input: Input) {
        Self::update_use_value_node(this, input.node(), input.location());
    }

    #[inline]
    pub unsafe fn spill_and_clear_registers_with_registers<RegisterT: Copy>(
        this: *mut Self,
        registers: *mut RegisterFrameState<RegisterT>,
    ) where
        RegisterFrameState<RegisterT>: Used<RegisterT> + Empty<RegisterT> + GetValue<RegisterT>,
        RegisterT: register_x64::New,
        RegallocValueNodeInfo: ClearRegisters<RegisterT>,
    {
        Self::clear_registers_with_registers_spill::<RegisterT>(this, registers);
    }

    pub unsafe fn clear_registers_with_registers<RegisterT: Copy>(
        this: *mut Self,
        registers: *mut RegisterFrameState<RegisterT>,
    ) where
        RegisterFrameState<RegisterT>: Used<RegisterT> + Empty<RegisterT> + GetValue<RegisterT>,
        RegisterT: register_x64::New,
        RegallocValueNodeInfo: ClearRegisters<RegisterT>,
    {
        while <RegisterFrameState<RegisterT> as Used<RegisterT>>::used(registers)
            .ne(<RegisterFrameState<RegisterT> as Empty<RegisterT>>::empty(registers))
        {
            let reg = <RegisterFrameState<RegisterT> as Used<RegisterT>>::used(registers).first();
            let node = <RegisterFrameState<RegisterT> as GetValue<RegisterT>>::get_value(registers, reg);
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_print_node_label(
                        print_str(
                            MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                            c"  clearing registers with ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c"\n".as_ptr(),
                );
            }
            RegisterFrameState::<RegisterT>::free_registers_used_by(registers, node);
        }
    }

    pub unsafe fn clear_registers_with_registers_spill<RegisterT: Copy>(
        this: *mut Self,
        registers: *mut RegisterFrameState<RegisterT>,
    ) where
        RegisterFrameState<RegisterT>: Used<RegisterT> + Empty<RegisterT> + GetValue<RegisterT>,
        RegisterT: register_x64::New,
        RegallocValueNodeInfo: ClearRegisters<RegisterT>,
    {
        while <RegisterFrameState<RegisterT> as Used<RegisterT>>::used(registers)
            .ne(<RegisterFrameState<RegisterT> as Empty<RegisterT>>::empty(registers))
        {
            let reg = <RegisterFrameState<RegisterT> as Used<RegisterT>>::used(registers).first();
            let node = <RegisterFrameState<RegisterT> as GetValue<RegisterT>>::get_value(registers, reg);
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_print_node_label(
                        print_str(
                            MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                            c"  clearing registers with ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c"\n".as_ptr(),
                );
            }
            Self::spill(this, node);
            RegisterFrameState::<RegisterT>::free_registers_used_by(registers, node);
        }
    }

    pub unsafe fn pick_register_to_free<RegisterT: Copy>(this: *mut Self, reserved: RegListBase<RegisterT>) -> RegisterT
    where
        Self: GetRegisterFrameState<RegisterT>,
        RegisterT: register_x64::New + RegisterName,
        RegisterFrameState<RegisterT>: Used<RegisterT> + GetValue<RegisterT>,
        RegListBase<RegisterT>: Clear<RegisterT>,
    {
        let registers = <Self as GetRegisterFrameState<RegisterT>>::get_register_frame_state(this);
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                c"  need to free a register... ".as_ptr(),
            );
        }
        let mut furthest_use: i32 = 0;
        let mut best = RegisterBase::<RegisterT>::no_reg();
        let range = <RegisterFrameState<RegisterT> as Used<RegisterT>>::used(registers).sub(reserved);
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::<RegisterT>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<RegisterT>::deref(&raw mut begin);
            let value = <RegisterFrameState<RegisterT> as GetValue<RegisterT>>::get_value(registers, reg);
            // The cheapest register to clear is a register containing a value that's
            // contained in another register as well. Since we found the register while
            // looping over unblocked registers, we can simply use this register.
            if RegallocValueNodeInfo::num_registers(ValueNode::regalloc_info(value)) > 1 {
                best = reg;
                break;
            }
            let use_ = RegallocValueNodeInfo::current_next_use(ValueNode::regalloc_info(value)) as i32;
            if use_ > furthest_use {
                furthest_use = use_;
                best = reg;
            }
            RegListBaseIterator::<RegisterT>::inc(&raw mut begin);
        }
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        print_register::<RegisterT>(
                            print_str(
                                MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                c"  chose ".as_ptr(),
                            ),
                            best,
                        ),
                        c" with next use ".as_ptr(),
                    ),
                    furthest_use,
                ),
                c"\n".as_ptr(),
            );
        }
        best
    }

    pub unsafe fn free_unblocked_register<RegisterT: Copy>(
        this: *mut Self,
        reserved: RegListBase<RegisterT>,
    ) -> RegisterT
    where
        Self: GetRegisterFrameState<RegisterT> + DropRegisterValue<RegisterT>,
        RegisterT: register_x64::New + RegisterName,
        RegisterFrameState<RegisterT>: Used<RegisterT> + GetValue<RegisterT>,
        RegListBase<RegisterT>: Clear<RegisterT> + Set<RegisterT>,
    {
        let registers = <Self as GetRegisterFrameState<RegisterT>>::get_register_frame_state(this);
        let best = Self::pick_register_to_free::<RegisterT>(
            this,
            RegisterFrameState::<RegisterT>::blocked(registers).bitor(reserved),
        );
        <Self as DropRegisterValue<RegisterT>>::drop_register_value(this, registers, best, false);
        RegisterFrameState::<RegisterT>::add_to_free(registers, best);
        best
    }

    pub unsafe fn for_each_merge_point_register_state<T: Copy>(
        this: *mut Self,
        merge_point_state: *mut MergePointRegisterState,
        f: *mut T,
    ) where
        T: Call<Register, *mut PointerWithPayloadVoidRegisterStateFlags, RegisterFrameState<Register>>
            + Call<XMMRegister, *mut PointerWithPayloadVoidRegisterStateFlags, RegisterFrameState<XMMRegister>>,
    {
        MergePointRegisterState::for_each_general_register::<
            StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure<*mut T>,
        >(
            merge_point_state,
            &mut StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure::<*mut T> { f, this_: this },
        );
        MergePointRegisterState::for_each_double_register::<
            StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure_2<*mut T>,
        >(
            merge_point_state,
            &mut StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure_2::<*mut T> { f, this_: this },
        );
    }

    #[inline]
    pub unsafe fn get_register_frame_state_register(this: *mut Self) -> *mut RegisterFrameState<Register> {
        &raw mut (*this).general_registers
    }

    #[inline]
    pub unsafe fn get_register_frame_state_xmm_register(this: *mut Self) -> *mut RegisterFrameState<XMMRegister> {
        &raw mut (*this).double_registers
    }

    #[inline]
    pub unsafe fn graph_labeller(this: *const Self) -> *mut MaglevGraphLabeller { Graph::graph_labeller((*this).graph) }
}

impl rt::Destroy for StraightForwardRegisterAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut StraightForwardRegisterAllocator) { StraightForwardRegisterAllocator::destroy(this) }
}

pub trait GetRegisterFrameState<RegisterT>: Sized {
    unsafe fn get_register_frame_state(
        this: *mut StraightForwardRegisterAllocator,
    ) -> *mut RegisterFrameState<RegisterT>;
}

impl GetRegisterFrameState<Register> for StraightForwardRegisterAllocator {
    #[inline(always)]
    unsafe fn get_register_frame_state(this: *mut Self) -> *mut RegisterFrameState<Register> {
        StraightForwardRegisterAllocator::get_register_frame_state_register(this)
    }
}

impl GetRegisterFrameState<XMMRegister> for StraightForwardRegisterAllocator {
    #[inline(always)]
    unsafe fn get_register_frame_state(this: *mut Self) -> *mut RegisterFrameState<XMMRegister> {
        StraightForwardRegisterAllocator::get_register_frame_state_xmm_register(this)
    }
}

pub const INITIALIZED_NODE: RegisterStateFlags = RegisterStateFlags { is_initialized: true, is_merge: false };

pub const INITIALIZED_MERGE: RegisterStateFlags = RegisterStateFlags { is_initialized: true, is_merge: true };

/// A target is a fallthrough of a control node if its ID is the next ID
/// after the control node.
///
/// TODO(leszeks): Consider using the block iterator instead.
pub unsafe fn is_target_of_node_fallthrough(node: *mut ControlNode, target: *mut BasicBlock) -> bool {
    NodeBase::id(node as *const NodeBase).wrapping_add(1) == BasicBlock::first_id(target)
}

pub unsafe fn nearest_post_dominating_hole(node: *mut ControlNode) -> *mut ControlNode {
    // Conditional control nodes don't cause holes themselves. So, the nearest
    // post-dominating hole is the conditional control node's next post-dominating
    // hole.
    if NodeBase::is_branch_control_node(node as *const NodeBase) {
        return ControlNode::next_post_dominating_hole(node);
    }
    // If the node is a Jump, it may be a hole, but only if it is not a
    // fallthrough (jump to the immediately next block). Otherwise, it will point
    // to the nearest post-dominating hole in its own "next" field.
    if NodeBase::is::<{ NodeBase::OPCODE_OF_JUMP as u16 }>(node as *const NodeBase)
        || NodeBase::is::<{ NodeBase::OPCODE_OF_CHECKPOINTED_JUMP as u16 }>(node as *const NodeBase)
    {
        let jmp = NodeBase::try_cast::<Jump, { NodeBase::OPCODE_OF_JUMP as u16 }>(node as *mut NodeBase);
        let target: *mut BasicBlock = if !jmp.is_null() {
            UnconditionalControlNode::target(jmp as *const UnconditionalControlNode)
        } else {
            UnconditionalControlNode::target(
                NodeBase::cast::<CheckpointedJump>(node as *mut NodeBase) as *const UnconditionalControlNode
            )
        };
        if is_target_of_node_fallthrough(node, target) {
            return ControlNode::next_post_dominating_hole(node);
        }
    }
    // If the node is a Switch, it can only have a hole if there is no
    // fallthrough.
    let _switch = NodeBase::try_cast::<Switch, { NodeBase::OPCODE_OF_SWITCH as u16 }>(node as *mut NodeBase);
    if !_switch.is_null() {
        if Switch::has_fallthrough(_switch) {
            return ControlNode::next_post_dominating_hole(&raw const (*_switch).base.base.base.base);
        }
    }
    node
}

pub unsafe fn highest_post_dominating_hole_control_node(
    mut first: *mut ControlNode,
    mut second: *mut ControlNode,
) -> *mut ControlNode {
    // Either find the merge-point of both branches, or the highest reachable
    // control-node of the longest branch after the last node of the shortest
    // branch.

    // As long as there's no merge-point.
    while first != second {
        // Walk the highest branch to find where it goes.
        if NodeBase::id(first as *const NodeBase) > NodeBase::id(second as *const NodeBase) {
            swap_ref::<*mut ControlNode>(&raw mut first, &raw mut second);
        }
        // If the first branch terminates or jumps back, we've found highest
        // reachable control-node of the longest branch (the second control
        // node).
        if NodeBase::is_terminal_control_node(first as *const NodeBase)
            || NodeBase::is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(first as *const NodeBase)
        {
            return second;
        }
        // Continue one step along the highest branch. This may cross over the
        // lowest branch in case it returns or loops. If labelled blocks are
        // involved such swapping of which branch is the highest branch can
        // occur multiple times until a return/jumploop/merge is discovered.
        first = ControlNode::next_post_dominating_hole(first);
    }
    // Once the branches merged, we've found the gap-chain that's relevant
    // for the control node.
    first
}

pub unsafe fn highest_post_dominating_hole(holes: *mut SmallVector<*mut ControlNode, 16>) -> *mut ControlNode {
    // Sort them from highest to shortest.
    sort_with_comp_ptr::<*mut ControlNode, HighestPostDominatingHoleClosure>(
        <SmallVector<*mut ControlNode, 16>>::begin(holes),
        <SmallVector<*mut ControlNode, 16>>::end(holes),
        HighestPostDominatingHoleClosure { _empty: 0 },
    );
    // Find the highest post dominating hole.
    let mut post_dominating_hole = *<SmallVector<*mut ControlNode, 16>>::back(holes);
    <SmallVector<*mut ControlNode, 16>>::pop_back(holes, 1);
    while <SmallVector<*mut ControlNode, 16>>::size(holes) > 0 {
        let next_hole = *<SmallVector<*mut ControlNode, 16>>::back(holes);
        <SmallVector<*mut ControlNode, 16>>::pop_back(holes, 1);
        post_dominating_hole = highest_post_dominating_hole_control_node(post_dominating_hole, next_hole);
    }
    post_dominating_hole
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HighestPostDominatingHoleClosure {
    pub _empty: u8,
}

impl HighestPostDominatingHoleClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, first: *mut ControlNode, second: *mut ControlNode) -> bool {
        NodeBase::id(first as *const NodeBase) > NodeBase::id(second as *const NodeBase)
    }
}

impl tunable::Call<*mut ControlNode, *mut ControlNode, bool> for HighestPostDominatingHoleClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, first: *mut ControlNode, second: *mut ControlNode) -> bool {
        HighestPostDominatingHoleClosure::call(this, first, second)
    }
}

pub unsafe fn is_live_at_target(node: *mut ValueNode, source: *mut ControlNode, target: *mut BasicBlock) -> bool {
    // If we're looping, a value can only be live if it was live before the loop.
    if NodeBase::id(BasicBlock::control_node(target) as *const NodeBase) <= NodeBase::id(source as *const NodeBase) {
        // Gap moves may already be inserted in the target, so skip over those.
        return NodeBase::id(&raw const (*node).base.base) < BasicBlock::first_non_gap_move_id(target);
    }
    // Drop all values on resumable loop headers.
    if BasicBlock::is_loop(target) && MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(target)) {
        return false;
    }
    // TODO(verwaest): This should be true but isn't because we don't yet
    // eliminate dead code.
    // DCHECK_GT(node->next_use, source->id());
    // TODO(verwaest): Since we don't support deopt yet we can only deal with
    // direct branches. Add support for holes.
    ValueNode::live_range(node).end >= BasicBlock::first_id(target)
}

pub unsafe fn is_dead_node_to_skip(node: *mut Node) -> bool {
    if !NodeBase::is_value_node(node as *const NodeBase) {
        return false;
    }
    // TODO(victorgomes): Ideally the graph should not have identity nodes!
    if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(node as *const NodeBase) {
        return true;
    }
    let value = NodeBase::cast::<ValueNode>(node as *mut NodeBase);
    RegallocValueNodeInfo::has_no_more_uses(ValueNode::regalloc_info(value))
        && !NodeBase::properties(&raw const (*value).base.base).is_required_when_unused()
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn apply_patches(this: *mut Self, block: *mut BasicBlock) {
        // TODO(verwaest): Perhaps don't actually merge these in but let the code
        // generator pick up the gap moves from a separate list.
        let mut diff = ZoneVector::<BlockPatch>::size(&raw const (*this).patches);
        if diff == 0 {
            return;
        }
        ZoneVector::<*mut Node>::resize(
            BasicBlock::nodes(block),
            ZoneVector::<*mut Node>::size(BasicBlock::nodes(block)).wrapping_add(diff),
        );
        let mut patches_it = ZoneVector::<BlockPatch>::end(&raw mut (*this).patches).sub(1);
        let mut node_it =
            ZoneVector::<*mut Node>::end(BasicBlock::nodes(block)).sub(1).offset((diff as isize).wrapping_neg());
        while node_it >= ZoneVector::<*mut Node>::begin(BasicBlock::nodes(block)) {
            *node_it.add(diff) = *node_it;
            while (*patches_it).diff == rt::ptr_diff(node_it, ZoneVector::<*mut Node>::begin(BasicBlock::nodes(block)))
            {
                diff = diff.wrapping_sub(1);
                *node_it.add(diff) = (*patches_it).new_node;
                if diff == 0 {
                    ZoneVector::<BlockPatch>::resize_usize_2(&raw mut (*this).patches, 0);
                    return;
                }
                patches_it = patches_it.sub(1);
            }
            node_it = node_it.sub(1);
        }
        unreachable!()
    }

    pub unsafe fn get_current_state(ret: *mut ProcessingState, this: *mut Self) {
        *ret = ProcessingState::new((*this).graph, (*this).current_block_id, ProcessingState::NO_NODE_INDEX);
    }

    pub unsafe fn construct(
        this: *mut Self,
        compilation_info: *mut MaglevCompilationInfo,
        graph: *mut Graph,
        regalloc_info: *mut RegallocBlockInfo,
    ) {
        RegisterFrameState::<Register>::construct(&raw mut (*this).general_registers);
        RegisterFrameState::<XMMRegister>::construct(&raw mut (*this).double_registers);
        (*this).untagged = SpillSlots::new();
        (*this).tagged = SpillSlots::new();
        (*this).compilation_info = compilation_info;
        (*this).printing_visitor = UniquePtrMaglevPrintingVisitor::new();
        (*this).graph = graph;
        (*this).patches = ZoneVector::<BlockPatch>::new(MaglevCompilationInfo::zone((*this).compilation_info));
        (*this).regalloc_info = regalloc_info;
        Self::compute_post_dominating_holes(this);
        Self::allocate_registers(this);
        let mut tagged_stack_slots = (*this).tagged.top as u32;
        let mut untagged_stack_slots = (*this).untagged.top as u32;
        if Graph::is_osr((*this).graph) {
            // Fix our stack frame to be compatible with the source stack frame of this
            // OSR transition:
            // 1) Ensure the section with tagged slots is big enough to receive all
            //    live OSR-in values.
            let range = Graph::osr_values((*this).graph);
            for val in
                rt::values(ZoneVector::<*mut InitialValue>::begin(range), ZoneVector::<*mut InitialValue>::end(range))
            {
                // If an OSR value has no uses, then the node was removed from the graph.
                if InitialValue::is_unused(val) {
                    continue;
                }
                if (*ValueLocation::operand_mut(Node::result(val as *mut Node))).is_allocated()
                    && InitialValue::stack_slot(val) >= tagged_stack_slots
                {
                    tagged_stack_slots = InitialValue::stack_slot(val).wrapping_add(1);
                }
            }
            // 2) Ensure we never have to shrink stack frames when OSR'ing into Maglev.
            //    We don't grow tagged slots or they might end up being uninitialized.
            let source_frame_size = Graph::min_maglev_stackslots_for_unoptimized_frame_size((*this).graph);
            let target_frame_size = tagged_stack_slots.wrapping_add(untagged_stack_slots);
            if source_frame_size > target_frame_size {
                untagged_stack_slots =
                    untagged_stack_slots.wrapping_add(source_frame_size.wrapping_sub(target_frame_size));
            }
        }
        Graph::set_tagged_stack_slots((*this).graph, tagged_stack_slots);
        Graph::set_untagged_stack_slots((*this).graph, untagged_stack_slots);
    }

    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrMaglevPrintingVisitor::destroy_2::<()>(&raw mut (*this).printing_visitor);
        SpillSlots::destroy(&raw mut (*this).tagged);
        SpillSlots::destroy(&raw mut (*this).untagged);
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
    ///
    pub unsafe fn compute_post_dominating_holes(this: *mut Self) {
        // For all blocks, find the list of jumps that jump over code unreachable from
        // the block. Such a list of jumps terminates in return or jumploop.
        let range = reversed_ref::<Graph, *const *mut BasicBlock>((*this).graph);
        let mut begin = range.begin();
        let end = range.end();
        while ne::<*mut BasicBlock>(begin, end) {
            'next: {
                let block = *begin.deref_2();
                let control = BasicBlock::control_node(block);
                let unconditional_control = NodeBase::try_cast_unconditional_control_node(control as *mut NodeBase);
                if !unconditional_control.is_null() {
                    // If the current control node is a jump, prepend it to the list of jumps
                    // at the target.
                    ControlNode::set_next_post_dominating_hole(
                        control,
                        nearest_post_dominating_hole(BasicBlock::control_node(UnconditionalControlNode::target(
                            unconditional_control,
                        ))),
                    );
                } else {
                    let branch = NodeBase::try_cast_branch_control_node(control as *mut NodeBase);
                    if !branch.is_null() {
                        let first =
                            nearest_post_dominating_hole(BasicBlock::control_node(BranchControlNode::if_true(branch)));
                        let second =
                            nearest_post_dominating_hole(BasicBlock::control_node(BranchControlNode::if_false(branch)));
                        ControlNode::set_next_post_dominating_hole(
                            control,
                            highest_post_dominating_hole_control_node(first, second),
                        );
                    } else {
                        let switch_node = NodeBase::try_cast::<Switch, { NodeBase::OPCODE_OF_SWITCH as u16 }>(
                            control as *mut NodeBase,
                        );
                        if !switch_node.is_null() {
                            let num_targets = Switch::size(switch_node)
                                .wrapping_add(if Switch::has_fallthrough(switch_node) { 1 } else { 0 });
                            if num_targets == 1 {
                                // If we have a single target, the next post dominating hole
                                // is the same one as the target.
                                ControlNode::set_next_post_dominating_hole(
                                    control,
                                    nearest_post_dominating_hole(BasicBlock::control_node(BasicBlockRef::block_ptr(
                                        Switch::targets(switch_node).add(0),
                                    ))),
                                );
                                break 'next;
                            }
                            // Calculate the post dominating hole for each target.
                            rt::object!(
                                SmallVector<*mut ControlNode, 16>,
                                holes = <SmallVector<*mut ControlNode, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(
                                    num_targets as usize,
                                    rt::zeroed!(allocator<*mut ControlNode>)
                                )
                            );
                            let mut i: i32 = 0;
                            while i < Switch::size(switch_node) {
                                *<SmallVector<*mut ControlNode, 16>>::index(holes, i as usize) =
                                    nearest_post_dominating_hole(BasicBlock::control_node(BasicBlockRef::block_ptr(
                                        Switch::targets(switch_node).offset(i as isize),
                                    )));
                                i += 1;
                            }
                            if Switch::has_fallthrough(switch_node) {
                                *<SmallVector<*mut ControlNode, 16>>::index(
                                    holes,
                                    Switch::size(switch_node) as usize,
                                ) = nearest_post_dominating_hole(BasicBlock::control_node(Switch::fallthrough(
                                    switch_node,
                                )));
                            }
                            ControlNode::set_next_post_dominating_hole(control, highest_post_dominating_hole(holes));
                        }
                    }
                }
            }
            reverse_iterator::<*const *mut BasicBlock>::inc_2(&raw mut begin);
        }
    }

    pub unsafe fn print_live_regs(this: *const Self) {
        let mut first = true;
        let mut print = PrintLiveRegsClosure { first: &raw mut first, this_: this };
        RegisterFrameState::<Register>::for_each_used_register::<PrintLiveRegsClosure>(
            &raw const (*this).general_registers,
            &raw mut print,
        );
        RegisterFrameState::<XMMRegister>::for_each_used_register::<PrintLiveRegsClosure>(
            &raw const (*this).double_registers,
            &raw mut print,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintLiveRegsClosure {
    pub first: *mut bool,
    pub this_: *const StraightForwardRegisterAllocator,
}

impl PrintLiveRegsClosure {
    #[inline]
    pub unsafe fn call<reg_auto: Copy>(this: *const Self, reg: reg_auto, node: *mut ValueNode)
    where
        reg_auto: RegisterName,
    {
        if *(*this).first {
            *(*this).first = false;
        } else {
            print_str(MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()), c", ".as_ptr());
        }
        basic_ostream::shl_u32(
            print_str(
                print_register::<reg_auto>(MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()), reg),
                c"=v".as_ptr(),
            ),
            NodeBase::id(&raw const (*node).base.base),
        );
    }
}

pub trait Call_2<reg_auto>: Sized {
    unsafe fn call(this: *const Self, reg: reg_auto, node: *mut ValueNode);
}

impl<reg_auto: Copy> Call_2<reg_auto> for PrintLiveRegsClosure
where
    reg_auto: RegisterName,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, reg: reg_auto, node: *mut ValueNode) {
        PrintLiveRegsClosure::call::<reg_auto>(this, reg, node)
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn allocate_registers(this: *mut Self) {
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            let p = rt::operator_new(size_of::<MaglevPrintingVisitor>()) as *mut MaglevPrintingVisitor;
            MaglevPrintingVisitor::construct(p, cout.p(), (*this).graph, MaglevPhase::RegAlloc);
            UniquePtrMaglevPrintingVisitor::reset::<()>(&raw mut (*this).printing_visitor, p);
            MaglevPrintingVisitor::pre_process_graph((*this).printing_visitor.arrow(), (*this).graph);
        }
        // LINT.IfChange(maglev_constant_nodes)
        let range = Graph::heap_constants((*this).graph);
        let mut begin = MapHeapConstantHeapObjectRef::begin(range as *mut MapHeapConstantHeapObjectRef);
        let end = MapHeapConstantHeapObjectRef::end(range as *mut MapHeapConstantHeapObjectRef);
        while map::ne::<HeapObjectRef, *mut HeapConstant, TreeNodeHeapConstantHeapObjectRef>(begin, end) {
            let parts = __map_iterator::<TreeIteratorHeapConstantHeapObjectRef>::deref(&raw const begin)
                as *const pair<HeapObjectRef, *mut HeapConstant>;
            let constant = &raw const (*parts).second;
            RegallocValueNodeInfo::set_constant_location(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator::<TreeIteratorHeapConstantHeapObjectRef>::inc(&raw mut begin);
        }
        let range_2 = Graph::root((*this).graph);
        let mut begin_2 = MapRootConstant::begin(range_2 as *mut MapRootConstant);
        let end_2 = MapRootConstant::end(range_2 as *mut MapRootConstant);
        while map::ne::<RootIndex, *mut RootConstant, TreeNodeRootConstant>(begin_2, end_2) {
            let parts = __map_iterator::<TreeIteratorRootConstant>::deref(&raw const begin_2)
                as *const pair<RootIndex, *mut RootConstant>;
            let constant = &raw const (*parts).second;
            RegallocValueNodeInfo::set_constant_location(ValueNode::regalloc_info(*constant as *const ValueNode));
            __map_iterator::<TreeIteratorRootConstant>::inc(&raw mut begin_2);
        }
        let range_3 = Graph::smi((*this).graph);
        let mut begin_3 = MapSmiConstant::begin(range_3 as *mut MapSmiConstant);
        let end_3 = MapSmiConstant::end(range_3 as *mut MapSmiConstant);
        while map::ne::<i32, *mut SmiConstant, TreeNodeSmiConstant>(begin_3, end_3) {
            let parts = __map_iterator::<TreeIteratorSmiConstant>::deref(&raw const begin_3)
                as *const pair<i32, *mut SmiConstant>;
            let constant = &raw const (*parts).second;
            RegallocValueNodeInfo::set_constant_location(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator::<TreeIteratorSmiConstant>::inc(&raw mut begin_3);
        }
        let range_4 = Graph::tagged_index((*this).graph);
        let mut begin_4 = MapTaggedIndexConstant::begin(range_4 as *mut MapTaggedIndexConstant);
        let end_4 = MapTaggedIndexConstant::end(range_4 as *mut MapTaggedIndexConstant);
        while map::ne::<i32, *mut TaggedIndexConstant, TreeNodeTaggedIndexConstant>(begin_4, end_4) {
            let parts = __map_iterator::<TreeIteratorTaggedIndexConstant>::deref(&raw const begin_4)
                as *const pair<i32, *mut TaggedIndexConstant>;
            let constant = &raw const (*parts).second;
            RegallocValueNodeInfo::set_constant_location(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator::<TreeIteratorTaggedIndexConstant>::inc(&raw mut begin_4);
        }
        let range_5 = Graph::int32((*this).graph);
        let mut begin_5 = MapInt32Constant::begin(range_5 as *mut MapInt32Constant);
        let end_5 = MapInt32Constant::end(range_5 as *mut MapInt32Constant);
        while map::ne::<i32, *mut Int32Constant, TreeNodeInt32Constant>(begin_5, end_5) {
            let parts = __map_iterator::<TreeIteratorInt32Constant>::deref(&raw const begin_5)
                as *const pair<i32, *mut Int32Constant>;
            let constant = &raw const (*parts).second;
            RegallocValueNodeInfo::set_constant_location(ValueNode::regalloc_info(*constant as *const ValueNode));
            __map_iterator::<TreeIteratorInt32Constant>::inc(&raw mut begin_5);
        }
        let range_6 = Graph::uint32((*this).graph);
        let mut begin_6 = MapUint32Constant::begin(range_6 as *mut MapUint32Constant);
        let end_6 = MapUint32Constant::end(range_6 as *mut MapUint32Constant);
        while map::ne::<u32, *mut Uint32Constant, TreeNodeUint32Constant>(begin_6, end_6) {
            let parts = __map_iterator::<TreeIteratorUint32Constant>::deref(&raw const begin_6)
                as *const pair<u32, *mut Uint32Constant>;
            let constant = &raw const (*parts).second;
            RegallocValueNodeInfo::set_constant_location(ValueNode::regalloc_info(*constant as *const ValueNode));
            __map_iterator::<TreeIteratorUint32Constant>::inc(&raw mut begin_6);
        }
        let range_7 = Graph::intptr((*this).graph);
        let mut begin_7 = MapIntPtrConstant::begin(range_7 as *mut MapIntPtrConstant);
        let end_7 = MapIntPtrConstant::end(range_7 as *mut MapIntPtrConstant);
        while map::ne::<isize, *mut IntPtrConstant, TreeNodeIntPtrConstant>(begin_7, end_7) {
            let parts = __map_iterator::<TreeIteratorIntPtrConstant>::deref(&raw const begin_7)
                as *const pair<isize, *mut IntPtrConstant>;
            let constant = &raw const (*parts).second;
            RegallocValueNodeInfo::set_constant_location(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator::<TreeIteratorIntPtrConstant>::inc(&raw mut begin_7);
        }
        let range_8 = Graph::float64((*this).graph);
        let mut begin_8 = MapFloat64Constant::begin(range_8 as *mut MapFloat64Constant);
        let end_8 = MapFloat64Constant::end(range_8 as *mut MapFloat64Constant);
        while map::ne::<usize, *mut Float64Constant, TreeNodeFloat64Constant>(begin_8, end_8) {
            let parts = __map_iterator::<TreeIteratorFloat64Constant>::deref(&raw const begin_8)
                as *const pair<usize, *mut Float64Constant>;
            let constant = &raw const (*parts).second;
            RegallocValueNodeInfo::set_constant_location(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator::<TreeIteratorFloat64Constant>::inc(&raw mut begin_8);
        }
        let range_9 = Graph::holey_float64((*this).graph);
        let mut begin_9 = MapHoleyFloat64Constant::begin(range_9 as *mut MapHoleyFloat64Constant);
        let end_9 = MapHoleyFloat64Constant::end(range_9 as *mut MapHoleyFloat64Constant);
        while map::ne::<usize, *mut HoleyFloat64Constant, TreeNodeHoleyFloat64Constant>(begin_9, end_9) {
            let parts = __map_iterator::<TreeIteratorHoleyFloat64Constant>::deref(&raw const begin_9)
                as *const pair<usize, *mut HoleyFloat64Constant>;
            let constant = &raw const (*parts).second;
            RegallocValueNodeInfo::set_constant_location(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator::<TreeIteratorHoleyFloat64Constant>::inc(&raw mut begin_9);
        }
        let range_10 = Graph::heap_number((*this).graph);
        let mut begin_10 = MapHeapConstantUsize::begin(range_10 as *mut MapHeapConstantUsize);
        let end_10 = MapHeapConstantUsize::end(range_10 as *mut MapHeapConstantUsize);
        while map::ne::<usize, *mut HeapConstant, TreeNodeHeapConstantUsize>(begin_10, end_10) {
            let parts = __map_iterator::<TreeIteratorHeapConstantUsize>::deref(&raw const begin_10)
                as *const pair<usize, *mut HeapConstant>;
            let constant = &raw const (*parts).second;
            RegallocValueNodeInfo::set_constant_location(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator::<TreeIteratorHeapConstantUsize>::inc(&raw mut begin_10);
        }
        let range_11 = Graph::trusted_constants((*this).graph);
        let mut begin_11 = MapTrustedConstant::begin(range_11 as *mut MapTrustedConstant);
        let end_11 = MapTrustedConstant::end(range_11 as *mut MapTrustedConstant);
        while map::ne::<HeapObjectRef, *mut TrustedConstant, TreeNodeTrustedConstant>(begin_11, end_11) {
            let parts = __map_iterator::<TreeIteratorTrustedConstant>::deref(&raw const begin_11)
                as *const pair<HeapObjectRef, *mut TrustedConstant>;
            let constant = &raw const (*parts).second;
            RegallocValueNodeInfo::set_constant_location(ValueNode::regalloc_info(
                &raw const (**constant).base.base.base.base,
            ));
            __map_iterator::<TreeIteratorTrustedConstant>::inc(&raw mut begin_11);
        }
        // LINT.ThenChange()

        (*this).current_block_id = 0;
        while (*this).current_block_id < Graph::num_blocks((*this).graph) {
            let block =
                *ZoneVector::<*mut BasicBlock>::index(Graph::blocks((*this).graph), (*this).current_block_id as usize);
            (*this).current_node = std::ptr::null_mut::<NodeBase>();
            // Restore mergepoint state.
            if BasicBlock::has_state(block) {
                if MergePointInterpreterFrameState::is_exception_handler(BasicBlock::state(block))
                    || MergePointInterpreterFrameState::is_unreachable_by_forward_edge(BasicBlock::state(block))
                {
                    // Exceptions and loops only reachable from a JumpLoop (i.e., resumable
                    // loops with no fall-through edge) start with a blank state of register
                    // values.
                    Self::clear_register_values(this);
                } else {
                    Self::initialize_register_values(
                        this,
                        MergePointInterpreterFrameState::register_state(BasicBlock::state(block)),
                    );
                }
            } else if BasicBlock::is_edge_split_block(block) {
                Self::initialize_register_values(this, BasicBlock::edge_split_block_register_state(block));
            }
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                MaglevPrintingVisitor::pre_process_basic_block((*this).printing_visitor.arrow(), block);
                print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"live regs: ".as_ptr());
                Self::print_live_regs(this);
                let mut control = nearest_post_dominating_hole(BasicBlock::control_node(block));
                if !NodeBase::is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(control as *const NodeBase) {
                    print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"\n[holes:".as_ptr());
                    loop {
                        if NodeBase::is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(control as *const NodeBase) {
                            print_str(
                                basic_ostream::shl_u32(
                                    print_str(
                                        MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                        c" ".as_ptr(),
                                    ),
                                    NodeBase::id(control as *const NodeBase),
                                ),
                                c"↰".as_ptr(),
                            );
                            break;
                        } else if NodeBase::is_unconditional_control_node(control as *const NodeBase) {
                            let target = UnconditionalControlNode::target(NodeBase::cast::<UnconditionalControlNode>(
                                control as *mut NodeBase,
                            ));
                            basic_ostream::shl_u32(
                                print_str(
                                    basic_ostream::shl_u32(
                                        print_str(
                                            MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                            c" ".as_ptr(),
                                        ),
                                        NodeBase::id(control as *const NodeBase),
                                    ),
                                    c"-".as_ptr(),
                                ),
                                BasicBlock::first_id(target),
                            );
                            control = ControlNode::next_post_dominating_hole(control);
                            continue;
                        } else if NodeBase::is::<{ NodeBase::OPCODE_OF_SWITCH as u16 }>(control as *const NodeBase) {
                            let _switch = NodeBase::cast::<Switch>(control as *mut NodeBase);
                            let first_target = BasicBlockRef::block_ptr(Switch::targets(_switch).add(0));
                            basic_ostream::shl_u32(
                                print_str(
                                    basic_ostream::shl_u32(
                                        print_str(
                                            MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                            c" ".as_ptr(),
                                        ),
                                        NodeBase::id(control as *const NodeBase),
                                    ),
                                    c"-".as_ptr(),
                                ),
                                BasicBlock::first_id(first_target),
                            );
                            control = ControlNode::next_post_dominating_hole(control);
                            continue;
                        } else if NodeBase::is::<{ NodeBase::OPCODE_OF_RETURN as u16 }>(control as *const NodeBase) {
                            print_str(
                                basic_ostream::shl_u32(
                                    print_str(
                                        MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                        c" ".as_ptr(),
                                    ),
                                    NodeBase::id(control as *const NodeBase),
                                ),
                                c".".as_ptr(),
                            );
                            break;
                        } else if NodeBase::is_terminal_control_node(control as *const NodeBase) {
                            print_str(
                                basic_ostream::shl_u32(
                                    print_str(
                                        MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                        c" ".as_ptr(),
                                    ),
                                    NodeBase::id(control as *const NodeBase),
                                ),
                                c"✖️".as_ptr(),
                            );
                            break;
                        }
                        unreachable!();
                    }
                    print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"]".as_ptr());
                }
                basic_ostream::shl(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), Some(endl));
            }
            // Activate phis.
            if BasicBlock::has_phi(block) {
                let phis = BasicBlock::phis(block);
                // Firstly, make the phi live, and try to assign it to an input
                // location.
                let mut phi_it = <ThreadedListBase<Phi>>::begin(phis);
                while !{
                    let a = <ThreadedListBase<Phi>>::end(phis);
                    phi_it.eq(a)
                } {
                    let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut phi_it);
                    if !ValueNode::has_valid_live_range(phi as *const ValueNode) {
                        // We might still have left over dead Phis, due to phis being kept
                        // alive by deopts that the representation analysis dropped. Clear
                        // them out now.
                        phi_it = <ThreadedListBase<Phi>>::remove_at(phis, phi_it);
                    } else {
                        RegallocValueNodeInfo::set_no_spill(ValueNode::regalloc_info(phi as *const ValueNode));
                        Self::try_allocate_to_input(this, phi);
                        <ThreadedListBaseIterator<Phi>>::inc(&raw mut phi_it);
                    }
                }
                if BasicBlock::is_exception_handler_block(block) {
                    // If we are in exception handler block, then we find the ExceptionPhi
                    // (the first one by default) that is marked with the
                    // virtual_accumulator and force RETURN_REGISTER0. This corresponds to
                    // the exception message object.
                    let mut begin_12 = <ThreadedListBase<Phi>>::begin(phis);
                    let end_12 = <ThreadedListBase<Phi>>::end(phis);
                    while !begin_12.eq(end_12) {
                        let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin_12);
                        if Phi::owner(phi).eq(bytecode_register::Register::virtual_accumulator()) {
                            if !RegallocValueNodeInfo::has_no_more_uses(ValueNode::regalloc_info(
                                phi as *const ValueNode,
                            )) {
                                ValueLocation::set_allocated(
                                    Node::result(phi as *mut Node),
                                    Self::force_allocate(this, RETURN_REGISTER0, phi as *mut ValueNode),
                                );
                                if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                                    {
                                        rt::local!(t, ProcessingState);
                                        MaglevPrintingVisitor::process((*this).printing_visitor.arrow(), phi, {
                                            Self::get_current_state(t, this);
                                            t
                                        });
                                    }
                                    basic_ostream::shl(
                                        print_instruction_operand(
                                            print_str(
                                                MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                                c"phi (exception message object) ".as_ptr(),
                                            ),
                                            ValueLocation::operand_mut(Node::result(phi as *mut Node)),
                                        ),
                                        Some(endl),
                                    );
                                }
                            }
                        }
                        <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin_12);
                    }
                }
                // Secondly try to assign the phi to a free register.
                let mut begin_12 = <ThreadedListBase<Phi>>::begin(phis);
                let end_12 = <ThreadedListBase<Phi>>::end(phis);
                while !begin_12.eq(end_12) {
                    'next: {
                        let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin_12);
                        if (*ValueLocation::operand_mut(Node::result(phi as *mut Node))).is_allocated() {
                            break 'next;
                        }
                        if ValueNode::use_double_register(phi as *const ValueNode) {
                            if !RegisterFrameState::<XMMRegister>::unblocked_free_is_empty(
                                &raw const (*this).double_registers,
                            ) {
                                let allocation = RegisterFrameState::<XMMRegister>::allocate_register(
                                    &raw mut (*this).double_registers,
                                    phi as *mut ValueNode,
                                    RegallocValueNodeInfo::hint(ValueNode::regalloc_info(phi as *const ValueNode)),
                                );
                                ValueLocation::set_allocated(Node::result(phi as *mut Node), allocation);
                                Self::set_loop_phi_register_hint_xmm_register(
                                    this,
                                    phi,
                                    allocation.base.get_double_register(),
                                );
                                if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                                    {
                                        rt::local!(t, ProcessingState);
                                        MaglevPrintingVisitor::process((*this).printing_visitor.arrow(), phi, {
                                            Self::get_current_state(t, this);
                                            t
                                        });
                                    }
                                    basic_ostream::shl(
                                        print_instruction_operand(
                                            print_str(
                                                MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                                c"phi (new reg) ".as_ptr(),
                                            ),
                                            ValueLocation::operand_mut(Node::result(phi as *mut Node)),
                                        ),
                                        Some(endl),
                                    );
                                }
                            }
                        } else {
                            // We'll use a general purpose register for this Phi.
                            if !RegisterFrameState::<Register>::unblocked_free_is_empty(
                                &raw const (*this).general_registers,
                            ) {
                                let allocation = RegisterFrameState::<Register>::allocate_register(
                                    &raw mut (*this).general_registers,
                                    phi as *mut ValueNode,
                                    RegallocValueNodeInfo::hint(ValueNode::regalloc_info(phi as *const ValueNode)),
                                );
                                ValueLocation::set_allocated(Node::result(phi as *mut Node), allocation);
                                Self::set_loop_phi_register_hint_register(this, phi, allocation.base.get_register());
                                if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                                    {
                                        rt::local!(t, ProcessingState);
                                        MaglevPrintingVisitor::process((*this).printing_visitor.arrow(), phi, {
                                            Self::get_current_state(t, this);
                                            t
                                        });
                                    }
                                    basic_ostream::shl(
                                        print_instruction_operand(
                                            print_str(
                                                MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                                c"phi (new reg) ".as_ptr(),
                                            ),
                                            ValueLocation::operand_mut(Node::result(phi as *mut Node)),
                                        ),
                                        Some(endl),
                                    );
                                }
                            }
                        }
                    }
                    <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin_12);
                }
                // Finally just use a stack slot.
                let mut begin_13 = <ThreadedListBase<Phi>>::begin(phis);
                let end_13 = <ThreadedListBase<Phi>>::end(phis);
                while !begin_13.eq(end_13) {
                    'next: {
                        let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin_13);
                        if (*ValueLocation::operand_mut(Node::result(phi as *mut Node))).is_allocated() {
                            break 'next;
                        }
                        Self::allocate_spill_slot(this, phi as *mut ValueNode);
                        // TODO(verwaest): Will this be used at all?
                        ValueLocation::set_allocated(
                            Node::result(phi as *mut Node),
                            RegallocValueNodeInfo::spill_slot(ValueNode::regalloc_info(phi as *const ValueNode)),
                        );
                        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                            {
                                rt::local!(t, ProcessingState);
                                MaglevPrintingVisitor::process((*this).printing_visitor.arrow(), phi, {
                                    Self::get_current_state(t, this);
                                    t
                                });
                            }
                            basic_ostream::shl(
                                print_instruction_operand(
                                    print_str(
                                        MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                        c"phi (stack) ".as_ptr(),
                                    ),
                                    ValueLocation::operand_mut(Node::result(phi as *mut Node)),
                                ),
                                Some(endl),
                            );
                        }
                    }
                    <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin_13);
                }
                if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                    print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"live regs: ".as_ptr());
                    Self::print_live_regs(this);
                    basic_ostream::shl(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), Some(endl));
                }
                RegisterFrameState::<Register>::clear_blocked(&raw mut (*this).general_registers);
                RegisterFrameState::<XMMRegister>::clear_blocked(&raw mut (*this).double_registers);
            }
            Self::verify_register_state(this);
            (*this).node_it = ZoneVector::<*mut Node>::begin(BasicBlock::nodes(block));
            while (*this).node_it != ZoneVector::<*mut Node>::end(BasicBlock::nodes(block)) {
                'next: {
                    let node = *(*this).node_it;
                    if node.is_null() {
                        break 'next;
                    }
                    if is_dead_node_to_skip(node) {
                        // We remove unused pure nodes.
                        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                            print_str(
                                print_print_node_label(
                                    print_str(
                                        MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                        c"Removing unused node ".as_ptr(),
                                    ),
                                    &PrintNodeLabel::new(node as *const NodeBase),
                                ),
                                c"\n".as_ptr(),
                            );
                        }
                        if !NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(node as *const NodeBase) {
                            // Updating the uses of the inputs in order to free dead input
                            // registers. We don't do this for Identity nodes, because they were
                            // skipped during use marking, and their inputs are thus not aware
                            // that they were used by this node.
                            NodeBase::for_all_inputs_in_regalloc_assignment_order::<
                                StraightForwardRegisterAllocatorAllocateRegistersClosure,
                            >(
                                node as *mut NodeBase,
                                &mut StraightForwardRegisterAllocatorAllocateRegistersClosure { this_: this },
                            );
                        }
                        *(*this).node_it = std::ptr::null_mut::<Node>();
                        break 'next;
                    }
                    Self::allocate_node(this, node as *mut NodeBase);
                }
                (*this).node_it = (*this).node_it.add(1);
            }
            Self::allocate_control_node(this, BasicBlock::control_node(block), block);
            Self::apply_patches(this, block);
            (*this).current_block_id = (*this).current_block_id.wrapping_add(1);
        }
        // Clean up remaining register allocations at the end
        Self::clear_registers(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocatorAllocateRegistersClosure {
    pub this_: *mut StraightForwardRegisterAllocator,
}

impl StraightForwardRegisterAllocatorAllocateRegistersClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: InputAllocationPolicy, input: Input) {
        StraightForwardRegisterAllocator::update_use((*this).this_, input);
    }
}

impl maglev_pre_regalloc_codegen_processors::Call for StraightForwardRegisterAllocatorAllocateRegistersClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: InputAllocationPolicy, input: Input) {
        StraightForwardRegisterAllocatorAllocateRegistersClosure::call(this, p1, input)
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn free_registers_used_by(this: *mut Self, node: *mut ValueNode) {
        if ValueNode::use_double_register(node) {
            RegisterFrameState::<XMMRegister>::free_registers_used_by(&raw mut (*this).double_registers, node);
        } else {
            RegisterFrameState::<Register>::free_registers_used_by(&raw mut (*this).general_registers, node);
        }
    }

    pub unsafe fn update_use_value_node(this: *mut Self, node: *mut ValueNode, input_location: *mut InputLocation) {
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                print_print_node_label(
                    print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"Using ".as_ptr()),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c"...\n".as_ptr(),
            );
        }
        let node_info = ValueNode::regalloc_info(node);
        // Update the next use.
        RegallocValueNodeInfo::advance_next_use(node_info, (*input_location).next_use_id());
        if !RegallocValueNodeInfo::has_no_more_uses(node_info) {
            return;
        }
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                print_print_node_label(
                    print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"  freeing ".as_ptr()),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c"\n".as_ptr(),
            );
        }
        // If a value is dead, make sure it's cleared.
        Self::free_registers_used_by(this, node);
        // If the stack slot is a local slot, free it so it can be reused.
        if RegallocValueNodeInfo::is_spilled(node_info) {
            let slot = RegallocValueNodeInfo::spill_slot(node_info);
            if slot.base.index() > 0 {
                let slots: *mut SpillSlots = if matches!(slot.base.representation(), MachineRepresentation::Tagged) {
                    &raw mut (*this).tagged
                } else {
                    &raw mut (*this).untagged
                };
                let double_slot =
                    is_double_representation(NodeBase::properties(&raw const (*node).base.base).value_representation());
                VectorSpillSlotInfo::emplace_back_22::<i32, u32, bool, i32, u32, *mut bool>(
                    &raw mut (*slots).free_slots,
                    slot.base.index(),
                    ValueNode::live_range(node).end,
                    double_slot,
                );
            }
        }
    }

    pub unsafe fn allocate_eager_deopt(this: *mut Self, deopt_info: *const EagerDeoptInfo) {
        let mut input = DeoptInfo::input_locations(deopt_info as *const DeoptInfo);
        EagerDeoptInfo::for_each_input_allocate_eager_deopt_closure(
            deopt_info,
            &mut AllocateEagerDeoptClosure { this_: this, input: &raw mut input },
        );
        let _cmp = cmp_eq_impl_input_location(input, DeoptInfo::input_locations_end(deopt_info as *const DeoptInfo));
        rt::check!(_cmp, v8_fatal, c"input == deopt_info.input_locations_end()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateEagerDeoptClosure {
    pub this_: *mut StraightForwardRegisterAllocator,
    pub input: *mut *mut InputLocation,
}

impl AllocateEagerDeoptClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        let node_info = ValueNode::regalloc_info(node);
        // We might have dropped this node without spilling it. Spill it now.
        if !RegallocValueNodeInfo::has_register(node_info) && !RegallocValueNodeInfo::is_loadable(node_info) {
            StraightForwardRegisterAllocator::spill((*this).this_, node);
        }
        ValueLocation::inject_location(
            *(*this).input as *mut ValueLocation,
            RegallocValueNodeInfo::allocation(node_info),
        );
        StraightForwardRegisterAllocator::update_use_value_node((*this).this_, node, *(*this).input);
        *(*this).input = (*(*this).input).add(1);
    }
}

impl maglev_code_generator::Call for AllocateEagerDeoptClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) { AllocateEagerDeoptClosure::call(this, node) }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn allocate_lazy_deopt(this: *mut Self, deopt_info: *const LazyDeoptInfo) {
        let mut input = DeoptInfo::input_locations(deopt_info as *const DeoptInfo);
        LazyDeoptInfo::for_each_input_allocate_lazy_deopt_closure(
            deopt_info,
            &mut AllocateLazyDeoptClosure { this_: this, input: &raw mut input },
        );
        let _cmp = cmp_eq_impl_input_location(input, DeoptInfo::input_locations_end(deopt_info as *const DeoptInfo));
        rt::check!(_cmp, v8_fatal, c"input == deopt_info.input_locations_end()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateLazyDeoptClosure {
    /// Lazy deopts always need spilling, and should
    /// always be loaded from their loadable slot.
    pub this_: *mut StraightForwardRegisterAllocator,
    pub input: *mut *mut InputLocation,
}

impl AllocateLazyDeoptClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        // Lazy deopts always need spilling, and should
        // always be loaded from their loadable slot.
        StraightForwardRegisterAllocator::spill((*this).this_, node);
        ValueLocation::inject_location(
            *(*this).input as *mut ValueLocation,
            RegallocValueNodeInfo::loadable_slot(ValueNode::regalloc_info(node)),
        );
        StraightForwardRegisterAllocator::update_use_value_node((*this).this_, node, *(*this).input);
        *(*this).input = (*(*this).input).add(1);
    }
}

impl maglev_code_generator::Call for AllocateLazyDeoptClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) { AllocateLazyDeoptClosure::call(this, node) }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn allocate_node(this: *mut Self, node: *mut NodeBase) {
        // We shouldn't be visiting any gap moves during allocation, we should only
        // have inserted gap moves in past visits.
        (*this).current_node = node;
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                print_print_node_label(
                    print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"Allocating ".as_ptr()),
                    &PrintNodeLabel::new(node),
                ),
                c" inputs...\n".as_ptr(),
            );
        }
        Self::assign_inputs(this, node);
        Self::verify_inputs(this, node);
        if NodeBase::properties(node).is_call() {
            Self::spill_and_clear_registers(this);
        }
        // Allocate node output.
        if NodeBase::is_value_node(node) {
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                    c"Allocating result...\n".as_ptr(),
                );
            }
            Self::allocate_node_result(this, NodeBase::cast::<ValueNode>(node));
        }
        // Eager deopts might happen after the node result has been set, so allocate
        // them after result allocation.
        if NodeBase::properties(node).can_eager_deopt() {
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                    c"Allocating eager deopt inputs...\n".as_ptr(),
                );
            }
            Self::allocate_eager_deopt(this, NodeBase::eager_deopt_info(node));
        }
        // Lazy deopts are semantically after the node, so allocate them last.
        if NodeBase::properties(node).can_lazy_deopt() {
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                    c"Allocating lazy deopt inputs...\n".as_ptr(),
                );
            }
            // Ensure all values live from a throwing node across its catch block are
            // spilled so they can properly be merged after the catch block.
            if NodeBase::properties(node).can_throw() {
                let info = NodeBase::exception_handler_info(node);
                if ExceptionHandlerInfo::has_exception_handler(info)
                    && !ExceptionHandlerInfo::should_lazy_deopt(info)
                    && !NodeBase::properties(node).is_call()
                {
                    let mut block = ExceptionHandlerInfo::catch_block(info);
                    let mut spill = AllocateNodeClosure { block: &raw mut block, this_: this };
                    RegisterFrameState::<Register>::for_each_used_register::<AllocateNodeClosure>(
                        &raw const (*this).general_registers,
                        &raw mut spill,
                    );
                    RegisterFrameState::<XMMRegister>::for_each_used_register::<AllocateNodeClosure>(
                        &raw const (*this).double_registers,
                        &raw mut spill,
                    );
                }
            }
            Self::allocate_lazy_deopt(this, NodeBase::lazy_deopt_info(node));
        }
        // Make sure to save snapshot after allocate eager deopt registers.
        if NodeBase::properties(node).needs_register_snapshot() {
            Self::save_register_snapshot(this, node);
        }
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            {
                rt::local!(t, ProcessingState);
                MaglevPrintingVisitor::process_node_base((*this).printing_visitor.arrow(), node, {
                    Self::get_current_state(t, this);
                    t
                });
            }
            print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"live regs: ".as_ptr());
            Self::print_live_regs(this);
            print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"\n".as_ptr());
        }
        // All the temporaries should be free by the end.
        RegisterFrameState::<Register>::clear_blocked(&raw mut (*this).general_registers);
        RegisterFrameState::<XMMRegister>::clear_blocked(&raw mut (*this).double_registers);
        Self::verify_register_state(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateNodeClosure {
    pub block: *mut *mut BasicBlock,
    pub this_: *mut StraightForwardRegisterAllocator,
}

impl AllocateNodeClosure {
    #[inline]
    pub unsafe fn call<reg_auto: Copy>(this: *const Self, reg: reg_auto, node: *mut ValueNode) {
        if ValueNode::live_range(node).end < BasicBlock::first_id(*(*this).block) {
            return;
        }
        StraightForwardRegisterAllocator::spill((*this).this_, node);
    }
}

impl<reg_auto: Copy> Call_2<reg_auto> for AllocateNodeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, reg: reg_auto, node: *mut ValueNode) {
        AllocateNodeClosure::call::<reg_auto>(this, reg, node)
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn drop_register_value_at_end_register(this: *mut Self, reg: Register, force_spill: bool) {
        let list = Self::get_register_frame_state_register(this);
        RegisterFrameState::<Register>::unblock(list, reg);
        if !RegisterFrameState::<Register>::free(list).has(reg) {
            let node = RegisterFrameState::<Register>::get_value(list, reg);
            // If the register is not live after the current node, just remove its
            // value.
            if Self::is_current_node_last_use_of(this, node) {
                RegallocValueNodeInfo::remove_register(ValueNode::regalloc_info(node), reg);
            } else {
                Self::drop_register_value_register_frame_state_register(this, list, reg, force_spill);
            }
            RegisterFrameState::<Register>::add_to_free(list, reg);
        }
    }

    pub unsafe fn drop_register_value_at_end_xmm_register(this: *mut Self, reg: XMMRegister, force_spill: bool) {
        let list = Self::get_register_frame_state_xmm_register(this);
        RegisterFrameState::<XMMRegister>::unblock(list, reg);
        if !RegisterFrameState::<XMMRegister>::free(list).has(reg) {
            let node = RegisterFrameState::<XMMRegister>::get_value(list, reg);
            // If the register is not live after the current node, just remove its
            // value.
            if Self::is_current_node_last_use_of(this, node) {
                RegallocValueNodeInfo::remove_register_xmm_register(ValueNode::regalloc_info(node), reg);
            } else {
                Self::drop_register_value_register_frame_state_xmm_register(this, list, reg, force_spill);
            }
            RegisterFrameState::<XMMRegister>::add_to_free(list, reg);
        }
    }

    pub unsafe fn allocate_node_result(this: *mut Self, node: *mut ValueNode) {
        RegallocValueNodeInfo::set_no_spill(ValueNode::regalloc_info(node));
        let operand =
            UnallocatedOperand::cast_instruction_operand(ValueLocation::operand_mut(Node::result(node as *mut Node)));
        if matches!(operand.basic_policy(), BasicPolicy::FIXED_SLOT) {
            // Set the stack slot to exactly where the value is.
            let location = AllocatedOperand::new(
                LocationKind::STACK_SLOT,
                ValueNode::get_machine_representation(node),
                operand.fixed_slot_index(),
            );
            ValueLocation::set_allocated(Node::result(node as *mut Node), location);
            RegallocValueNodeInfo::spill(ValueNode::regalloc_info(node), location);
            let idx = operand.fixed_slot_index();
            if idx > 0 {
                // Reserve this slot by increasing the top and also marking slots below as
                // free. Assumes slots are processed in increasing order.
                check!(ValueNode::is_tagged(node), c"node->is_tagged()");
                check_ge!(idx, (*this).tagged.top, c"idx >= tagged_.top");
                let mut i = (*this).tagged.top;
                while i < idx {
                    let double_slot = is_double_representation(
                        NodeBase::properties(&raw const (*node).base.base).value_representation(),
                    );
                    VectorSpillSlotInfo::emplace_back_22::<i32, u32, bool, *mut i32, u32, *mut bool>(
                        &raw mut (*this).tagged.free_slots,
                        i,
                        ValueNode::live_range(node).start,
                        double_slot,
                    );
                    i = i.wrapping_add(1);
                }
                (*this).tagged.top = idx.wrapping_add(1);
            }
            return;
        }
        match operand.extended_policy() {
            ExtendedPolicy::FIXED_REGISTER => {
                let r = RegisterBase::<Register>::from_code(operand.fixed_register_index() as i8);
                Self::drop_register_value_at_end_register(this, r, false);
                ValueLocation::set_allocated(Node::result(node as *mut Node), Self::force_allocate(this, r, node));
            }
            ExtendedPolicy::MUST_HAVE_REGISTER => {
                ValueLocation::set_allocated(
                    Node::result(node as *mut Node),
                    Self::allocate_register_at_end(this, node),
                );
            }
            ExtendedPolicy::SAME_AS_INPUT => {
                let input = NodeBase::input(&raw mut (*node).base.base, operand.input_index());
                ValueLocation::set_allocated(
                    Node::result(node as *mut Node),
                    Self::force_allocate_const_input(this, ConstInput::new(input), node),
                );
                // Clear any hint that (probably) comes from this constraint.
                if RegallocValueNodeInfo::has_hint(ValueNode::regalloc_info(node)) {
                    RegallocValueNodeInfo::clear_hint(ValueNode::regalloc_info(input.node()));
                }
            }
            ExtendedPolicy::FIXED_FP_REGISTER => {
                let r = RegisterBase::<XMMRegister>::from_code(operand.fixed_register_index() as i8);
                Self::drop_register_value_at_end_xmm_register(this, r, false);
                ValueLocation::set_allocated(
                    Node::result(node as *mut Node),
                    Self::force_allocate_xmm_register(this, r, node),
                );
            }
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
        if !ValueNode::has_valid_live_range(node)
            && InstructionOperand::is_any_register(ValueLocation::operand_mut(Node::result(node as *mut Node)))
        {
            Self::free_registers_used_by(this, node);
        }
    }
}

pub trait DropRegisterValue<RegisterT>: Sized {
    unsafe fn drop_register_value(
        this: *mut StraightForwardRegisterAllocator,
        registers: *mut RegisterFrameState<RegisterT>,
        reg: RegisterT,
        force_spill: bool,
    );
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn drop_register_value_register_frame_state_register(
        this: *mut Self,
        registers: *mut RegisterFrameState<Register>,
        reg: Register,
        force_spill: bool,
    ) {
        // The register should not already be free.
        let node = RegisterFrameState::<Register>::get_value(registers, reg);
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                print_print_node_label(
                    print_str(
                        print_register::<Register>(
                            print_str(
                                MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                c"  dropping ".as_ptr(),
                            ),
                            reg,
                        ),
                        c" value ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c"\n".as_ptr(),
            );
        }
        let mach_repr = ValueNode::get_machine_representation(node);
        // Remove the register from the node's list.
        RegallocValueNodeInfo::remove_register(ValueNode::regalloc_info(node), reg);
        // Return if the removed value already has another register or is loadable
        // from memory.
        if RegallocValueNodeInfo::has_register(ValueNode::regalloc_info(node))
            || RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(node))
        {
            return;
        }
        // Try to move the value to another register. Do so without blocking that
        // register, as we may still want to use it elsewhere.
        if !RegisterFrameState::<Register>::unblocked_free_is_empty(registers) && !force_spill {
            let mut target_reg = RegisterFrameState::<Register>::unblocked_free(registers).first();
            let hint_reg = RegallocValueNodeInfo::get_register_hint::<Register>(ValueNode::regalloc_info(node));
            if hint_reg.base.is_valid() && RegisterFrameState::<Register>::unblocked_free(registers).has(hint_reg) {
                target_reg = hint_reg;
            }
            RegisterFrameState::<Register>::remove_from_free(registers, target_reg);
            RegisterFrameState::<Register>::set_value_without_blocking(registers, target_reg, node);
            // Emit a gapmove.
            let source = AllocatedOperand::new(LocationKind::REGISTER, mach_repr, reg.base.code() as i32);
            let target = AllocatedOperand::new(LocationKind::REGISTER, mach_repr, target_reg.base.code() as i32);
            Self::add_move_before_current_node(this, node, source.base.base, target);
            return;
        }
        // If all else fails, spill the value.
        Self::spill(this, node);
    }

    pub unsafe fn drop_register_value_register_frame_state_xmm_register(
        this: *mut Self,
        registers: *mut RegisterFrameState<XMMRegister>,
        reg: XMMRegister,
        force_spill: bool,
    ) {
        // The register should not already be free.
        let node = RegisterFrameState::<XMMRegister>::get_value(registers, reg);
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                print_print_node_label(
                    print_str(
                        print_register::<XMMRegister>(
                            print_str(
                                MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                c"  dropping ".as_ptr(),
                            ),
                            reg,
                        ),
                        c" value ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c"\n".as_ptr(),
            );
        }
        let mach_repr = ValueNode::get_machine_representation(node);
        // Remove the register from the node's list.
        RegallocValueNodeInfo::remove_register_xmm_register(ValueNode::regalloc_info(node), reg);
        // Return if the removed value already has another register or is loadable
        // from memory.
        if RegallocValueNodeInfo::has_register(ValueNode::regalloc_info(node))
            || RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(node))
        {
            return;
        }
        // Try to move the value to another register. Do so without blocking that
        // register, as we may still want to use it elsewhere.
        if !RegisterFrameState::<XMMRegister>::unblocked_free_is_empty(registers) && !force_spill {
            let mut target_reg = RegisterFrameState::<XMMRegister>::unblocked_free(registers).first();
            let hint_reg = RegallocValueNodeInfo::get_register_hint::<XMMRegister>(ValueNode::regalloc_info(node));
            if hint_reg.base.is_valid() && RegisterFrameState::<XMMRegister>::unblocked_free(registers).has(hint_reg) {
                target_reg = hint_reg;
            }
            RegisterFrameState::<XMMRegister>::remove_from_free(registers, target_reg);
            RegisterFrameState::<XMMRegister>::set_value_without_blocking(registers, target_reg, node);
            // Emit a gapmove.
            let source = AllocatedOperand::new(LocationKind::REGISTER, mach_repr, reg.base.code() as i32);
            let target = AllocatedOperand::new(LocationKind::REGISTER, mach_repr, target_reg.base.code() as i32);
            Self::add_move_before_current_node(this, node, source.base.base, target);
            return;
        }
        // If all else fails, spill the value.
        Self::spill(this, node);
    }
}

impl DropRegisterValue<Register> for StraightForwardRegisterAllocator {
    #[inline(always)]
    unsafe fn drop_register_value(
        this: *mut Self,
        registers: *mut RegisterFrameState<Register>,
        reg: Register,
        force_spill: bool,
    ) {
        StraightForwardRegisterAllocator::drop_register_value_register_frame_state_register(
            this,
            registers,
            reg,
            force_spill,
        )
    }
}

impl DropRegisterValue<XMMRegister> for StraightForwardRegisterAllocator {
    #[inline(always)]
    unsafe fn drop_register_value(
        this: *mut Self,
        registers: *mut RegisterFrameState<XMMRegister>,
        reg: XMMRegister,
        force_spill: bool,
    ) {
        StraightForwardRegisterAllocator::drop_register_value_register_frame_state_xmm_register(
            this,
            registers,
            reg,
            force_spill,
        )
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn drop_register_value(this: *mut Self, reg: Register) {
        Self::drop_register_value_register_frame_state_register(this, &raw mut (*this).general_registers, reg, false);
    }

    pub unsafe fn drop_register_value_xmm_register(this: *mut Self, reg: XMMRegister) {
        Self::drop_register_value_register_frame_state_xmm_register(
            this,
            &raw mut (*this).double_registers,
            reg,
            false,
        );
    }

    pub unsafe fn initialize_branch_target_phis(this: *mut Self, predecessor_id: i32, target: *mut BasicBlock) {
        if !BasicBlock::has_phi(target) {
            return;
        }
        // Phi moves are emitted by resolving all phi moves as a single parallel move,
        // which means we shouldn't update register state as we go (as if we were
        // emitting a series of serialised moves) but rather take 'old' register
        // state as the phi input.
        let phis = BasicBlock::phis(target);
        let mut phi_it = <ThreadedListBase<Phi>>::begin(phis);
        while !{
            let a = <ThreadedListBase<Phi>>::end(phis);
            phi_it.eq(a)
        } {
            let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut phi_it);
            if !ValueNode::has_valid_live_range(phi as *const ValueNode) {
                // We might still have left over dead Phis, due to phis being kept
                // alive by deopts that the representation analysis dropped. Clear
                // them out now.
                phi_it = <ThreadedListBase<Phi>>::remove_at(phis, phi_it);
            } else {
                let input = NodeBase::input(&raw mut (*phi).base.base, predecessor_id);
                ValueLocation::inject_location(
                    input.location() as *mut ValueLocation,
                    RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(input.node())),
                );
                <ThreadedListBaseIterator<Phi>>::inc(&raw mut phi_it);
            }
        }
    }

    pub unsafe fn initialize_conditional_branch_target(
        this: *mut Self,
        control_node: *mut ConditionalControlNode,
        target: *mut BasicBlock,
    ) {
        if BasicBlock::has_state(target) {
            // Not a fall-through branch, copy the state over.
            Self::initialize_branch_target_register_values(this, control_node as *mut ControlNode, target);
            return;
        }
        if BasicBlock::is_edge_split_block(target) {
            Self::initialize_empty_block_register_values(this, control_node as *mut ControlNode, target);
        }
    }

    pub unsafe fn allocate_control_node(this: *mut Self, node: *mut ControlNode, block: *mut BasicBlock) {
        (*this).current_node = node as *mut NodeBase;
        // Only Throw can lazy deopt and throw so far.
        if NodeBase::is::<{ NodeBase::OPCODE_OF_ABORT as u16 }>(node as *const NodeBase) {
            // Do nothing.
            // Either there are no special properties, or there's a call but it doesn't
            // matter because we'll abort anyway.
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                {
                    rt::local!(t, ProcessingState);
                    MaglevPrintingVisitor::process_control_node((*this).printing_visitor.arrow(), node, {
                        Self::get_current_state(t, this);
                        t
                    });
                }
            }
        } else if NodeBase::is::<{ NodeBase::OPCODE_OF_DEOPT as u16 }>(node as *const NodeBase) {
            // No temporaries.
            Self::allocate_eager_deopt(this, NodeBase::eager_deopt_info(node as *mut NodeBase));
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                {
                    rt::local!(t, ProcessingState);
                    MaglevPrintingVisitor::process_control_node((*this).printing_visitor.arrow(), node, {
                        Self::get_current_state(t, this);
                        t
                    });
                }
            }
        } else if NodeBase::is::<{ NodeBase::OPCODE_OF_THROW as u16 }>(node as *const NodeBase) {
            Self::allocate_node(this, node as *mut NodeBase);
        } else {
            let unconditional = NodeBase::try_cast_unconditional_control_node(node as *mut NodeBase);
            if !unconditional.is_null() {
                // No temporaries.
                let predecessor_id = BasicBlock::predecessor_id(block);
                let target = UnconditionalControlNode::target(unconditional);
                if BasicBlock::has_state(target) {
                    // Not a fallthrough.
                    Self::initialize_branch_target_phis(this, predecessor_id, target);
                    Self::merge_register_values(this, unconditional as *mut ControlNode, target, predecessor_id);
                    if BasicBlock::has_phi(target) {
                        let range = BasicBlock::phis(target);
                        let mut begin = <ThreadedListBase<Phi>>::begin(range);
                        let end = <ThreadedListBase<Phi>>::end(range);
                        while !begin.eq(end) {
                            let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
                            Self::update_use(this, NodeBase::input(&raw mut (*phi).base.base, predecessor_id));
                            <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
                        }
                    }
                } else if BasicBlock::is_edge_split_block(target) {
                    // MaglevOptimizer can rewrite control flow when folding conditionals.
                    // This can make a spurious edge split block connected by unconditional
                    // jumps.
                    // TODO(victorgomes): consider eliminating those empty blocks before
                    // regalloc.
                    Self::initialize_empty_block_register_values(this, node, target);
                } else {
                    // Fallthrough.
                }
                // For JumpLoops, now update the uses of any node used in, but not defined
                // in the loop. This makes sure that such nodes' lifetimes are extended to
                // the entire body of the loop. This must be after phi initialisation so
                // that value dropping in the phi initialisation doesn't think these
                // extended lifetime nodes are dead.
                let jump_loop =
                    NodeBase::try_cast::<JumpLoop, { NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(node as *mut NodeBase);
                if !jump_loop.is_null() {
                    let range = JumpLoop::used_nodes(jump_loop);
                    for mut input_pair in rt::values(range.begin(), range.end()) {
                        let input_node = input_pair.first;
                        let input_location = &raw mut input_pair.second;
                        if !RegallocValueNodeInfo::has_register(ValueNode::regalloc_info(input_node))
                            && !RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(input_node))
                        {
                            // If the value isn't loadable by the end of a loop (this can happen
                            // e.g. when a deferred throw doesn't spill it, and an exception
                            // handler drops the value)
                            Self::spill(this, input_node);
                        }
                        Self::update_use_value_node(this, input_node, input_location);
                    }
                }
                if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                    {
                        rt::local!(t, ProcessingState);
                        MaglevPrintingVisitor::process_control_node((*this).printing_visitor.arrow(), node, {
                            Self::get_current_state(t, this);
                            t
                        });
                    }
                }
            } else {
                Self::assign_inputs(this, node as *mut NodeBase);
                Self::verify_inputs(this, node as *mut NodeBase);
                if NodeBase::properties(node as *const NodeBase).is_call() {
                    Self::spill_and_clear_registers(this);
                }
                RegisterFrameState::<Register>::clear_blocked(&raw mut (*this).general_registers);
                RegisterFrameState::<XMMRegister>::clear_blocked(&raw mut (*this).double_registers);
                Self::verify_register_state(this);
                if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                    {
                        rt::local!(t, ProcessingState);
                        MaglevPrintingVisitor::process_control_node((*this).printing_visitor.arrow(), node, {
                            Self::get_current_state(t, this);
                            t
                        });
                    }
                }
                // Finally, initialize the merge states of branch targets, including the
                // fallthrough, with the final state after all allocation
                let conditional = NodeBase::try_cast_branch_control_node(node as *mut NodeBase);
                if !conditional.is_null() {
                    Self::initialize_conditional_branch_target(
                        this,
                        conditional as *mut ConditionalControlNode,
                        BranchControlNode::if_true(conditional),
                    );
                    Self::initialize_conditional_branch_target(
                        this,
                        conditional as *mut ConditionalControlNode,
                        BranchControlNode::if_false(conditional),
                    );
                } else {
                    let control_node =
                        NodeBase::try_cast::<Switch, { NodeBase::OPCODE_OF_SWITCH as u16 }>(node as *mut NodeBase);
                    if !control_node.is_null() {
                        let targets = Switch::targets(control_node) as *const BasicBlockRef;
                        let mut i: i32 = 0;
                        while i < Switch::size(control_node) {
                            Self::initialize_conditional_branch_target(
                                this,
                                &raw mut (*control_node).base.base.base,
                                BasicBlockRef::block_ptr(targets.offset(i as isize)),
                            );
                            i += 1;
                        }
                        if Switch::has_fallthrough(control_node) {
                            Self::initialize_conditional_branch_target(
                                this,
                                &raw mut (*control_node).base.base.base,
                                Switch::fallthrough(control_node),
                            );
                        }
                    }
                }
            }
        }
        Self::verify_register_state(this);
    }

    pub unsafe fn set_loop_phi_register_hint_register(this: *mut Self, phi: *mut Phi, reg: Register) {
        let hint = UnallocatedOperand::with_policy_and_virtual_register(
            ExtendedPolicy::FIXED_REGISTER,
            reg.base.code() as i32,
            NO_VREG,
        );
        let mut range = NodeBase::inputs(&raw mut (*phi).base.base);
        let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
        let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
        while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
            let input = begin.deref::<Input, 0>();
            if NodeBase::id(&raw const (*input.node()).base.base) > NodeBase::id(&raw const (*phi).base.base) {
                ValueNode::set_hint(input.node(), hint.base);
            }
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
        }
    }

    pub unsafe fn set_loop_phi_register_hint_xmm_register(this: *mut Self, phi: *mut Phi, reg: XMMRegister) {
        let hint = UnallocatedOperand::with_policy_and_virtual_register(
            ExtendedPolicy::FIXED_FP_REGISTER,
            reg.base.code() as i32,
            NO_VREG,
        );
        let mut range = NodeBase::inputs(&raw mut (*phi).base.base);
        let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
        let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
        while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
            let input = begin.deref::<Input, 0>();
            if NodeBase::id(&raw const (*input.node()).base.base) > NodeBase::id(&raw const (*phi).base.base) {
                ValueNode::set_hint(input.node(), hint.base);
            }
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
        }
    }

    pub unsafe fn try_allocate_to_input(this: *mut Self, phi: *mut Phi) {
        // Try allocate phis to a register used by any of the inputs.
        let mut range = NodeBase::inputs(&raw mut (*phi).base.base);
        let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
        let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
        while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
            let input = begin.deref::<Input, 0>();
            if InstructionOperand::is_register(input.operand()) {
                // We assume Phi nodes only point to tagged values, and so they use a
                // general register.
                let reg = ValueLocation::assigned_general_register(input.location() as *const ValueLocation);
                if RegisterFrameState::<Register>::unblocked_free(&raw const (*this).general_registers).has(reg) {
                    ValueLocation::set_allocated(
                        Node::result(phi as *mut Node),
                        Self::force_allocate(this, reg, phi as *mut ValueNode),
                    );
                    Self::set_loop_phi_register_hint_register(this, phi, reg);
                    if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                        {
                            rt::local!(t, ProcessingState);
                            MaglevPrintingVisitor::process((*this).printing_visitor.arrow(), phi, {
                                Self::get_current_state(t, this);
                                t
                            });
                        }
                        basic_ostream::shl(
                            print_instruction_operand(
                                print_str(
                                    MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                    c"phi (reuse) ".as_ptr(),
                                ),
                                input.operand(),
                            ),
                            Some(endl),
                        );
                    }
                    return;
                }
            }
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
        }
    }

    pub unsafe fn add_move_before_current_node(
        this: *mut Self,
        mut node: *mut ValueNode,
        source: InstructionOperand,
        mut target: AllocatedOperand,
    ) {
        let mut gap_move: *mut Node = if source.is_constant() {
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                basic_ostream::shl(
                    print_print_node_label(
                        print_str(
                            print_instruction_operand(
                                print_str(
                                    MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                    c"  constant gap move: ".as_ptr(),
                                ),
                                &raw const target.base.base,
                            ),
                            c" ← ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    Some(endl),
                );
            }
            NodeBase::make_usize_usize_3::<
                *mut ValueNode,
                AllocatedOperand,
                ConstantGapMove,
                { NodeBase::OPCODE_OF_CONSTANT_GAP_MOVE as u16 },
            >(MaglevCompilationInfo::zone((*this).compilation_info), 0, &raw mut node, &raw mut target)
                as *mut Node
        } else {
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                basic_ostream::shl(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_instruction_operand(
                                        print_str(
                                            MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                            c"  gap move: ".as_ptr(),
                                        ),
                                        &raw const target.base.base,
                                    ),
                                    c" ← ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*node).base.base),
                            ),
                            c":".as_ptr(),
                        ),
                        &raw const source,
                    ),
                    Some(endl),
                );
            }
            NodeBase::make_usize_usize_3::<
                AllocatedOperand,
                AllocatedOperand,
                GapMove,
                { NodeBase::OPCODE_OF_GAP_MOVE as u16 },
            >(
                MaglevCompilationInfo::zone((*this).compilation_info),
                0,
                &mut AllocatedOperand::cast_instruction_operand(&raw const source),
                &raw mut target,
            ) as *mut Node
        };
        NodeBase::set_regalloc_info(
            gap_move as *mut NodeBase,
            Zone::make::<RegallocNodeInfo>(
                MaglevCompilationInfo::zone((*this).compilation_info),
                RegallocNodeInfo::new(
                    MaglevCompilationInfo::zone((*this).compilation_info),
                    NodeBase::input_count(gap_move as *const NodeBase),
                ),
            ),
        );
        if MaglevCompilationInfo::has_graph_labeller((*this).compilation_info) {
            MaglevGraphLabeller::register_node(Self::graph_labeller(this), gap_move as *const NodeBase);
        }
        let block =
            *ZoneVector::<*mut BasicBlock>::index(Graph::blocks((*this).graph), (*this).current_block_id as usize);
        if (*this).node_it == ZoneVector::<*mut Node>::end(BasicBlock::nodes(block)) {
            // We're at the control node, so append instead.
            ZoneVector::<*mut Node>::push_back(BasicBlock::nodes(block), &raw const gap_move);
            (*this).node_it = ZoneVector::<*mut Node>::end(BasicBlock::nodes(block));
        } else {
            // We should not add any gap move before a GetSecondReturnedValue.
            ZoneVector::<BlockPatch>::emplace_back_node(
                &raw mut (*this).patches,
                &mut rt::ptr_diff((*this).node_it, ZoneVector::<*mut Node>::begin(BasicBlock::nodes(block))),
                &raw mut gap_move,
            );
        }
    }

    pub unsafe fn spill(this: *mut Self, node: *mut ValueNode) {
        if RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(node)) {
            return;
        }
        Self::allocate_spill_slot(this, node);
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            basic_ostream::shl(
                print_print_node_label(
                    print_str(
                        print_instruction_operand(
                            print_str(
                                MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                c"  spill: ".as_ptr(),
                            ),
                            &RegallocValueNodeInfo::spill_slot(ValueNode::regalloc_info(node)).base.base,
                        ),
                        c" ← ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                Some(endl),
            );
        }
    }

    pub unsafe fn assign_fixed_input(this: *mut Self, input: Input) {
        let operand = UnallocatedOperand::cast_instruction_operand(input.operand());
        let node = input.node();
        let location = RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node));
        match operand.extended_policy() {
            ExtendedPolicy::MUST_HAVE_REGISTER => {
                // Allocated in assign_arbitrary_register_input.
                if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                    print_str(
                        print_print_node_label(
                            print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"- ".as_ptr()),
                            &PrintNodeLabel::new(&raw const (*input.node()).base.base),
                        ),
                        c" has arbitrary register\n".as_ptr(),
                    );
                }
                return;
            }
            ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT => {
                // Allocated in assign_any_input.
                if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                    print_str(
                        print_print_node_label(
                            print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"- ".as_ptr()),
                            &PrintNodeLabel::new(&raw const (*input.node()).base.base),
                        ),
                        c" has arbitrary location\n".as_ptr(),
                    );
                }
                return;
            }
            ExtendedPolicy::FIXED_REGISTER => {
                let reg = RegisterBase::<Register>::from_code(operand.fixed_register_index() as i8);
                ValueLocation::set_allocated(
                    input.location() as *mut ValueLocation,
                    Self::force_allocate(this, reg, node),
                );
            }
            ExtendedPolicy::FIXED_FP_REGISTER => {
                let reg = RegisterBase::<XMMRegister>::from_code(operand.fixed_register_index() as i8);
                ValueLocation::set_allocated(
                    input.location() as *mut ValueLocation,
                    Self::force_allocate_xmm_register(this, reg, node),
                );
            }
            ExtendedPolicy::REGISTER_OR_SLOT
            | ExtendedPolicy::SAME_AS_INPUT
            | ExtendedPolicy::NONE
            | ExtendedPolicy::MUST_HAVE_SLOT => {
                unreachable!();
            }
        }
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                print_instruction_operand(
                    print_str(
                        print_print_node_label(
                            print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"- ".as_ptr()),
                            &PrintNodeLabel::new(&raw const (*input.node()).base.base),
                        ),
                        c" in forced ".as_ptr(),
                    ),
                    input.operand(),
                ),
                c"\n".as_ptr(),
            );
        }
        let allocated = AllocatedOperand::cast_instruction_operand(input.operand());
        if InstructionOperand::ne(&raw const location, &raw const allocated.base.base) {
            Self::add_move_before_current_node(this, node, location, allocated);
        }
        Self::update_use(this, input);
        // Clear any hint that (probably) comes from this fixed use.
        RegallocValueNodeInfo::clear_hint(ValueNode::regalloc_info(input.node()));
    }

    pub unsafe fn mark_as_clobbered(this: *mut Self, node: *mut ValueNode, location: *const AllocatedOperand) {
        if ValueNode::use_double_register(node) {
            let reg = (*location).base.get_double_register();
            Self::drop_register_value_xmm_register(this, reg);
            RegisterFrameState::<XMMRegister>::add_to_free(&raw mut (*this).double_registers, reg);
        } else {
            let reg = (*location).base.get_register();
            Self::drop_register_value(this, reg);
            RegisterFrameState::<Register>::add_to_free(&raw mut (*this).general_registers, reg);
        }
    }
}

pub unsafe fn same_as_input(node: *mut ValueNode, input: Input) -> bool {
    let operand =
        UnallocatedOperand::cast_instruction_operand(ValueLocation::operand_mut(Node::result(node as *mut Node)));
    operand.has_same_as_input_policy() && input.eq(NodeBase::input(&raw mut (*node).base.base, operand.input_index()))
}

pub unsafe fn input_hint(node: *mut NodeBase, input: Input) -> InstructionOperand {
    let value_node = NodeBase::try_cast_value_node(node);
    if value_node.is_null() {
        return *RegallocValueNodeInfo::hint(ValueNode::regalloc_info(input.node()));
    }
    if same_as_input(value_node, input) {
        *RegallocValueNodeInfo::hint(ValueNode::regalloc_info(value_node))
    } else {
        *RegallocValueNodeInfo::hint(ValueNode::regalloc_info(input.node()))
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn assign_arbitrary_register_input(this: *mut Self, mut result_node: *mut NodeBase, mut input: Input) {
        // Already assigned in assign_fixed_input
        if !(*input.operand()).is_unallocated() {
            return;
        }
        let operand = UnallocatedOperand::cast_instruction_operand(input.operand());
        if matches!(operand.extended_policy(), ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT) {
            // Allocated in assign_any_input.
            return;
        }
        let mut node = input.node();
        let mut is_clobbered = ValueLocation::cloberred(input.location() as *mut ValueLocation);
        let location = AssignArbitraryRegisterInputClosure::call(&AssignArbitraryRegisterInputClosure {
            result_node: &raw mut result_node,
            input: &raw mut input,
            is_clobbered: &raw mut is_clobbered,
            node: &raw mut node,
            this_: this,
        });
        ValueLocation::set_allocated(input.location() as *mut ValueLocation, location);
        Self::update_use(this, input);
        // Only need to mark the location as clobbered if the node wasn't already
        // killed by update_use.
        if is_clobbered && !RegallocValueNodeInfo::has_no_more_uses(ValueNode::regalloc_info(node)) {
            Self::mark_as_clobbered(this, node, &raw const location);
        }
        // Clobbered inputs should no longer be in the allocated location, as far as
        // the register allocator is concerned. This will happen either via
        // clobbering, or via this being the last use.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignArbitraryRegisterInputClosure {
    pub result_node: *mut *mut NodeBase,
    pub input: *mut Input,
    pub is_clobbered: *mut bool,
    pub node: *mut *mut ValueNode,
    pub this_: *mut StraightForwardRegisterAllocator,
}

impl AssignArbitraryRegisterInputClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> AllocatedOperand {
        let hint = input_hint(*(*this).result_node, *(*this).input);
        let existing_register_location: InstructionOperand = if *(*this).is_clobbered {
            // For clobbered inputs, we want to pick a different register than
            // non-clobbered inputs, so that we don't clobber those.
            if ValueNode::use_double_register(*(*this).node) {
                RegisterFrameState::<XMMRegister>::try_choose_unblocked_input_register(
                    &raw mut (*(*this).this_).double_registers,
                    *(*this).node,
                )
            } else {
                RegisterFrameState::<Register>::try_choose_unblocked_input_register(
                    &raw mut (*(*this).this_).general_registers,
                    *(*this).node,
                )
            }
        } else {
            let value_node = NodeBase::try_cast_value_node(*(*this).result_node);
            // Only use the hint if it helps with the result's allocation due to
            // same-as-input policy. Otherwise this doesn't affect regalloc.
            let result_hint: InstructionOperand = if !value_node.is_null() && same_as_input(value_node, *(*this).input)
            {
                *RegallocValueNodeInfo::hint(ValueNode::regalloc_info(value_node))
            } else {
                InstructionOperand::new()
            };
            if ValueNode::use_double_register(*(*this).node) {
                RegisterFrameState::<XMMRegister>::try_choose_input_register(
                    &raw mut (*(*this).this_).double_registers,
                    *(*this).node,
                    &raw const result_hint,
                )
            } else {
                RegisterFrameState::<Register>::try_choose_input_register(
                    &raw mut (*(*this).this_).general_registers,
                    *(*this).node,
                    &raw const result_hint,
                )
            }
        };
        // Reuse an existing register if possible.
        if existing_register_location.is_any_location_operand() {
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_str(
                                print_print_node_label(
                                    print_str(
                                        MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                        c"- ".as_ptr(),
                                    ),
                                    &PrintNodeLabel::new(&raw const (*(*(*this).input).node()).base.base),
                                ),
                                c" in ".as_ptr(),
                            ),
                            if *(*this).is_clobbered { c"clobbered ".as_ptr() } else { rt::EMPTY.as_ptr() },
                        ),
                        &raw const existing_register_location,
                    ),
                    c"\n".as_ptr(),
                );
            }
            return AllocatedOperand::cast_instruction_operand(&raw const existing_register_location);
        }
        // Otherwise, allocate a register for the node and load it in from there.
        let existing_location = RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(*(*this).node));
        let allocation =
            StraightForwardRegisterAllocator::allocate_register((*this).this_, *(*this).node, &raw const hint);
        StraightForwardRegisterAllocator::add_move_before_current_node(
            (*this).this_,
            *(*this).node,
            existing_location,
            allocation,
        );
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                print_instruction_operand(
                    print_str(
                        print_instruction_operand(
                            print_str(
                                print_str(
                                    print_print_node_label(
                                        print_str(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                            c"- ".as_ptr(),
                                        ),
                                        &PrintNodeLabel::new(&raw const (*(*(*this).input).node()).base.base),
                                    ),
                                    c" in ".as_ptr(),
                                ),
                                if *(*this).is_clobbered { c"clobbered ".as_ptr() } else { rt::EMPTY.as_ptr() },
                            ),
                            &raw const allocation.base.base,
                        ),
                        c" ← ".as_ptr(),
                    ),
                    &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(*(*this).node)),
                ),
                c"\n".as_ptr(),
            );
        }
        allocation
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn assign_any_input(this: *mut Self, input: Input) {
        // Already assigned in assign_fixed_input or assign_arbitrary_register_input.
        if !(*input.operand()).is_unallocated() {
            return;
        }
        let node = input.node();
        let location = RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node));
        ValueLocation::inject_location(input.location() as *mut ValueLocation, location);
        if InstructionOperand::is_any_register(&raw const location) {
            let allocation = AllocatedOperand::cast_instruction_operand(&raw const location);
            if InstructionOperand::is_double_register(&raw const allocation.base.base) {
                RegisterFrameState::<XMMRegister>::block(
                    &raw mut (*this).double_registers,
                    allocation.base.get_double_register(),
                );
            } else {
                RegisterFrameState::<Register>::block(
                    &raw mut (*this).general_registers,
                    allocation.base.get_register(),
                );
            }
        }
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                print_instruction_operand(
                    print_str(
                        print_print_node_label(
                            print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"- ".as_ptr()),
                            &PrintNodeLabel::new(&raw const (*input.node()).base.base),
                        ),
                        c" in original ".as_ptr(),
                    ),
                    &raw const location,
                ),
                c"\n".as_ptr(),
            );
        }
        Self::update_use(this, input);
    }

    pub unsafe fn assign_inputs(this: *mut Self, node: *mut NodeBase) {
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
        let mut range = NodeBase::inputs(node);
        let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
        let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
        while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
            let input = begin.deref::<Input, 0>();
            Self::assign_fixed_input(this, input);
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
        }
        Self::assign_fixed_temporaries(this, node);
        let mut range_2 = NodeBase::inputs(node);
        let mut begin_2 = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range_2);
        let end_2 = transform_view::<NodeBaseInputsClosure>::end(&raw mut range_2);
        while !eq_iterator::<NodeBaseInputsClosure>(begin_2, end_2) {
            let input = begin_2.deref::<Input, 0>();
            Self::assign_arbitrary_register_input(this, node, input);
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin_2);
        }
        Self::assign_arbitrary_temporaries(this, node);
        let mut range_3 = NodeBase::inputs(node);
        let mut begin_3 = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range_3);
        let end_3 = transform_view::<NodeBaseInputsClosure>::end(&raw mut range_3);
        while !eq_iterator::<NodeBaseInputsClosure>(begin_3, end_3) {
            let input = begin_3.deref::<Input, 0>();
            Self::assign_any_input(this, input);
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin_3);
        }
    }

    pub unsafe fn verify_inputs(this: *mut Self, node: *mut NodeBase) {}

    pub unsafe fn verify_register_state(this: *mut Self) {}

    pub unsafe fn spill_registers(this: *mut Self) {
        let mut spill = SpillRegistersClosure { this_: this };
        RegisterFrameState::<Register>::for_each_used_register::<SpillRegistersClosure>(
            &raw const (*this).general_registers,
            &raw mut spill,
        );
        RegisterFrameState::<XMMRegister>::for_each_used_register::<SpillRegistersClosure>(
            &raw const (*this).double_registers,
            &raw mut spill,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpillRegistersClosure {
    pub this_: *mut StraightForwardRegisterAllocator,
}

impl SpillRegistersClosure {
    #[inline]
    pub unsafe fn call<reg_auto: Copy>(this: *const Self, reg: reg_auto, node: *mut ValueNode) {
        StraightForwardRegisterAllocator::spill((*this).this_, node);
    }
}

impl<reg_auto: Copy> Call_2<reg_auto> for SpillRegistersClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, reg: reg_auto, node: *mut ValueNode) {
        SpillRegistersClosure::call::<reg_auto>(this, reg, node)
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn spill_and_clear_registers(this: *mut Self) {
        Self::spill_and_clear_registers_with_registers::<Register>(this, &raw mut (*this).general_registers);
        Self::spill_and_clear_registers_with_registers::<XMMRegister>(this, &raw mut (*this).double_registers);
    }

    pub unsafe fn clear_registers(this: *mut Self) {
        Self::clear_registers_with_registers::<Register>(this, &raw mut (*this).general_registers);
        Self::clear_registers_with_registers::<XMMRegister>(this, &raw mut (*this).double_registers);
    }

    pub unsafe fn save_register_snapshot(this: *mut Self, node: *mut NodeBase) {
        let mut snapshot = RegisterSnapshot::new();
        RegisterFrameState::<Register>::for_each_used_register_save_register_snapshot_closure(
            &raw const (*this).general_registers,
            &mut StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure_2 { snapshot: &raw mut snapshot },
        );
        snapshot.live_registers = RegisterFrameState::<Register>::used(&raw const (*this).general_registers);
        snapshot.live_double_registers = RegisterFrameState::<XMMRegister>::used(&raw const (*this).double_registers);
        // If a value node, then the result register is removed from the snapshot.
        let value_node = NodeBase::try_cast_value_node(node);
        if !value_node.is_null() {
            if ValueNode::use_double_register(value_node) {
                RegListBase::<XMMRegister>::clear(
                    &raw mut snapshot.live_double_registers,
                    to_double_register_value_location(Node::result(value_node as *mut Node)),
                );
            } else {
                let reg = to_register_value_location(Node::result(value_node as *mut Node));
                RegListBase::<Register>::clear(&raw mut snapshot.live_registers, reg);
                RegListBase::<Register>::clear(&raw mut snapshot.live_tagged_registers, reg);
            }
        }
        if NodeBase::properties(node).can_eager_deopt() {
            // If we eagerly deopt after a deferred call, the registers saved by the
            // runtime call might not include the inputs into the eager deopt. Here, we
            // make sure that all the eager deopt registers are included in the
            // snapshot.
            let mut input = DeoptInfo::input_locations(NodeBase::eager_deopt_info(node) as *const DeoptInfo);
            EagerDeoptInfo::for_each_input::<StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure>(
                NodeBase::eager_deopt_info(node),
                &mut StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure {
                    input: &raw mut input,
                    snapshot: &raw mut snapshot,
                },
            );
            let _cmp = cmp_eq_impl_input_location(
                input,
                DeoptInfo::input_locations_end(NodeBase::eager_deopt_info(node) as *const DeoptInfo),
            );
            rt::check!(_cmp, v8_fatal, c"input == node->eager_deopt_info()->input_locations_end()");
        }
        NodeBase::set_register_snapshot(node, snapshot);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure_2 {
    pub snapshot: *mut RegisterSnapshot,
}

impl StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, reg: Register, node: *mut ValueNode) {
        if matches!(
            NodeBase::properties(&raw const (*node).base.base).value_representation(),
            ValueRepresentation::Tagged
        ) {
            RegListBase::<Register>::set(&raw mut (*(*this).snapshot).live_tagged_registers, reg);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure {
    pub input: *mut *mut InputLocation,
    pub snapshot: *mut RegisterSnapshot,
}

impl StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        if ValueLocation::is_any_register(*(*this).input as *const ValueLocation) {
            if ValueLocation::is_double_register(*(*this).input as *const ValueLocation) {
                RegListBase::<XMMRegister>::set(
                    &raw mut (*(*this).snapshot).live_double_registers,
                    ValueLocation::assigned_double_register(*(*this).input as *const ValueLocation),
                );
            } else {
                RegListBase::<Register>::set(
                    &raw mut (*(*this).snapshot).live_registers,
                    ValueLocation::assigned_general_register(*(*this).input as *const ValueLocation),
                );
                if ValueNode::is_tagged(node) {
                    RegListBase::<Register>::set(
                        &raw mut (*(*this).snapshot).live_tagged_registers,
                        ValueLocation::assigned_general_register(*(*this).input as *const ValueLocation),
                    );
                }
            }
        }
        *(*this).input = (*(*this).input).add(1);
    }
}

impl maglev_code_generator::Call for StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode) {
        StraightForwardRegisterAllocatorSaveRegisterSnapshotClosure::call(this, node)
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn allocate_spill_slot(this: *mut Self, node: *mut ValueNode) {
        let is_tagged = matches!(
            NodeBase::properties(&raw const (*node).base.base).value_representation(),
            ValueRepresentation::Tagged
        );
        let slot_size: u32 = 1;
        let double_slot =
            is_double_representation(NodeBase::properties(&raw const (*node).base.base).value_representation());
        let slots: *mut SpillSlots = if is_tagged { &raw mut (*this).tagged } else { &raw mut (*this).untagged };
        let representation = ValueNode::get_machine_representation(node);
        // TODO(victorgomes): We don't currently reuse double slots on arm.
        let free_slot: u32;
        if !(*V8_FLAGS.p()).maglev_reuse_stack_slots.to_bool()
            || slot_size > 1
            || VectorSpillSlotInfo::empty(&raw const (*slots).free_slots)
        {
            free_slot = ((*slots).top as u32).wrapping_add(slot_size).wrapping_sub(1);
            (*slots).top = (*slots).top.wrapping_add(slot_size as i32);
        } else {
            let start = ValueNode::live_range(node).start;
            let mut it = upper_bound_with_comp::<__wrap_iter<*mut SpillSlotInfo>, u32, AllocateSpillSlotClosure>(
                VectorSpillSlotInfo::begin(&raw mut (*slots).free_slots),
                VectorSpillSlotInfo::end(&raw mut (*slots).free_slots),
                &raw const start,
                AllocateSpillSlotClosure { _empty: 0 },
            );
            // {it} points to the first invalid slot. Decrement it to get to the last
            // valid slot freed before {start}.
            if !eq_wrap_iter::<SpillSlotInfo>(it, VectorSpillSlotInfo::begin(&raw mut (*slots).free_slots)) {
                __wrap_iter::<*mut SpillSlotInfo>::dec(&raw mut it);
            }
            // TODO(olivf): Currently we cannot mix double and normal stack slots since
            // the gap resolver treats them independently and cannot detect cycles via
            // shared slots.
            while !eq_wrap_iter::<SpillSlotInfo>(it, VectorSpillSlotInfo::begin(&raw mut (*slots).free_slots)) {
                if (*it.arrow()).double_slot == double_slot {
                    break;
                }
                __wrap_iter::<*mut SpillSlotInfo>::dec(&raw mut it);
            }
            if !eq_wrap_iter::<SpillSlotInfo>(it, VectorSpillSlotInfo::begin(&raw mut (*slots).free_slots)) {
                check_eq_4!(double_slot, (*it.arrow()).double_slot, c"double_slot == it->double_slot");
                let _cmp = cmp_gt_impl_lhs_u32(start, (*it.arrow()).freed_at_position);
                rt::check!(_cmp, v8_fatal, c"start > it->freed_at_position");
                free_slot = (*it.arrow()).slot_index;
                VectorSpillSlotInfo::erase_spill_slot_info(
                    &raw mut (*slots).free_slots,
                    __wrap_iter::<*const SpillSlotInfo>::from_ptr(it),
                );
            } else {
                let v = (*slots).top;
                (*slots).top = v.wrapping_add(1);
                free_slot = v as u32;
            }
        }
        RegallocValueNodeInfo::spill(
            ValueNode::regalloc_info(node),
            AllocatedOperand::new(LocationKind::STACK_SLOT, representation, free_slot as i32),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateSpillSlotClosure {
    pub _empty: u8,
}

impl AllocateSpillSlotClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, s: u32, slot_info: SpillSlotInfo) -> bool { slot_info.freed_at_position >= s }
}

impl tunable::Call<u32, SpillSlotInfo, bool> for AllocateSpillSlotClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, s: u32, slot_info: SpillSlotInfo) -> bool {
        AllocateSpillSlotClosure::call(this, s, slot_info)
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn allocate_register(
        this: *mut Self,
        node: *mut ValueNode,
        hint: *const InstructionOperand,
    ) -> AllocatedOperand {
        if ValueNode::use_double_register(node) {
            if RegisterFrameState::<XMMRegister>::unblocked_free_is_empty(&raw const (*this).double_registers) {
                Self::free_unblocked_register::<XMMRegister>(this, RegListBase::<XMMRegister>::new());
            }
            RegisterFrameState::<XMMRegister>::allocate_register(&raw mut (*this).double_registers, node, hint)
        } else {
            if RegisterFrameState::<Register>::unblocked_free_is_empty(&raw const (*this).general_registers) {
                Self::free_unblocked_register::<Register>(this, RegListBase::<Register>::new());
            }
            RegisterFrameState::<Register>::allocate_register(&raw mut (*this).general_registers, node, hint)
        }
    }

    pub unsafe fn is_current_node_last_use_of(this: *mut Self, node: *mut ValueNode) -> bool {
        ValueNode::live_range(node).end == NodeBase::id((*this).current_node)
    }

    pub unsafe fn ensure_free_register_at_end_register(this: *mut Self, hint: *const InstructionOperand) {
        let registers = Self::get_register_frame_state_register(this);
        // If we still have free registers, pick one of those.
        if !RegisterFrameState::<Register>::unblocked_free(registers).is_empty() {
            return;
        }
        // If the current node is a last use of an input, pick a register containing
        // the input. Prefer the hint register if available.
        let hint_reg = get_register_hint_register(hint);
        if !RegisterFrameState::<Register>::free(registers).has(hint_reg)
            && RegisterFrameState::<Register>::blocked(registers).has(hint_reg)
            && Self::is_current_node_last_use_of(this, RegisterFrameState::<Register>::get_value(registers, hint_reg))
        {
            Self::drop_register_value_at_end_register(this, hint_reg, false);
            return;
        }
        // Only search in the used-blocked list, since we don't want to assign the
        // result register to a temporary (free + blocked).
        let range =
            RegisterFrameState::<Register>::blocked(registers).sub(RegisterFrameState::<Register>::free(registers));
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::<Register>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<Register>::deref(&raw mut begin);
            if Self::is_current_node_last_use_of(this, RegisterFrameState::<Register>::get_value(registers, reg)) {
                Self::drop_register_value_at_end_register(this, reg, false);
                return;
            }
            RegListBaseIterator::<Register>::inc(&raw mut begin);
        }
        // Pick any input-blocked register based on regular heuristics.
        let reg: Register = if (*hint).is_invalid() {
            Self::pick_register_to_free::<Register>(this, RegisterFrameState::<Register>::empty(registers))
        } else {
            get_register_hint_register(hint)
        };
        Self::drop_register_value_at_end_register(this, reg, false);
    }

    pub unsafe fn ensure_free_register_at_end_xmm_register(this: *mut Self, hint: *const InstructionOperand) {
        let registers = Self::get_register_frame_state_xmm_register(this);
        // If we still have free registers, pick one of those.
        if !RegisterFrameState::<XMMRegister>::unblocked_free(registers).is_empty() {
            return;
        }
        // If the current node is a last use of an input, pick a register containing
        // the input. Prefer the hint register if available.
        let hint_reg = get_register_hint_xmm_register(hint);
        if !RegisterFrameState::<XMMRegister>::free(registers).has(hint_reg)
            && RegisterFrameState::<XMMRegister>::blocked(registers).has(hint_reg)
            && Self::is_current_node_last_use_of(
                this,
                RegisterFrameState::<XMMRegister>::get_value(registers, hint_reg),
            )
        {
            Self::drop_register_value_at_end_xmm_register(this, hint_reg, false);
            return;
        }
        // Only search in the used-blocked list, since we don't want to assign the
        // result register to a temporary (free + blocked).
        let range = RegisterFrameState::<XMMRegister>::blocked(registers)
            .sub(RegisterFrameState::<XMMRegister>::free(registers));
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::<XMMRegister>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<XMMRegister>::deref(&raw mut begin);
            if Self::is_current_node_last_use_of(this, RegisterFrameState::<XMMRegister>::get_value(registers, reg)) {
                Self::drop_register_value_at_end_xmm_register(this, reg, false);
                return;
            }
            RegListBaseIterator::<XMMRegister>::inc(&raw mut begin);
        }
        // Pick any input-blocked register based on regular heuristics.
        let reg: XMMRegister = if (*hint).is_invalid() {
            Self::pick_register_to_free::<XMMRegister>(this, RegisterFrameState::<XMMRegister>::empty(registers))
        } else {
            get_register_hint_xmm_register(hint)
        };
        Self::drop_register_value_at_end_xmm_register(this, reg, false);
    }

    pub unsafe fn allocate_register_at_end(this: *mut Self, node: *mut ValueNode) -> AllocatedOperand {
        let hint = *RegallocValueNodeInfo::hint(ValueNode::regalloc_info(node));
        if ValueNode::use_double_register(node) {
            Self::ensure_free_register_at_end_xmm_register(this, &raw const hint);
            RegisterFrameState::<XMMRegister>::allocate_register(
                &raw mut (*this).double_registers,
                node,
                &raw const hint,
            )
        } else {
            Self::ensure_free_register_at_end_register(this, &raw const hint);
            RegisterFrameState::<Register>::allocate_register(&raw mut (*this).general_registers, node, &raw const hint)
        }
    }

    pub unsafe fn force_allocate_register_frame_state_register(
        this: *mut Self,
        registers: *mut RegisterFrameState<Register>,
        reg: Register,
        node: *mut ValueNode,
    ) -> AllocatedOperand {
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                print_print_node_label(
                    print_str(
                        print_register::<Register>(
                            print_str(
                                MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                c"  forcing ".as_ptr(),
                            ),
                            reg,
                        ),
                        c" to ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c"...\n".as_ptr(),
            );
        }
        if RegisterFrameState::<Register>::free(registers).has(reg) {
            // If it's already free, remove it from the free list.
            RegisterFrameState::<Register>::remove_from_free(registers, reg);
        } else if RegisterFrameState::<Register>::get_value(registers, reg) == node {
            RegisterFrameState::<Register>::block(registers, reg);
            return AllocatedOperand::new(
                LocationKind::REGISTER,
                ValueNode::get_machine_representation(node),
                reg.base.code() as i32,
            );
        } else {
            Self::drop_register_value_register_frame_state_register(this, registers, reg, false);
        }
        RegisterFrameState::<Register>::unblock(registers, reg);
        RegisterFrameState::<Register>::set_value(registers, reg, node);
        AllocatedOperand::new(
            LocationKind::REGISTER,
            ValueNode::get_machine_representation(node),
            reg.base.code() as i32,
        )
    }

    pub unsafe fn force_allocate_register_frame_state_xmm_register(
        this: *mut Self,
        registers: *mut RegisterFrameState<XMMRegister>,
        reg: XMMRegister,
        node: *mut ValueNode,
    ) -> AllocatedOperand {
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                print_print_node_label(
                    print_str(
                        print_register::<XMMRegister>(
                            print_str(
                                MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                                c"  forcing ".as_ptr(),
                            ),
                            reg,
                        ),
                        c" to ".as_ptr(),
                    ),
                    &PrintNodeLabel::new(&raw const (*node).base.base),
                ),
                c"...\n".as_ptr(),
            );
        }
        if RegisterFrameState::<XMMRegister>::free(registers).has(reg) {
            // If it's already free, remove it from the free list.
            RegisterFrameState::<XMMRegister>::remove_from_free(registers, reg);
        } else if RegisterFrameState::<XMMRegister>::get_value(registers, reg) == node {
            RegisterFrameState::<XMMRegister>::block(registers, reg);
            return AllocatedOperand::new(
                LocationKind::REGISTER,
                ValueNode::get_machine_representation(node),
                reg.base.code() as i32,
            );
        } else {
            Self::drop_register_value_register_frame_state_xmm_register(this, registers, reg, false);
        }
        RegisterFrameState::<XMMRegister>::unblock(registers, reg);
        RegisterFrameState::<XMMRegister>::set_value(registers, reg, node);
        AllocatedOperand::new(
            LocationKind::REGISTER,
            ValueNode::get_machine_representation(node),
            reg.base.code() as i32,
        )
    }

    pub unsafe fn force_allocate(this: *mut Self, reg: Register, node: *mut ValueNode) -> AllocatedOperand {
        Self::force_allocate_register_frame_state_register(this, &raw mut (*this).general_registers, reg, node)
    }

    pub unsafe fn force_allocate_xmm_register(
        this: *mut Self,
        reg: XMMRegister,
        node: *mut ValueNode,
    ) -> AllocatedOperand {
        Self::force_allocate_register_frame_state_xmm_register(this, &raw mut (*this).double_registers, reg, node)
    }

    pub unsafe fn force_allocate_const_input(
        this: *mut Self,
        input: ConstInput,
        node: *mut ValueNode,
    ) -> AllocatedOperand {
        if ValueLocation::is_double_register(input.location() as *const ValueLocation) {
            let reg = ValueLocation::assigned_double_register(input.location() as *const ValueLocation);
            Self::drop_register_value_at_end_xmm_register(this, reg, false);
            Self::force_allocate_xmm_register(this, reg, node)
        } else {
            let reg = ValueLocation::assigned_general_register(input.location() as *const ValueLocation);
            Self::drop_register_value_at_end_register(this, reg, false);
            Self::force_allocate(this, reg, node)
        }
    }
}

pub trait OperandForNodeRegister<RegisterT>: Sized {
    unsafe fn operand_for_node_register(node: *mut ValueNode, reg: RegisterT) -> AllocatedOperand;
}

pub unsafe fn operand_for_node_register_register(node: *mut ValueNode, reg: Register) -> AllocatedOperand {
    AllocatedOperand::new(LocationKind::REGISTER, ValueNode::get_machine_representation(node), reg.base.code() as i32)
}

pub unsafe fn operand_for_node_register_xmm_register(node: *mut ValueNode, reg: XMMRegister) -> AllocatedOperand {
    AllocatedOperand::new(LocationKind::REGISTER, ValueNode::get_machine_representation(node), reg.base.code() as i32)
}

impl OperandForNodeRegister<Register> for *mut ValueNode {
    #[inline(always)]
    unsafe fn operand_for_node_register(node: Self, reg: Register) -> AllocatedOperand {
        operand_for_node_register_register(node, reg)
    }
}

impl OperandForNodeRegister<XMMRegister> for *mut ValueNode {
    #[inline(always)]
    unsafe fn operand_for_node_register(node: Self, reg: XMMRegister) -> AllocatedOperand {
        operand_for_node_register_xmm_register(node, reg)
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn assign_fixed_temporaries_register_frame_state_register(
        this: *mut Self,
        registers: *mut RegisterFrameState<Register>,
        node: *mut NodeBase,
    ) {
        let fixed_temporaries = *RegallocNodeInfo::temporaries_register(NodeBase::regalloc_info(node));
        // Make sure that any initially set temporaries are definitely free.
        let mut begin = fixed_temporaries.begin();
        let end = fixed_temporaries.end();
        while RegListBaseIterator::<Register>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<Register>::deref(&raw mut begin);
            if !RegisterFrameState::<Register>::free(registers).has(reg) {
                Self::drop_register_value_register_frame_state_register(this, registers, reg, false);
                RegisterFrameState::<Register>::add_to_free(registers, reg);
            }
            RegisterFrameState::<Register>::block(registers, reg);
            RegListBaseIterator::<Register>::inc(&raw mut begin);
        }
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() && !fixed_temporaries.is_empty() {
            print_str(
                reglist_base::print_register::<Register>(
                    print_str(
                        MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                        c"Fixed Temporaries: ".as_ptr(),
                    ),
                    fixed_temporaries,
                ),
                c"\n".as_ptr(),
            );
        }
        // After allocating the specific/fixed temporary registers, we empty the node
        // set, so that it is used to allocate only the arbitrary/available temporary
        // register that is going to be inserted in the scratch scope.
        *RegallocNodeInfo::temporaries_register(NodeBase::regalloc_info(node)) = RegListBase::<Register>::new();
    }

    pub unsafe fn assign_fixed_temporaries_register_frame_state_xmm_register(
        this: *mut Self,
        registers: *mut RegisterFrameState<XMMRegister>,
        node: *mut NodeBase,
    ) {
        let fixed_temporaries = *RegallocNodeInfo::temporaries_xmm_register(NodeBase::regalloc_info(node));
        // Make sure that any initially set temporaries are definitely free.
        let mut begin = fixed_temporaries.begin();
        let end = fixed_temporaries.end();
        while RegListBaseIterator::<XMMRegister>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<XMMRegister>::deref(&raw mut begin);
            if !RegisterFrameState::<XMMRegister>::free(registers).has(reg) {
                Self::drop_register_value_register_frame_state_xmm_register(this, registers, reg, false);
                RegisterFrameState::<XMMRegister>::add_to_free(registers, reg);
            }
            RegisterFrameState::<XMMRegister>::block(registers, reg);
            RegListBaseIterator::<XMMRegister>::inc(&raw mut begin);
        }
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() && !fixed_temporaries.is_empty() {
            print_str(
                reglist_base::print_register::<XMMRegister>(
                    print_str(
                        MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                        c"Fixed Double Temporaries: ".as_ptr(),
                    ),
                    fixed_temporaries,
                ),
                c"\n".as_ptr(),
            );
        }
        // After allocating the specific/fixed temporary registers, we empty the node
        // set, so that it is used to allocate only the arbitrary/available temporary
        // register that is going to be inserted in the scratch scope.
        *RegallocNodeInfo::temporaries_xmm_register(NodeBase::regalloc_info(node)) = RegListBase::<XMMRegister>::new();
    }

    pub unsafe fn assign_fixed_temporaries(this: *mut Self, node: *mut NodeBase) {
        Self::assign_fixed_temporaries_register_frame_state_register(this, &raw mut (*this).general_registers, node);
        Self::assign_fixed_temporaries_register_frame_state_xmm_register(this, &raw mut (*this).double_registers, node);
    }
}

pub unsafe fn get_reserved_registers<RegisterT: Copy, const N: u32>(node_base: *mut NodeBase) -> RegListBase<RegisterT>
where
    RegListBase<RegisterT>: Set<RegisterT>,
    *const InstructionOperand: GetRegisterHint<RegisterT>,
    RegisterT: register_x64::New,
{
    if !NodeBase::is_value_node(node_base) {
        return RegListBase::new();
    }
    let node = NodeBase::cast::<ValueNode>(node_base);
    let operand =
        UnallocatedOperand::cast_instruction_operand(ValueLocation::operand_mut(Node::result(node as *mut Node)));
    let mut reserved = RegListBase::<RegisterT>::from_initializer_list(initializer_list::<RegisterT> {
        __begin: &[RegallocValueNodeInfo::get_register_hint::<RegisterT>(ValueNode::regalloc_info(node))]
            as *const [RegisterT; 1] as *const RegisterT,
        __size: 1,
    });
    if matches!(operand.basic_policy(), BasicPolicy::FIXED_SLOT) {
        return reserved;
    }
    if operand.extended_policy() as u32 == N {
        <RegListBase<RegisterT> as Set<RegisterT>>::set(
            &raw mut reserved,
            RegisterBase::<RegisterT>::from_code(operand.fixed_register_index() as i8),
        );
    }
    reserved
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn assign_arbitrary_temporaries_register_frame_state_register(
        this: *mut Self,
        registers: *mut RegisterFrameState<Register>,
        node: *mut NodeBase,
    ) {
        let num_temporaries_needed =
            NodeBase::num_temporaries_needed::<48, 2, { BitFieldU8_48_2::MASK_U8 }, { BIT_FIELD_SHIFT_48 }>(node)
                as i32;
        if num_temporaries_needed == 0 {
            return;
        }
        let mut temporaries = *RegallocNodeInfo::temporaries_register(NodeBase::regalloc_info(node));
        let mut remaining_temporaries_needed = num_temporaries_needed;
        // If the node is a ValueNode with a fixed result register, we should not
        // assign a temporary to the result register, nor its hint.
        let reserved = get_reserved_registers::<Register, { ExtendedPolicy::FIXED_REGISTER as u32 }>(node);
        let range = RegisterFrameState::<Register>::unblocked_free(registers).sub(reserved);
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::<Register>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<Register>::deref(&raw mut begin);
            RegisterFrameState::<Register>::block(registers, reg);
            RegListBase::<Register>::set(&raw mut temporaries, reg);
            remaining_temporaries_needed = remaining_temporaries_needed.wrapping_sub(1);
            if remaining_temporaries_needed == 0 {
                break;
            }
            RegListBaseIterator::<Register>::inc(&raw mut begin);
        }
        // Free extra registers if necessary.
        for _ in 0..remaining_temporaries_needed {
            let reg = Self::free_unblocked_register::<Register>(this, reserved);
            RegisterFrameState::<Register>::block(registers, reg);
            RegListBase::<Register>::set(&raw mut temporaries, reg);
        }
        *RegallocNodeInfo::temporaries_register(NodeBase::regalloc_info(node)) = temporaries;
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                reglist_base::print_register::<Register>(
                    print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"Temporaries: ".as_ptr()),
                    temporaries,
                ),
                c"\n".as_ptr(),
            );
        }
    }

    pub unsafe fn assign_arbitrary_temporaries_register_frame_state_xmm_register(
        this: *mut Self,
        registers: *mut RegisterFrameState<XMMRegister>,
        node: *mut NodeBase,
    ) {
        let num_temporaries_needed =
            NodeBase::num_temporaries_needed::<50, 1, { BitFieldU8_50::MASK_U8 }, { BIT_FIELD_SHIFT_50 }>(node) as i32;
        if num_temporaries_needed == 0 {
            return;
        }
        let mut temporaries = *RegallocNodeInfo::temporaries_xmm_register(NodeBase::regalloc_info(node));
        let mut remaining_temporaries_needed = num_temporaries_needed;
        // If the node is a ValueNode with a fixed result register, we should not
        // assign a temporary to the result register, nor its hint.
        let reserved = get_reserved_registers::<XMMRegister, { ExtendedPolicy::FIXED_FP_REGISTER as u32 }>(node);
        let range = RegisterFrameState::<XMMRegister>::unblocked_free(registers).sub(reserved);
        let mut begin = range.begin();
        let end = range.end();
        while RegListBaseIterator::<XMMRegister>::ne(&raw mut begin, end) {
            let reg = RegListBaseIterator::<XMMRegister>::deref(&raw mut begin);
            RegisterFrameState::<XMMRegister>::block(registers, reg);
            RegListBase::<XMMRegister>::set(&raw mut temporaries, reg);
            remaining_temporaries_needed = remaining_temporaries_needed.wrapping_sub(1);
            if remaining_temporaries_needed == 0 {
                break;
            }
            RegListBaseIterator::<XMMRegister>::inc(&raw mut begin);
        }
        // Free extra registers if necessary.
        for _ in 0..remaining_temporaries_needed {
            let reg = Self::free_unblocked_register::<XMMRegister>(this, reserved);
            RegisterFrameState::<XMMRegister>::block(registers, reg);
            RegListBase::<XMMRegister>::set(&raw mut temporaries, reg);
        }
        *RegallocNodeInfo::temporaries_xmm_register(NodeBase::regalloc_info(node)) = temporaries;
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(
                reglist_base::print_register::<XMMRegister>(
                    print_str(
                        MaglevPrintingVisitor::os((*this).printing_visitor.arrow()),
                        c"Double Temporaries: ".as_ptr(),
                    ),
                    temporaries,
                ),
                c"\n".as_ptr(),
            );
        }
    }

    pub unsafe fn assign_arbitrary_temporaries(this: *mut Self, node: *mut NodeBase) {
        Self::assign_arbitrary_temporaries_register_frame_state_register(
            this,
            &raw mut (*this).general_registers,
            node,
        );
        Self::assign_arbitrary_temporaries_register_frame_state_xmm_register(
            this,
            &raw mut (*this).double_registers,
            node,
        );
    }

    pub unsafe fn for_each_merge_point_register_state_initialize_register_values_closure(
        this: *mut Self,
        merge_point_state: *mut MergePointRegisterState,
        f: *mut InitializeRegisterValuesClosure,
    ) {
        MergePointRegisterState::for_each_general_register_2::<
            StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure<*mut InitializeRegisterValuesClosure>,
        >(
            merge_point_state,
            &mut StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure::<
                *mut InitializeRegisterValuesClosure,
            > {
                f,
                this_: this,
            },
        );
        MergePointRegisterState::for_each_double_register_2::<
            StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure_2<
                *mut InitializeRegisterValuesClosure,
            >,
        >(
            merge_point_state,
            &mut StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure_2::<
                *mut InitializeRegisterValuesClosure,
            > {
                f,
                this_: this,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure<Function> {
    pub f: Function,
    pub this_: *mut StraightForwardRegisterAllocator,
}

impl<T: Copy> StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure<*mut T> {
    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self, reg: Register, state: U)
    where
        T: Call<Register, U, RegisterFrameState<Register>>,
    {
        <T as Call<Register, U, RegisterFrameState<Register>>>::call(
            (*this).f,
            &raw mut (*(*this).this_).general_registers,
            reg,
            state,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure_2<Function> {
    pub f: Function,
    pub this_: *mut StraightForwardRegisterAllocator,
}

impl<T: Copy> StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure_2<*mut T> {
    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self, reg: XMMRegister, state: U)
    where
        T: Call<XMMRegister, U, RegisterFrameState<XMMRegister>>,
    {
        <T as Call<XMMRegister, U, RegisterFrameState<XMMRegister>>>::call(
            (*this).f,
            &raw mut (*(*this).this_).double_registers,
            reg,
            state,
        );
    }
}

impl<U: Copy, T: Copy> maglev_basic_block::Call_2<U>
    for StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure<*mut T>
where
    T: Call<Register, U, RegisterFrameState<Register>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, reg: Register, state: U) {
        StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure::<*mut T>::call::<U>(this, reg, state)
    }
}

impl<U: Copy, T: Copy> Call_3<U> for StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure_2<*mut T>
where
    T: Call<XMMRegister, U, RegisterFrameState<XMMRegister>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, reg: XMMRegister, state: U) {
        StraightForwardRegisterAllocatorForEachMergePointRegisterStateClosure_2::<*mut T>::call::<U>(this, reg, state)
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn clear_register_values(this: *mut Self) {
        let clear_register_state = ClearRegisterValuesClosure { _empty: 0 };
        ClearRegisterValuesClosure::call::<Register>(
            &raw const clear_register_state,
            &raw mut (*this).general_registers,
        );
        ClearRegisterValuesClosure::call::<XMMRegister>(
            &raw const clear_register_state,
            &raw mut (*this).double_registers,
        );
        // All registers should be free by now.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearRegisterValuesClosure {
    pub _empty: u8,
}

impl ClearRegisterValuesClosure {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, registers: *mut RegisterFrameState<T>)
    where
        RegisterFrameState<T>: Used<T> + GetValue<T>,
        T: register_x64::New,
        RegallocValueNodeInfo: ClearRegisters<T>,
    {
        while !<RegisterFrameState<T> as Used<T>>::used(registers).is_empty() {
            let reg = <RegisterFrameState<T> as Used<T>>::used(registers).first();
            let node = <RegisterFrameState<T> as GetValue<T>>::get_value(registers, reg);
            RegisterFrameState::<T>::free_registers_used_by(registers, node);
        }
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn initialize_register_values(this: *mut Self, target_state: *mut MergePointRegisterState) {
        // First clear the register state.
        Self::clear_register_values(this);
        // Then fill it in with target information.
        let mut fill = InitializeRegisterValuesClosure { _empty: 0 };
        Self::for_each_merge_point_register_state_initialize_register_values_closure(this, target_state, &raw mut fill);
        // SetValue will have blocked registers, unblock them.
        RegisterFrameState::<Register>::clear_blocked(&raw mut (*this).general_registers);
        RegisterFrameState::<XMMRegister>::clear_blocked(&raw mut (*this).double_registers);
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
        this: *const Self,
        registers: *mut RegisterFrameState<reg_auto>,
        reg: reg_auto,
        state: PointerWithPayloadVoidRegisterStateFlags,
    ) where
        RegListBase<reg_auto>: Clear<reg_auto>,
        RegisterFrameState<reg_auto>: SetValue<reg_auto>,
    {
        let mut node = std::ptr::null_mut::<ValueNode>();
        let mut merge = std::ptr::null_mut::<RegisterMerge>();
        load_merge_state_value_node(state, &raw mut node, &raw mut merge);
        if !node.is_null() {
            RegisterFrameState::<reg_auto>::remove_from_free(registers, reg);
            <RegisterFrameState<reg_auto> as SetValue<reg_auto>>::set_value(registers, reg, node);
        }
    }
}

pub trait Call<reg_auto, T, registers_auto>: Sized {
    unsafe fn call(this: *const Self, registers: *mut registers_auto, reg: reg_auto, state: T);
}

impl<reg_auto: Copy> Call<reg_auto, PointerWithPayloadVoidRegisterStateFlags, RegisterFrameState<reg_auto>>
    for InitializeRegisterValuesClosure
where
    RegListBase<reg_auto>: Clear<reg_auto>,
    RegisterFrameState<reg_auto>: SetValue<reg_auto>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        registers: *mut RegisterFrameState<reg_auto>,
        reg: reg_auto,
        state: PointerWithPayloadVoidRegisterStateFlags,
    ) {
        InitializeRegisterValuesClosure::call::<reg_auto>(this, registers, reg, state)
    }
}

impl StraightForwardRegisterAllocator {
    /// If a node needs a register before the first call and after the last call of
    /// the loop, initialize the merge state with a register for this node to avoid
    /// an unnecessary spill + reload on every iteration.
    pub unsafe fn hoist_loop_reloads_register(
        this: *mut Self,
        target: *mut BasicBlock,
        registers: *mut RegisterFrameState<Register>,
    ) {
        let info = RawHashSetRegallocLoopInfo::find::<
            u32,
            map_slot_type<u32, RegallocLoopInfo>,
            pair<u32, RegallocLoopInfo>,
            FlatHashMapPolicyBase,
            Hash<u32>,
        >(&raw mut (*(*this).regalloc_info).loop_info.base.base, &BasicBlock::id(target));
        if eq_4::<FlatHashMapPolicy<u32, RegallocLoopInfo>, map_slot_type<u32, RegallocLoopInfo>>(
            &raw const info,
            &RawHashSetRegallocLoopInfo::end::<map_slot_type<u32, RegallocLoopInfo>>(
                &raw mut (*(*this).regalloc_info).loop_info.base.base,
            ),
        ) {
            return;
        }
        let range = &raw mut (*RawHashSetIteratorU32FlatHashMapPolicyRegallocLoopInfo::arrow(&raw const info))
            .second
            .reload_hints;
        for node in rt::values(ZoneList::<*mut ValueNode>::begin(range), ZoneList::<*mut ValueNode>::end(range)) {
            let node_info = ValueNode::regalloc_info(node);
            if RegisterFrameState::<Register>::free(registers).is_empty() {
                break;
            }
            if RegallocValueNodeInfo::has_register(node_info) {
                continue;
            }
            // The value is in a liveness hole, don't try to reload it.
            if !RegallocValueNodeInfo::is_loadable(node_info) {
                continue;
            }
            if ValueNode::use_double_register(node) || (!ValueNode::use_double_register(node) && false) {
                continue;
            }
            let mut target_reg = RegallocValueNodeInfo::get_register_hint::<Register>(node_info);
            if !RegisterFrameState::<Register>::free(registers).has(target_reg) {
                target_reg = RegisterFrameState::<Register>::free(registers).first();
            }
            let target_operand = AllocatedOperand::new(
                LocationKind::REGISTER,
                ValueNode::get_machine_representation(node),
                target_reg.base.code() as i32,
            );
            RegisterFrameState::<Register>::remove_from_free(registers, target_reg);
            RegisterFrameState::<Register>::set_value_without_blocking(registers, target_reg, node);
            Self::add_move_before_current_node(
                this,
                node,
                RegallocValueNodeInfo::loadable_slot(node_info),
                target_operand,
            );
        }
    }

    pub unsafe fn hoist_loop_reloads_xmm_register(
        this: *mut Self,
        target: *mut BasicBlock,
        registers: *mut RegisterFrameState<XMMRegister>,
    ) {
        let info = RawHashSetRegallocLoopInfo::find::<
            u32,
            map_slot_type<u32, RegallocLoopInfo>,
            pair<u32, RegallocLoopInfo>,
            FlatHashMapPolicyBase,
            Hash<u32>,
        >(&raw mut (*(*this).regalloc_info).loop_info.base.base, &BasicBlock::id(target));
        if eq_4::<FlatHashMapPolicy<u32, RegallocLoopInfo>, map_slot_type<u32, RegallocLoopInfo>>(
            &raw const info,
            &RawHashSetRegallocLoopInfo::end::<map_slot_type<u32, RegallocLoopInfo>>(
                &raw mut (*(*this).regalloc_info).loop_info.base.base,
            ),
        ) {
            return;
        }
        let range = &raw mut (*RawHashSetIteratorU32FlatHashMapPolicyRegallocLoopInfo::arrow(&raw const info))
            .second
            .reload_hints;
        for node in rt::values(ZoneList::<*mut ValueNode>::begin(range), ZoneList::<*mut ValueNode>::end(range)) {
            let node_info = ValueNode::regalloc_info(node);
            if RegisterFrameState::<XMMRegister>::free(registers).is_empty() {
                break;
            }
            if RegallocValueNodeInfo::has_register(node_info) {
                continue;
            }
            // The value is in a liveness hole, don't try to reload it.
            if !RegallocValueNodeInfo::is_loadable(node_info) {
                continue;
            }
            if !ValueNode::use_double_register(node) {
                continue;
            }
            let mut target_reg = RegallocValueNodeInfo::get_register_hint::<XMMRegister>(node_info);
            if !RegisterFrameState::<XMMRegister>::free(registers).has(target_reg) {
                target_reg = RegisterFrameState::<XMMRegister>::free(registers).first();
            }
            let target_operand = AllocatedOperand::new(
                LocationKind::REGISTER,
                ValueNode::get_machine_representation(node),
                target_reg.base.code() as i32,
            );
            RegisterFrameState::<XMMRegister>::remove_from_free(registers, target_reg);
            RegisterFrameState::<XMMRegister>::set_value_without_blocking(registers, target_reg, node);
            Self::add_move_before_current_node(
                this,
                node,
                RegallocValueNodeInfo::loadable_slot(node_info),
                target_operand,
            );
        }
    }

    /// Same as above with spills: if the node does not need a register before the
    /// first call and after the last call of the loop, keep it spilled in the merge
    /// state to avoid an unnecessary reload + spill on every iteration.
    pub unsafe fn hoist_loop_spills(this: *mut Self, target: *mut BasicBlock) {
        let info = RawHashSetRegallocLoopInfo::find::<
            u32,
            map_slot_type<u32, RegallocLoopInfo>,
            pair<u32, RegallocLoopInfo>,
            FlatHashMapPolicyBase,
            Hash<u32>,
        >(&raw mut (*(*this).regalloc_info).loop_info.base.base, &BasicBlock::id(target));
        if eq_4::<FlatHashMapPolicy<u32, RegallocLoopInfo>, map_slot_type<u32, RegallocLoopInfo>>(
            &raw const info,
            &RawHashSetRegallocLoopInfo::end::<map_slot_type<u32, RegallocLoopInfo>>(
                &raw mut (*(*this).regalloc_info).loop_info.base.base,
            ),
        ) {
            return;
        }
        let range = &raw mut (*RawHashSetIteratorU32FlatHashMapPolicyRegallocLoopInfo::arrow(&raw const info))
            .second
            .spill_hints;
        for node in rt::values(ZoneList::<*mut ValueNode>::begin(range), ZoneList::<*mut ValueNode>::end(range)) {
            let node_info = ValueNode::regalloc_info(node);
            if !RegallocValueNodeInfo::has_register(node_info) {
                continue;
            }
            // Do not move to a different register, the goal is to keep the value
            // spilled on the back-edge.
            let force_spill = true;
            if ValueNode::use_double_register(node) {
                let range_2 = RegallocValueNodeInfo::result_registers_xmm_register(node_info);
                let mut begin = range_2.begin();
                let end = range_2.end();
                while RegListBaseIterator::<XMMRegister>::ne(&raw mut begin, end) {
                    let reg = RegListBaseIterator::<XMMRegister>::deref(&raw mut begin);
                    Self::drop_register_value_at_end_xmm_register(this, reg, force_spill);
                    RegListBaseIterator::<XMMRegister>::inc(&raw mut begin);
                }
            } else {
                let range_2 = RegallocValueNodeInfo::result_registers_register(node_info);
                let mut begin = range_2.begin();
                let end = range_2.end();
                while RegListBaseIterator::<Register>::ne(&raw mut begin, end) {
                    let reg = RegListBaseIterator::<Register>::deref(&raw mut begin);
                    Self::drop_register_value_at_end_register(this, reg, force_spill);
                    RegListBaseIterator::<Register>::inc(&raw mut begin);
                }
            }
        }
    }

    pub unsafe fn initialize_branch_target_register_values(
        this: *mut Self,
        mut source: *mut ControlNode,
        mut target: *mut BasicBlock,
    ) {
        let target_state =
            Zone::make_2::<MergePointRegisterState>(MaglevCompilationInfo::zone((*this).compilation_info));
        let mut init = InitializeBranchTargetRegisterValuesClosure { source: &raw mut source, target: &raw mut target };
        Self::hoist_loop_reloads_register(this, target, &raw mut (*this).general_registers);
        Self::hoist_loop_reloads_xmm_register(this, target, &raw mut (*this).double_registers);
        Self::hoist_loop_spills(this, target);
        Self::for_each_merge_point_register_state::<InitializeBranchTargetRegisterValuesClosure>(
            this,
            target_state,
            &raw mut init,
        );
        MergePointInterpreterFrameState::set_register_state(BasicBlock::state(target), target_state);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeBranchTargetRegisterValuesClosure {
    pub source: *mut *mut ControlNode,
    pub target: *mut *mut BasicBlock,
}

impl InitializeBranchTargetRegisterValuesClosure {
    #[inline]
    pub unsafe fn call_register(
        this: *const Self,
        registers: *mut RegisterFrameState<Register>,
        reg: Register,
        state: *mut PointerWithPayloadVoidRegisterStateFlags,
    ) {
        let mut node: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !RegisterFrameState::<Register>::free(registers).has(reg) {
            node = RegisterFrameState::<Register>::get_value(registers, reg);
            if !is_live_at_target(node, *(*this).source, *(*this).target) {
                node = std::ptr::null_mut::<ValueNode>();
            }
        }
        *state = PointerWithPayloadVoidRegisterStateFlags::with_pointer_and_payload::<*mut rt::c_void>(
            node as *mut rt::c_void,
            INITIALIZED_NODE,
        );
    }

    #[inline]
    pub unsafe fn call_xmm_register(
        this: *const Self,
        registers: *mut RegisterFrameState<XMMRegister>,
        reg: XMMRegister,
        state: *mut PointerWithPayloadVoidRegisterStateFlags,
    ) {
        let mut node: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !RegisterFrameState::<XMMRegister>::free(registers).has(reg) {
            node = RegisterFrameState::<XMMRegister>::get_value(registers, reg);
            if !is_live_at_target(node, *(*this).source, *(*this).target) {
                node = std::ptr::null_mut::<ValueNode>();
            }
        }
        *state = PointerWithPayloadVoidRegisterStateFlags::with_pointer_and_payload::<*mut rt::c_void>(
            node as *mut rt::c_void,
            INITIALIZED_NODE,
        );
    }
}

impl Call<Register, *mut PointerWithPayloadVoidRegisterStateFlags, RegisterFrameState<Register>>
    for InitializeBranchTargetRegisterValuesClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        registers: *mut RegisterFrameState<Register>,
        reg: Register,
        state: *mut PointerWithPayloadVoidRegisterStateFlags,
    ) {
        InitializeBranchTargetRegisterValuesClosure::call_register(this, registers, reg, state)
    }
}

impl Call<XMMRegister, *mut PointerWithPayloadVoidRegisterStateFlags, RegisterFrameState<XMMRegister>>
    for InitializeBranchTargetRegisterValuesClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        registers: *mut RegisterFrameState<XMMRegister>,
        reg: XMMRegister,
        state: *mut PointerWithPayloadVoidRegisterStateFlags,
    ) {
        InitializeBranchTargetRegisterValuesClosure::call_xmm_register(this, registers, reg, state)
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn initialize_empty_block_register_values(
        this: *mut Self,
        mut source: *mut ControlNode,
        mut target: *mut BasicBlock,
    ) {
        let register_state =
            Zone::make_2::<MergePointRegisterState>(MaglevCompilationInfo::zone((*this).compilation_info));
        let mut init = InitializeEmptyBlockRegisterValuesClosure { source: &raw mut source, target: &raw mut target };
        Self::for_each_merge_point_register_state::<InitializeEmptyBlockRegisterValuesClosure>(
            this,
            register_state,
            &raw mut init,
        );
        BasicBlock::set_edge_split_block_register_state(target, register_state);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeEmptyBlockRegisterValuesClosure {
    pub source: *mut *mut ControlNode,
    pub target: *mut *mut BasicBlock,
}

impl InitializeEmptyBlockRegisterValuesClosure {
    #[inline]
    pub unsafe fn call_register(
        this: *const Self,
        registers: *mut RegisterFrameState<Register>,
        reg: Register,
        state: *mut PointerWithPayloadVoidRegisterStateFlags,
    ) {
        let mut node: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !RegisterFrameState::<Register>::free(registers).has(reg) {
            node = RegisterFrameState::<Register>::get_value(registers, reg);
            if !is_live_at_target(node, *(*this).source, *(*this).target) {
                node = std::ptr::null_mut::<ValueNode>();
            }
        }
        *state = PointerWithPayloadVoidRegisterStateFlags::with_pointer_and_payload::<*mut rt::c_void>(
            node as *mut rt::c_void,
            INITIALIZED_NODE,
        );
    }

    #[inline]
    pub unsafe fn call_xmm_register(
        this: *const Self,
        registers: *mut RegisterFrameState<XMMRegister>,
        reg: XMMRegister,
        state: *mut PointerWithPayloadVoidRegisterStateFlags,
    ) {
        let mut node: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !RegisterFrameState::<XMMRegister>::free(registers).has(reg) {
            node = RegisterFrameState::<XMMRegister>::get_value(registers, reg);
            if !is_live_at_target(node, *(*this).source, *(*this).target) {
                node = std::ptr::null_mut::<ValueNode>();
            }
        }
        *state = PointerWithPayloadVoidRegisterStateFlags::with_pointer_and_payload::<*mut rt::c_void>(
            node as *mut rt::c_void,
            INITIALIZED_NODE,
        );
    }
}

impl Call<Register, *mut PointerWithPayloadVoidRegisterStateFlags, RegisterFrameState<Register>>
    for InitializeEmptyBlockRegisterValuesClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        registers: *mut RegisterFrameState<Register>,
        reg: Register,
        state: *mut PointerWithPayloadVoidRegisterStateFlags,
    ) {
        InitializeEmptyBlockRegisterValuesClosure::call_register(this, registers, reg, state)
    }
}

impl Call<XMMRegister, *mut PointerWithPayloadVoidRegisterStateFlags, RegisterFrameState<XMMRegister>>
    for InitializeEmptyBlockRegisterValuesClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        registers: *mut RegisterFrameState<XMMRegister>,
        reg: XMMRegister,
        state: *mut PointerWithPayloadVoidRegisterStateFlags,
    ) {
        InitializeEmptyBlockRegisterValuesClosure::call_xmm_register(this, registers, reg, state)
    }
}

impl StraightForwardRegisterAllocator {
    pub unsafe fn merge_register_values(
        this: *mut Self,
        mut control: *mut ControlNode,
        mut target: *mut BasicBlock,
        mut predecessor_id: i32,
    ) {
        if BasicBlock::is_edge_split_block(target) {
            Self::initialize_empty_block_register_values(this, control, target);
            return;
        }
        if !MergePointInterpreterFrameState::has_register_state(BasicBlock::state(target)) {
            // This is the first block we're merging, initialize the values.
            Self::initialize_branch_target_register_values(this, control, target);
            return;
        }
        let target_state = MergePointInterpreterFrameState::register_state(BasicBlock::state(target));
        if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
            print_str(MaglevPrintingVisitor::os((*this).printing_visitor.arrow()), c"Merging registers...\n".as_ptr());
        }
        let mut predecessor_count =
            MergePointInterpreterFrameState::predecessor_count(BasicBlock::state(target)) as i32;
        let mut merge = MergeRegisterValuesClosure {
            control: &raw mut control,
            target: &raw mut target,
            this_: this,
            predecessor_id: &raw mut predecessor_id,
            predecessor_count: &raw mut predecessor_count,
        };
        Self::for_each_merge_point_register_state::<MergeRegisterValuesClosure>(this, target_state, &raw mut merge);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeRegisterValuesClosure {
    pub control: *mut *mut ControlNode,
    pub target: *mut *mut BasicBlock,
    pub this_: *mut StraightForwardRegisterAllocator,
    pub predecessor_id: *mut i32,
    pub predecessor_count: *mut i32,
}

impl MergeRegisterValuesClosure {
    #[inline]
    pub unsafe fn call_register(
        this: *const Self,
        registers: *mut RegisterFrameState<Register>,
        reg: Register,
        state: *mut PointerWithPayloadVoidRegisterStateFlags,
    ) {
        let mut node = std::ptr::null_mut::<ValueNode>();
        let mut merge = std::ptr::null_mut::<RegisterMerge>();
        load_merge_state_value_node(*state, &raw mut node, &raw mut merge);
        // This isn't quite the right machine representation for Int32 nodes, but
        // those are stored in the same registers as Tagged nodes so in this case it
        // doesn't matter.
        let mach_repr = MachineRepresentation::Tagged;
        let register_info = AllocatedOperand::new(LocationKind::REGISTER, mach_repr, reg.base.code() as i32);
        let mut incoming: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !RegisterFrameState::<Register>::free(registers).has(reg) {
            incoming = RegisterFrameState::<Register>::get_value(registers, reg);
            if !is_live_at_target(incoming, *(*this).control, *(*this).target) {
                if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                    print_str(
                        print_print_node_label(
                            print_str(
                                print_register::<Register>(
                                    print_str(
                                        MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                        c"  ".as_ptr(),
                                    ),
                                    reg,
                                ),
                                c" - incoming node ".as_ptr(),
                            ),
                            &PrintNodeLabel::new(&raw const (*incoming).base.base),
                        ),
                        c" dead at target\n".as_ptr(),
                    );
                }
                incoming = std::ptr::null_mut::<ValueNode>();
            }
        }
        if incoming == node {
            // We're using the same register as the target already has. If registers
            // are merged, add input information.
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                if !node.is_null() {
                    print_str(
                        print_print_node_label(
                            print_str(
                                print_register::<Register>(
                                    print_str(
                                        MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                        c"  ".as_ptr(),
                                    ),
                                    reg,
                                ),
                                c" - incoming node same as node: ".as_ptr(),
                            ),
                            &PrintNodeLabel::new(&raw const (*node).base.base),
                        ),
                        c"\n".as_ptr(),
                    );
                }
            }
            if !merge.is_null() {
                *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) = register_info.base.base;
            }
            return;
        }
        if node.is_null() {
            // Don't load new nodes at loop headers.
            if NodeBase::is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(*(*this).control as *const NodeBase) {
                return;
            }
        } else if !RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(node))
            && !RegallocValueNodeInfo::has_register(ValueNode::regalloc_info(node))
        {
            // If we have a node already, but can't load it here, we must be in a
            // liveness hole for it, so nuke the merge state.
            // This can only happen for conversion nodes, as they can split and take
            // over the liveness of the node they are converting.
            // TODO(v8:7700): Overeager DCHECK.
            // DCHECK(node->is_conversion());
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_print_node_label(
                        print_str(
                            print_register::<Register>(
                                print_str(
                                    MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                    c"  ".as_ptr(),
                                ),
                                reg,
                            ),
                            c" - can't load ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c", dropping the merge\n".as_ptr(),
                );
            }
            // We always need to be able to restore values on JumpLoop since the value
            // is definitely live at the loop header.
            check!(
                !NodeBase::is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(*(*this).control as *const NodeBase),
                c"!control->Is<JumpLoop>()"
            );
            *state = PointerWithPayloadVoidRegisterStateFlags::with_pointer_and_payload::<*mut rt::c_void>(
                std::ptr::null_mut::<rt::c_void>(),
                INITIALIZED_NODE,
            );
            return;
        }
        if !merge.is_null() {
            // The register is already occupied with a different node. Figure out
            // where that node is allocated on the incoming branch.
            *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) =
                RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node));
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_register::<Register>(
                                        print_str(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                            c"  ".as_ptr(),
                                        ),
                                        reg,
                                    ),
                                    c" - merge: loading ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*node).base.base),
                            ),
                            c" from ".as_ptr(),
                        ),
                        &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node)),
                    ),
                    c" \n".as_ptr(),
                );
            }
            if !incoming.is_null() {
                // If {incoming} isn't loadable or available in a register, then we are
                // in a liveness hole, and none of its uses should be reachable from
                // {target} (for simplicity/speed, we only check the first and last use
                // though).
            }
            return;
        }
        if node.is_null() && !RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(incoming)) {
            // If the register is unallocated at the merge point, and the incoming
            // value isn't spilled, that means we must have seen it already in a
            // different register.
            // This maybe not be true for conversion nodes, as they can split and take
            // over the liveness of the node they are converting.
            // TODO(v8:7700): This DCHECK is overeager, {incoming} can be a Phi node
            // containing conversion nodes.
            // DCHECK_IMPLIES(!IsInRegister(target_state, incoming),
            //                incoming->is_conversion());
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_print_node_label(
                        print_str(
                            print_register::<Register>(
                                print_str(
                                    MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                    c"  ".as_ptr(),
                                ),
                                reg,
                            ),
                            c" - can't load incoming ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*incoming).base.base),
                    ),
                    c", bailing out\n".as_ptr(),
                );
            }
            return;
        }
        let size: usize = size_of::<RegisterMerge>()
            .wrapping_add((*(*this).predecessor_count as usize).wrapping_mul(size_of::<AllocatedOperand>()));
        let buffer = Zone::allocate(MaglevCompilationInfo::zone((*(*this).this_).compilation_info), size);
        merge = rt::new_at(buffer as *mut RegisterMerge, rt::zeroed!(RegisterMerge));
        (*merge).node = if node.is_null() { incoming } else { node };
        // If the register is unallocated at the merge point, allocation so far
        // is the loadable slot for the incoming value. Otherwise all incoming
        // branches agree that the current node is in the register info.
        let info_so_far: InstructionOperand = if node.is_null() {
            RegallocValueNodeInfo::loadable_slot(ValueNode::regalloc_info(incoming))
        } else {
            register_info.base.base
        };
        // Initialize the entire array with info_so_far since we don't know in
        // which order we've seen the predecessors so far. Predecessors we
        // haven't seen yet will simply overwrite their entry later.
        let mut i: i32 = 0;
        while i < *(*this).predecessor_count {
            *RegisterMerge::operand(merge, i as usize) = info_so_far;
            i += 1;
        }
        // If the register is unallocated at the merge point, fill in the
        // incoming value. Otherwise find the merge-point node in the incoming
        // state.
        if node.is_null() {
            *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) = register_info.base.base;
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_register::<Register>(
                                        print_str(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                            c"  ".as_ptr(),
                                        ),
                                        reg,
                                    ),
                                    c" - new merge: loading new ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*incoming).base.base),
                            ),
                            c" from ".as_ptr(),
                        ),
                        &raw const register_info.base.base,
                    ),
                    c" \n".as_ptr(),
                );
            }
        } else {
            *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) =
                RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node));
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_register::<Register>(
                                        print_str(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                            c"  ".as_ptr(),
                                        ),
                                        reg,
                                    ),
                                    c" - new merge: loading ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*node).base.base),
                            ),
                            c" from ".as_ptr(),
                        ),
                        &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node)),
                    ),
                    c" \n".as_ptr(),
                );
            }
        }
        *state = PointerWithPayloadVoidRegisterStateFlags::with_pointer_and_payload::<*mut rt::c_void>(
            merge as *mut rt::c_void,
            INITIALIZED_MERGE,
        );
    }

    #[inline]
    pub unsafe fn call_xmm_register(
        this: *const Self,
        registers: *mut RegisterFrameState<XMMRegister>,
        reg: XMMRegister,
        state: *mut PointerWithPayloadVoidRegisterStateFlags,
    ) {
        let mut node = std::ptr::null_mut::<ValueNode>();
        let mut merge = std::ptr::null_mut::<RegisterMerge>();
        load_merge_state_value_node(*state, &raw mut node, &raw mut merge);
        // This isn't quite the right machine representation for Int32 nodes, but
        // those are stored in the same registers as Tagged nodes so in this case it
        // doesn't matter.
        let mach_repr = MachineRepresentation::Float64;
        let register_info = AllocatedOperand::new(LocationKind::REGISTER, mach_repr, reg.base.code() as i32);
        let mut incoming: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        if !RegisterFrameState::<XMMRegister>::free(registers).has(reg) {
            incoming = RegisterFrameState::<XMMRegister>::get_value(registers, reg);
            if !is_live_at_target(incoming, *(*this).control, *(*this).target) {
                if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                    print_str(
                        print_print_node_label(
                            print_str(
                                print_register::<XMMRegister>(
                                    print_str(
                                        MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                        c"  ".as_ptr(),
                                    ),
                                    reg,
                                ),
                                c" - incoming node ".as_ptr(),
                            ),
                            &PrintNodeLabel::new(&raw const (*incoming).base.base),
                        ),
                        c" dead at target\n".as_ptr(),
                    );
                }
                incoming = std::ptr::null_mut::<ValueNode>();
            }
        }
        if incoming == node {
            // We're using the same register as the target already has. If registers
            // are merged, add input information.
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                if !node.is_null() {
                    print_str(
                        print_print_node_label(
                            print_str(
                                print_register::<XMMRegister>(
                                    print_str(
                                        MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                        c"  ".as_ptr(),
                                    ),
                                    reg,
                                ),
                                c" - incoming node same as node: ".as_ptr(),
                            ),
                            &PrintNodeLabel::new(&raw const (*node).base.base),
                        ),
                        c"\n".as_ptr(),
                    );
                }
            }
            if !merge.is_null() {
                *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) = register_info.base.base;
            }
            return;
        }
        if node.is_null() {
            // Don't load new nodes at loop headers.
            if NodeBase::is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(*(*this).control as *const NodeBase) {
                return;
            }
        } else if !RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(node))
            && !RegallocValueNodeInfo::has_register(ValueNode::regalloc_info(node))
        {
            // If we have a node already, but can't load it here, we must be in a
            // liveness hole for it, so nuke the merge state.
            // This can only happen for conversion nodes, as they can split and take
            // over the liveness of the node they are converting.
            // TODO(v8:7700): Overeager DCHECK.
            // DCHECK(node->is_conversion());
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_print_node_label(
                        print_str(
                            print_register::<XMMRegister>(
                                print_str(
                                    MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                    c"  ".as_ptr(),
                                ),
                                reg,
                            ),
                            c" - can't load ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c", dropping the merge\n".as_ptr(),
                );
            }
            // We always need to be able to restore values on JumpLoop since the value
            // is definitely live at the loop header.
            check!(
                !NodeBase::is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(*(*this).control as *const NodeBase),
                c"!control->Is<JumpLoop>()"
            );
            *state = PointerWithPayloadVoidRegisterStateFlags::with_pointer_and_payload::<*mut rt::c_void>(
                std::ptr::null_mut::<rt::c_void>(),
                INITIALIZED_NODE,
            );
            return;
        }
        if !merge.is_null() {
            // The register is already occupied with a different node. Figure out
            // where that node is allocated on the incoming branch.
            *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) =
                RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node));
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_register::<XMMRegister>(
                                        print_str(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                            c"  ".as_ptr(),
                                        ),
                                        reg,
                                    ),
                                    c" - merge: loading ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*node).base.base),
                            ),
                            c" from ".as_ptr(),
                        ),
                        &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node)),
                    ),
                    c" \n".as_ptr(),
                );
            }
            if !incoming.is_null() {
                // If {incoming} isn't loadable or available in a register, then we are
                // in a liveness hole, and none of its uses should be reachable from
                // {target} (for simplicity/speed, we only check the first and last use
                // though).
            }
            return;
        }
        if node.is_null() && !RegallocValueNodeInfo::is_loadable(ValueNode::regalloc_info(incoming)) {
            // If the register is unallocated at the merge point, and the incoming
            // value isn't spilled, that means we must have seen it already in a
            // different register.
            // This maybe not be true for conversion nodes, as they can split and take
            // over the liveness of the node they are converting.
            // TODO(v8:7700): This DCHECK is overeager, {incoming} can be a Phi node
            // containing conversion nodes.
            // DCHECK_IMPLIES(!IsInRegister(target_state, incoming),
            //                incoming->is_conversion());
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_print_node_label(
                        print_str(
                            print_register::<XMMRegister>(
                                print_str(
                                    MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                    c"  ".as_ptr(),
                                ),
                                reg,
                            ),
                            c" - can't load incoming ".as_ptr(),
                        ),
                        &PrintNodeLabel::new(&raw const (*incoming).base.base),
                    ),
                    c", bailing out\n".as_ptr(),
                );
            }
            return;
        }
        let size: usize = size_of::<RegisterMerge>()
            .wrapping_add((*(*this).predecessor_count as usize).wrapping_mul(size_of::<AllocatedOperand>()));
        let buffer = Zone::allocate(MaglevCompilationInfo::zone((*(*this).this_).compilation_info), size);
        merge = rt::new_at(buffer as *mut RegisterMerge, rt::zeroed!(RegisterMerge));
        (*merge).node = if node.is_null() { incoming } else { node };
        // If the register is unallocated at the merge point, allocation so far
        // is the loadable slot for the incoming value. Otherwise all incoming
        // branches agree that the current node is in the register info.
        let info_so_far: InstructionOperand = if node.is_null() {
            RegallocValueNodeInfo::loadable_slot(ValueNode::regalloc_info(incoming))
        } else {
            register_info.base.base
        };
        // Initialize the entire array with info_so_far since we don't know in
        // which order we've seen the predecessors so far. Predecessors we
        // haven't seen yet will simply overwrite their entry later.
        let mut i: i32 = 0;
        while i < *(*this).predecessor_count {
            *RegisterMerge::operand(merge, i as usize) = info_so_far;
            i += 1;
        }
        // If the register is unallocated at the merge point, fill in the
        // incoming value. Otherwise find the merge-point node in the incoming
        // state.
        if node.is_null() {
            *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) = register_info.base.base;
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_register::<XMMRegister>(
                                        print_str(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                            c"  ".as_ptr(),
                                        ),
                                        reg,
                                    ),
                                    c" - new merge: loading new ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*incoming).base.base),
                            ),
                            c" from ".as_ptr(),
                        ),
                        &raw const register_info.base.base,
                    ),
                    c" \n".as_ptr(),
                );
            }
        } else {
            *RegisterMerge::operand(merge, *(*this).predecessor_id as usize) =
                RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node));
            if (*V8_FLAGS.p()).trace_maglev_regalloc.to_bool() {
                print_str(
                    print_instruction_operand(
                        print_str(
                            print_print_node_label(
                                print_str(
                                    print_register::<XMMRegister>(
                                        print_str(
                                            MaglevPrintingVisitor::os((*(*this).this_).printing_visitor.arrow()),
                                            c"  ".as_ptr(),
                                        ),
                                        reg,
                                    ),
                                    c" - new merge: loading ".as_ptr(),
                                ),
                                &PrintNodeLabel::new(&raw const (*node).base.base),
                            ),
                            c" from ".as_ptr(),
                        ),
                        &RegallocValueNodeInfo::allocation(ValueNode::regalloc_info(node)),
                    ),
                    c" \n".as_ptr(),
                );
            }
        }
        *state = PointerWithPayloadVoidRegisterStateFlags::with_pointer_and_payload::<*mut rt::c_void>(
            merge as *mut rt::c_void,
            INITIALIZED_MERGE,
        );
    }
}

impl Call<Register, *mut PointerWithPayloadVoidRegisterStateFlags, RegisterFrameState<Register>>
    for MergeRegisterValuesClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        registers: *mut RegisterFrameState<Register>,
        reg: Register,
        state: *mut PointerWithPayloadVoidRegisterStateFlags,
    ) {
        MergeRegisterValuesClosure::call_register(this, registers, reg, state)
    }
}

impl Call<XMMRegister, *mut PointerWithPayloadVoidRegisterStateFlags, RegisterFrameState<XMMRegister>>
    for MergeRegisterValuesClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        registers: *mut RegisterFrameState<XMMRegister>,
        reg: XMMRegister,
        state: *mut PointerWithPayloadVoidRegisterStateFlags,
    ) {
        MergeRegisterValuesClosure::call_xmm_register(this, registers, reg, state)
    }
}
