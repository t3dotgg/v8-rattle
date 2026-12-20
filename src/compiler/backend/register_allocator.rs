// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocator.cc, src/compiler/backend/register-allocator.h

use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::core_::builder;
use crate::experimental::redline::core_::tunable::Call;
use crate::experimental::redline::fast::scope::New;
use crate::include::v8_local_handle::{Data, Size};
use crate::lib::map;
use crate::lib::algorithm::{
    copy, copy_backward, find_if_ptr, find_if_use_position, find_ptr, iter_swap, lower_bound, lower_bound_with_comp,
    lower_bound_with_comp_ptr, max, min, sort_with_comp_ptr, upper_bound_with_comp,
};
use crate::lib::array::array;
use crate::lib::functional::{__policy_storage, function, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::iterator::{distance, ne, prev, reverse_iterator};
use crate::lib::map::{MapAllocatedOperandPtr, MapInstructionOperand, MapPhiMapValue, MapUsePosition, __map_iterator};
use crate::lib::optional::OptionalUseInterval;
use crate::lib::ostream::{basic_ostream, print_i8, print_str, shl_4};
use crate::lib::set::MultisetLiveRange;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeConstIteratorLiveRange, TreeConstIteratorTopLevelLiveRangeI32, TreeIteratorAllocatedOperandPtr,
    TreeIteratorInstructionOperand, TreeIteratorPhiMapValue, TreeIteratorUsePosition, TreeNodeAllocatedOperandPtr,
    TreeNodeUsePosition, __tree_node,
};
use crate::lib::tuple::tie;
use crate::lib::utility::{PairParallelMovePtrPairConst, get, make_pair, make_pair_2, pair, swap_ref};
use crate::opaque::ValueTypeInstructionOperand;
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_14, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_26,
    BIT_FIELD_SHIFT_27, BIT_FIELD_SHIFT_28, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_8, BitFieldBool12,
    BitFieldBool22, BitFieldBool23, BitFieldBool26, BitFieldBool27, BitFieldBool28, BitFieldBool5U32, BitFieldBool6U32,
    BitFieldI32_6, BitFieldI32_8, BitFieldMachineRepresentation0, BitFieldSlotUseKind, BitFieldSpillType,
    BitFieldU8_14, BitFieldUsePositionHintType, BitFieldUsePositionType,
};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_ge, cmp_eq_impl_ptr_6, cmp_eq_impl_usize_2, unreachable, v8_fatal};
use crate::src::base::small_map::{
    SmallMapChooseOneOfTwoPredecessorStatesDummy, SmallMapComputeStateFromManyPredecessorsVote,
    SmallMapConstIteratorTopLevelLiveRange, SmallMapI32TopLevelLiveRange, SmallMapIteratorTopLevelLiveRange,
    SmallMapIteratorTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy, SmallMapIteratorTopLevelLiveRangeI32,
};
use crate::src::base::small_vector::SmallVectorZoneAllocator;
use crate::src::base::vector::{ConstVector, Vector, vector_of, vector_of_2, vector_of_with_size};
use crate::src::builtins::builtins_array_gen;
use crate::src::codegen::machine_type::{MachineRepresentation, is_floating_point, is_simd128};
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::x64::register_x64::{
    FP_ALIASING, RETURN_REGISTER0, Register, XMMRegister, YMMRegister, register_name, register_name_xmm_register,
    register_name_ymm_register,
};
use crate::src::common::globals::{AliasingKind, MAX_INT};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, ExtendedPolicy, GapPosition, Instruction, InstructionBlock, InstructionOperand,
    InstructionOperandKind, InstructionSequence, LocationKind, LocationOperand, MoveOperands, ParallelMove,
    PhiInstruction, ReferenceMap, RpoNumber, UnallocatedOperand, print_instruction_operand,
};
use crate::src::compiler::backend::register_allocation::{
    RegisterKind, byte_width_for_stack_slot, get_allocatable_register_codes, get_allocatable_register_count,
    get_register_count, register_kind_for,
};
use crate::src::compiler::backend::spill_placer::SpillPlacer;
use crate::src::compiler::frame::Frame;
use crate::src::copies::base::logging::{cmp_gt_impl, cmp_lt_impl};
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::copies::lib::algorithm;
use crate::src::copies::lib::algorithm::remove_if_spill_range;
use crate::src::copies::lib::ostream::endl;
use crate::src::copies::zone::zone_containers::ZoneMultiset;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::sparse_bit_vector::{SparseBitVector, SparseBitVectorIterator};
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    SmallZoneMapChooseOneOfTwoPredecessorStatesDummy, SmallZoneMapComputeStateFromManyPredecessorsVote,
    SmallZoneMapI32, SmallZoneVector, ZoneMap, ZoneMapAllocatedOperand, ZoneMapInstructionOperand, ZoneMapUsePosition,
    ZoneVector, ZoneVectorTopLevelLiveRange,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::eq;

pub const UNASSIGNED_REGISTER: i32 = RegisterConfiguration::MAX_REGISTERS;

/// This class represents a single point of an InstructionOperand's lifetime. For
/// each instruction there are four lifetime positions:
///
///   [[START, END], [START, END]]
///
/// Where the first half position corresponds to
///
///  [GapPosition::START, GapPosition::END]
///
/// and the second half position corresponds to
///
///  [Lifetime::USED_AT_START, Lifetime::USED_AT_END]
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LifetimePosition {
    pub value: i32,
}

impl LifetimePosition {
    /// Return the lifetime position that corresponds to the beginning of
    /// the gap with the given index.
    #[inline]
    pub unsafe fn gap_from_instruction_index(index: i32) -> Self { Self::with_value(index.wrapping_mul(Self::STEP)) }

    /// Return the lifetime position that corresponds to the beginning of
    /// the instruction with the given index.
    #[inline]
    pub unsafe fn instruction_from_instruction_index(index: i32) -> Self {
        Self::with_value(index.wrapping_mul(Self::STEP).wrapping_add(Self::HALF_STEP))
    }

    #[inline]
    pub unsafe fn exists_gap_position_between(mut pos1: Self, mut pos2: Self) -> bool {
        if pos1.gt(pos2) {
            swap_ref::<Self>(&raw mut pos1, &raw mut pos2);
        }
        let next = Self::with_value(pos1.value.wrapping_add(1));
        if next.is_gap_position() {
            return next.lt(pos2);
        }
        next.next_full_start().lt(pos2)
    }

    /// Returns a numeric representation of this lifetime position.
    #[inline]
    pub unsafe fn value(self) -> i32 { self.value }

    /// Returns the index of the instruction to which this lifetime position
    /// corresponds.
    #[inline]
    pub unsafe fn to_instruction_index(self) -> i32 { self.value / Self::STEP }

    /// Returns true if this lifetime position corresponds to a START value
    #[inline]
    pub unsafe fn is_start(self) -> bool { (self.value & (Self::HALF_STEP - 1)) == 0 }

    /// Returns true if this lifetime position corresponds to a gap START value
    #[inline]
    pub unsafe fn is_full_start(self) -> bool { (self.value & (Self::STEP - 1)) == 0 }

    #[inline]
    pub unsafe fn is_gap_position(self) -> bool { (self.value & 2) == 0 }

    #[inline]
    pub unsafe fn is_instruction_position(self) -> bool { !self.is_gap_position() }

    /// Returns the lifetime position for the current START.
    #[inline]
    pub unsafe fn start(self) -> Self { Self::with_value(self.value & !(Self::HALF_STEP - 1)) }

    /// Returns the lifetime position for the current gap START.
    #[inline]
    pub unsafe fn full_start(self) -> Self { Self::with_value(self.value & !(Self::STEP - 1)) }

    /// Returns the lifetime position for the current END.
    #[inline]
    pub unsafe fn end(self) -> Self { Self::with_value(self.start().value.wrapping_add(Self::HALF_STEP / 2)) }

    /// Returns the lifetime position for the beginning of the next START.
    #[inline]
    pub unsafe fn next_start(self) -> Self { Self::with_value(self.start().value.wrapping_add(Self::HALF_STEP)) }

    /// Returns the lifetime position for the beginning of the next gap START.
    #[inline]
    pub unsafe fn next_full_start(self) -> Self { Self::with_value(self.full_start().value.wrapping_add(Self::STEP)) }

    /// Returns the lifetime position for the beginning of the previous START.
    #[inline]
    pub unsafe fn prev_start(self) -> Self { Self::with_value(self.start().value.wrapping_sub(Self::HALF_STEP)) }

    /// Constructs the lifetime position which does not correspond to any
    /// instruction.
    #[inline]
    pub unsafe fn new() -> Self { Self { value: -1 } }

    /// Returns true if this lifetime positions corrensponds to some
    /// instruction.
    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.value != -1 }

    #[inline]
    pub unsafe fn lt(self, that: Self) -> bool { self.value < that.value }

    #[inline]
    pub unsafe fn le(self, that: Self) -> bool { self.value <= that.value }

    #[inline]
    pub unsafe fn eq(self, that: Self) -> bool { self.value == that.value }

    #[inline]
    pub unsafe fn ne(self, that: Self) -> bool { self.value != that.value }

    #[inline]
    pub unsafe fn gt(self, that: Self) -> bool { self.value > that.value }

    #[inline]
    pub unsafe fn ge(self, that: Self) -> bool { self.value >= that.value }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn max_position() -> Self {
        // We have to use this kind of getter instead of static member due to
        // crash bug in GDB.
        Self::with_value(MAX_INT)
    }

    #[inline]
    pub unsafe fn from_int(value: i32) -> Self { Self::with_value(value) }

    pub const HALF_STEP: i32 = 2;

    pub const STEP: i32 = 2 * Self::HALF_STEP;

    #[inline]
    pub unsafe fn with_value(value: i32) -> Self { Self { value } }
}

impl New for LifetimePosition {
    #[inline(always)]
    unsafe fn new() -> Self { LifetimePosition::new() }
}

#[inline]
pub unsafe fn print_lifetime_position(os: *mut basic_ostream, pos: LifetimePosition) -> *mut basic_ostream {
    basic_ostream::shl_i32(print_i8(os, b'@' as i8), pos.to_instruction_index());
    if pos.is_gap_position() {
        print_i8(os, b'g' as i8);
    } else {
        print_i8(os, b'i' as i8);
    }
    if pos.is_start() {
        print_i8(os, b's' as i8);
    } else {
        print_i8(os, b'e' as i8);
    }
    os
}

impl PrintOpcode<LifetimePosition> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, pos: LifetimePosition) -> Self { print_lifetime_position(os, pos) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocationData {
    pub allocation_zone: *mut Zone,
    pub frame: *mut Frame,
    pub code: *mut InstructionSequence,
    pub debug_name: *const i8,
    pub config: *const RegisterConfiguration,
    pub phi_map: ZoneMap<i32, *mut PhiMapValue>,
    pub live_in_sets: ZoneVector<*mut SparseBitVector>,
    pub live_out_sets: ZoneVector<*mut SparseBitVector>,
    pub live_ranges: ZoneVector<*mut TopLevelLiveRange>,
    pub fixed_live_ranges: ZoneVector<*mut TopLevelLiveRange>,
    pub fixed_float_live_ranges: ZoneVector<*mut TopLevelLiveRange>,
    pub fixed_double_live_ranges: ZoneVector<*mut TopLevelLiveRange>,
    pub fixed_simd128_live_ranges: ZoneVector<*mut TopLevelLiveRange>,
    pub delayed_references: ZoneVector<DelayedReference>,
    pub assigned_registers: *mut BitVector,
    pub assigned_double_registers: *mut BitVector,
    pub fixed_register_use: *mut BitVector,
    pub fixed_fp_register_use: *mut BitVector,
    pub fixed_simd128_register_use: *mut BitVector,
    pub preassigned_slot_ranges: ZoneVectorTopLevelLiveRange,
    pub spill_state: ZoneVector<ZoneVector<*mut LiveRange>>,
    pub tick_counter: *mut TickCounter,
    pub slot_for_const_range: ZoneMapAllocatedOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiMapValue {
    pub phi: *mut PhiInstruction,
    pub block: *const InstructionBlock,
    pub incoming_operands: ZoneVector<*mut InstructionOperand>,
    pub assigned_register: i32,
}

impl PhiMapValue {
    #[inline]
    pub unsafe fn phi(this: *const Self) -> *const PhiInstruction { (*this).phi }

    #[inline]
    pub unsafe fn block(this: *const Self) -> *const InstructionBlock { (*this).block }

    /// For hinting.
    #[inline]
    pub unsafe fn assigned_register(this: *const Self) -> i32 { (*this).assigned_register }

    #[inline]
    pub unsafe fn set_assigned_register(this: *mut Self, register_code: i32) {
        (*this).assigned_register = register_code;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedReference {
    pub map: *mut ReferenceMap,
    pub operand: *mut InstructionOperand,
}

impl RegisterAllocationData {
    pub const NUMBER_OF_FIXED_RANGES_PER_REGISTER: i32 = 2;

    #[inline]
    pub unsafe fn live_ranges(this: *const Self) -> *const ZoneVector<*mut TopLevelLiveRange> {
        &raw const (*this).live_ranges
    }

    #[inline]
    pub unsafe fn live_ranges_mut(this: *mut Self) -> *mut ZoneVector<*mut TopLevelLiveRange> {
        &raw mut (*this).live_ranges
    }

    #[inline]
    pub unsafe fn fixed_live_ranges(this: *const Self) -> *const ZoneVector<*mut TopLevelLiveRange> {
        &raw const (*this).fixed_live_ranges
    }

    #[inline]
    pub unsafe fn fixed_live_ranges_mut(this: *mut Self) -> *mut ZoneVector<*mut TopLevelLiveRange> {
        &raw mut (*this).fixed_live_ranges
    }

    #[inline]
    pub unsafe fn fixed_float_live_ranges(this: *mut Self) -> *mut ZoneVector<*mut TopLevelLiveRange> {
        &raw mut (*this).fixed_float_live_ranges
    }

    #[inline]
    pub unsafe fn fixed_double_live_ranges(this: *mut Self) -> *mut ZoneVector<*mut TopLevelLiveRange> {
        &raw mut (*this).fixed_double_live_ranges
    }

    #[inline]
    pub unsafe fn fixed_double_live_ranges_const(this: *const Self) -> *const ZoneVector<*mut TopLevelLiveRange> {
        &raw const (*this).fixed_double_live_ranges
    }

    #[inline]
    pub unsafe fn fixed_simd128_live_ranges(this: *mut Self) -> *mut ZoneVector<*mut TopLevelLiveRange> {
        &raw mut (*this).fixed_simd128_live_ranges
    }

    #[inline]
    pub unsafe fn live_in_sets(this: *mut Self) -> *mut ZoneVector<*mut SparseBitVector> {
        &raw mut (*this).live_in_sets
    }

    #[inline]
    pub unsafe fn live_out_sets(this: *mut Self) -> *mut ZoneVector<*mut SparseBitVector> {
        &raw mut (*this).live_out_sets
    }

    #[inline]
    pub unsafe fn delayed_references(this: *mut Self) -> *mut ZoneVector<DelayedReference> {
        &raw mut (*this).delayed_references
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut InstructionSequence { (*this).code }

    /// This zone is for data structures only needed during register allocation
    /// phases.
    #[inline]
    pub unsafe fn allocation_zone(this: *const Self) -> *mut Zone { (*this).allocation_zone }

    /// This zone is for InstructionOperands and moves that live beyond register
    /// allocation.
    #[inline]
    pub unsafe fn code_zone(this: *const Self) -> *mut Zone { InstructionSequence::zone(Self::code(this)) }

    #[inline]
    pub unsafe fn frame(this: *const Self) -> *mut Frame { (*this).frame }

    #[inline]
    pub unsafe fn debug_name(this: *const Self) -> *const i8 { (*this).debug_name }

    #[inline]
    pub unsafe fn config(this: *const Self) -> *const RegisterConfiguration { (*this).config }

    #[inline]
    pub unsafe fn preassigned_slot_ranges(this: *mut Self) -> *mut ZoneVectorTopLevelLiveRange {
        &raw mut (*this).preassigned_slot_ranges
    }

    #[inline]
    pub unsafe fn remember_spill_state(this: *mut Self, block: RpoNumber, state: *const ZoneVector<*mut LiveRange>) {
        ZoneVector::<*mut LiveRange>::assign_zone_vector(
            ZoneVector::<ZoneVector<*mut LiveRange>>::index(&raw mut (*this).spill_state, block.to_size()),
            state,
        );
    }

    #[inline]
    pub unsafe fn get_spill_state(this: *mut Self, block: RpoNumber) -> *mut ZoneVector<*mut LiveRange> {
        let result = ZoneVector::<ZoneVector<*mut LiveRange>>::index(&raw mut (*this).spill_state, block.to_size());
        result
    }

    #[inline]
    pub unsafe fn reset_spill_state(this: *mut Self) {
        for state in rt::each(
            ZoneVector::<ZoneVector<*mut LiveRange>>::begin(&raw mut (*this).spill_state),
            ZoneVector::<ZoneVector<*mut LiveRange>>::end(&raw mut (*this).spill_state),
        ) {
            ZoneVector::<*mut LiveRange>::clear(state);
        }
    }

    #[inline]
    pub unsafe fn tick_counter(this: *mut Self) -> *mut TickCounter { (*this).tick_counter }

    #[inline]
    pub unsafe fn slot_for_const_range(this: *mut Self) -> *mut ZoneMapAllocatedOperand {
        &raw mut (*this).slot_for_const_range
    }
}

/// Representation of the non-empty interval [start,end[.
/// This is a value class given that it only contains two (32-bit) positions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseInterval {
    pub start: LifetimePosition,
    pub end: LifetimePosition,
}

impl UseInterval {
    #[inline]
    pub unsafe fn new(start: LifetimePosition, end: LifetimePosition) -> Self { Self { start, end } }

    #[inline]
    pub unsafe fn start(self) -> LifetimePosition { self.start }

    #[inline]
    pub unsafe fn set_start(this: *mut Self, start: LifetimePosition) { (*this).start = start; }

    #[inline]
    pub unsafe fn end(self) -> LifetimePosition { self.end }

    #[inline]
    pub unsafe fn set_end(this: *mut Self, end: LifetimePosition) { (*this).end = end; }

    /// Split this interval at the given position without effecting the
    /// live range that owns it. The interval must contain the position.
    #[inline]
    pub unsafe fn split_at(this: *mut Self, pos: LifetimePosition) -> Self {
        let after = Self::new(pos, (*this).end);
        (*this).end = pos;
        after
    }

    /// If this interval intersects with other return smallest position
    /// that belongs to both of them.
    #[inline]
    pub unsafe fn intersect(this: *const Self, other: *const Self) -> LifetimePosition {
        let intersection_start = *max::<LifetimePosition>(&raw const (*this).start, &raw const (*other).start);
        let intersection_end = *min::<LifetimePosition>(&raw const (*this).end, &raw const (*other).end);
        if intersection_start.lt(intersection_end) {
            return intersection_start;
        }
        LifetimePosition::invalid()
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, point: LifetimePosition) -> bool {
        (*this).start.le(point) && point.lt((*this).end)
    }

    /// Returns the index of the first gap covered by this interval.
    #[inline]
    pub unsafe fn first_gap_index(self) -> i32 {
        let mut ret_ = self.start.to_instruction_index();
        if self.start.is_instruction_position() {
            ret_ = ret_.wrapping_add(1);
        }
        ret_
    }

    /// Returns the index of the last gap covered by this interval.
    #[inline]
    pub unsafe fn last_gap_index(self) -> i32 {
        let mut ret_ = self.end.to_instruction_index();
        if self.end.is_gap_position() && self.end.is_start() {
            ret_ = ret_.wrapping_sub(1);
        }
        ret_
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        eq(
            &tie::<*const LifetimePosition, *const LifetimePosition>(&raw const (*this).start, &raw const (*this).end),
            &tie::<*const LifetimePosition, *const LifetimePosition>(
                &raw const (*other).start,
                &raw const (*other).end,
            ),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool { !Self::eq(this, other) }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.start.lt(other.start) }

    #[inline]
    pub unsafe fn pretty_print(this: *const Self, os: *mut basic_ostream) {
        print_i8(
            print_lifetime_position(
                print_str(print_lifetime_position(print_i8(os, b'[' as i8), (*this).start()), c", ".as_ptr()),
                (*this).end(),
            ),
            b')' as i8,
        );
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UsePositionType {
    RegisterOrSlot,
    RegisterOrSlotOrConstant,
    RequiresRegister,
    RequiresSlot,
}

impl UsePositionType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn use_position_type(number: u8) -> Self {
        if !matches!(number, 0..=3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UsePositionHintType {
    None,
    Operand,
    UsePos,
    Phi,
    Unresolved,
}

impl UsePositionHintType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn use_position_hint_type(number: u8) -> Self {
        if !matches!(number, 0..=4) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Representation of a use position.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsePosition {
    pub operand: *mut InstructionOperand,
    pub hint: *mut rt::c_void,
    pub pos: LifetimePosition,
    pub flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsePositionOrdering {
    pub _empty: u8,
}

impl UsePositionOrdering {
    #[inline]
    pub unsafe fn call(self, left: *const UsePosition, right: *const UsePosition) -> bool {
        UsePosition::pos(left).lt(UsePosition::pos(right))
    }
}

impl UsePosition {
    #[inline]
    pub unsafe fn operand(this: *const Self) -> *mut InstructionOperand { (*this).operand }

    #[inline]
    pub unsafe fn has_operand(this: *const Self) -> bool { !(*this).operand.is_null() }

    #[inline]
    pub unsafe fn register_is_beneficial(this: *const Self) -> bool {
        BitFieldBool5U32::decode::<{ BitFieldBool5U32::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn spill_detrimental(this: *const Self) -> bool {
        BitFieldBool12::decode::<{ BitFieldBool12::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> UsePositionType {
        BitFieldUsePositionType::decode_use_position_type((*this).flags)
    }

    #[inline]
    pub unsafe fn set_register_beneficial(this: *mut Self, type_: UsePositionType) {
        (*this).flags = BitFieldUsePositionType::update::<{ BitFieldUsePositionType::MASK_USE_POSITION_TYPE }, 0, 0>(
            BitFieldBool5U32::update::<{ BitFieldBool5U32::MASK_BOOL }, { BIT_FIELD_SHIFT_5 }, 0>((*this).flags, true),
            type_,
        );
    }

    #[inline]
    pub unsafe fn pos(this: *const Self) -> LifetimePosition { (*this).pos }

    /// For hinting only.
    #[inline]
    pub unsafe fn set_assigned_register(this: *mut Self, register_code: i32) {
        (*this).flags = BitFieldI32_6::update_u32_i32::<
            { BitFieldI32_6::MASK_I32 },
            { BitFieldI32_6::MAX },
            { BIT_FIELD_SHIFT_6 },
        >((*this).flags, register_code);
    }

    #[inline]
    pub unsafe fn set_spill_detrimental(this: *mut Self) {
        (*this).flags =
            BitFieldBool12::update::<{ BitFieldBool12::MASK_BOOL }, { BIT_FIELD_SHIFT_12 }, 0>((*this).flags, true);
    }

    #[inline]
    pub unsafe fn hint_type(this: *const Self) -> UsePositionHintType {
        BitFieldUsePositionHintType::decode_use_position_hint_type((*this).flags)
    }
}

impl GrowthDirection {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn growth_direction(number: u32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GrowthDirection {
    Front,
    FrontOrBack,
}

/// A data structure that:
/// - Allocates its elements in the Zone.
/// - Has O(1) random access.
/// - Inserts at the front are O(1) (asymptotically).
/// - Can be split efficiently into two halves, and merged again efficiently
///   if those were not modified in the meantime.
/// - Has empty storage at the front and back, such that split halves both
///   can perform inserts without reallocating.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleEndedSplitVector<T> {
    // Do not store a pointer to the `Zone` to save memory when there are very
    // many `LiveRange`s (which each contain this vector twice).
    // It makes the API a bit cumbersome, because the Zone has to be explicitly
    // passed around, but is worth the 1-3% of max zone memory reduction.
    pub storage_begin: *mut T,
    pub data_begin: *mut T,
    pub data_end: *mut T,
    pub storage_end: *mut T,
}

impl<T: Copy> DoubleEndedSplitVector<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            storage_begin: std::ptr::null_mut::<T>(),
            data_begin: std::ptr::null_mut::<T>(),
            data_end: std::ptr::null_mut::<T>(),
            storage_end: std::ptr::null_mut::<T>(),
        }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).data_end, (*this).data_begin) as usize }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).storage_end, (*this).storage_begin) as usize
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut T { (*this).data_begin }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut T { (*this).data_end }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut T { Self::begin(this) }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut T { prev::<*mut T>(Self::end(this)) }

    #[inline]
    pub unsafe fn push_front(this: *mut Self, zone: *mut Zone, value: *const T) {
        if Self::space_at_front(this) == 0 {
            Self::grow_and_push_front(this, zone, value);
            return;
        }
        Self::push_front_unchecked(this, value);
    }

    #[inline]
    pub unsafe fn pop_front(this: *mut Self) { (*this).data_begin = (*this).data_begin.add(1); }

    /// This can be configured to arrange the data in the middle of the backing
    /// store (`FrontOrBack`, default), or at the end of the backing store, if
    /// subsequent inserts are mostly at the front (`Front`).
    #[inline]
    pub unsafe fn insert<const DIRECTION: u32>(
        this: *mut Self,
        zone: *mut Zone,
        position: *const T,
        value: *const T,
    ) -> *mut T
    where
        Self: EnsureOneMoreCapacityAt<DIRECTION>,
    {
        let insert_index = rt::ptr_diff(position, (*this).data_begin) as usize;
        <Self as EnsureOneMoreCapacityAt<DIRECTION>>::ensure_one_more_capacity_at(this, zone);
        // Make space for the insertion.
        // Copy towards the end with more remaining space, such that over time
        // the data is roughly centered, which is beneficial in case of splitting.
        if DIRECTION == GrowthDirection::Front as u32 || Self::space_at_front(this) >= Self::space_at_back(this) {
            // Copy to the left.
            let copy_src_begin = (*this).data_begin;
            let copy_src_end = (*this).data_begin.add(insert_index);
            (*this).data_begin = (*this).data_begin.sub(1);
            copy::<*mut T, *mut T, *mut T>(copy_src_begin, copy_src_end, (*this).data_begin);
        } else {
            // Copy to the right.
            let copy_src_begin = (*this).data_begin.add(insert_index);
            let copy_src_end = (*this).data_end;
            (*this).data_end = (*this).data_end.add(1);
            copy_backward::<*mut T, T>(copy_src_begin, copy_src_end, (*this).data_end);
        }
        let insert_position = (*this).data_begin.add(insert_index);
        *insert_position = *value;
        insert_position
    }

    /// Returns a split-off vector from `split_begin` to `end()`.
    /// Afterwards, `this` ends just before `split_begin`.
    /// This does not allocate; it instead splits the backing store in two halves.
    #[inline]
    pub unsafe fn split_at(this: *mut Self, split_begin_const: *const T) -> Self {
        let split_begin = split_begin_const as *mut T;
        // NOTE: The splitted allocation might no longer fulfill alignment
        // requirements by the Zone allocator, so do not delete it!
        let mut split_off = Self::new();
        split_off.storage_begin = split_begin;
        split_off.data_begin = split_begin;
        split_off.data_end = (*this).data_end;
        split_off.storage_end = (*this).storage_end;
        (*this).data_end = split_begin;
        (*this).storage_end = split_begin;
        split_off
    }

    /// Appends the elements from `other` after the end of `this`.
    /// In particular if `other` is directly adjacent to `this`, it does not
    /// allocate or copy.
    #[inline]
    pub unsafe fn append(this: *mut Self, zone: *mut Zone, mut other: Self) {
        if (*this).data_end == other.data_begin {
            // The `other`s elements are directly adjacent to ours, so just extend
            // our storage to encompass them.
            // This could happen if `other` comes from an earlier `this->split_at()`.
            // For the usage here in the register allocator, this is always the case.
            (*this).data_end = other.data_end;
            (*this).storage_end = other.storage_end;
            return;
        }
        // General case: Copy into newly allocated vector.
        // TODO(dlehmann): One could check if `this` or `other` has enough capacity
        // such that one can avoid the allocation, but currently we never reach
        // this path anyway.
        let mut result = Self::new();
        let merged_size = Self::size(this).wrapping_add(Self::size(&raw const other));
        Self::grow_at::<{ GrowthDirection::Front as u32 }>(&raw mut result, zone, merged_size);
        result.data_begin = result.data_begin.offset((merged_size as isize).wrapping_neg());
        copy::<*mut T, *mut T, *mut T>(Self::begin(this), Self::end(this), result.data_begin);
        copy::<*mut T, *mut T, *mut T>(
            Self::begin(&raw mut other),
            Self::end(&raw mut other),
            result.data_begin.add(Self::size(this)),
        );
        *this = result;
    }

    #[inline]
    pub unsafe fn space_at_front(this: *const Self) -> usize {
        rt::ptr_diff((*this).data_begin, (*this).storage_begin) as usize
    }

    #[inline]
    pub unsafe fn space_at_back(this: *const Self) -> usize {
        rt::ptr_diff((*this).storage_end, (*this).data_end) as usize
    }

    #[inline(always)]
    pub unsafe fn push_front_unchecked(this: *mut Self, value: *const T) {
        (*this).data_begin = (*this).data_begin.sub(1);
        *(*this).data_begin = *value;
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_front(this: *mut Self, zone: *mut Zone, value: *const T) {
        Self::grow_at::<{ GrowthDirection::Front as u32 }>(this, zone, Self::capacity(this).wrapping_mul(2));
        Self::push_front_unchecked(this, value);
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity_at(this: *mut Self, zone: *mut Zone) {
        if Self::space_at_front(this) > 0 {
            return;
        }
        Self::grow_at::<{ GrowthDirection::Front as u32 }>(this, zone, Self::capacity(this).wrapping_mul(2));
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity_at_front_or_back(this: *mut Self, zone: *mut Zone) {
        if Self::space_at_front(this) > 0 || Self::space_at_back(this) > 0 {
            return;
        }
        Self::grow_at::<{ GrowthDirection::FrontOrBack as u32 }>(this, zone, Self::capacity(this).wrapping_mul(2));
    }

    #[inline(never)]
    pub unsafe fn grow_at<const DIRECTION: u32>(this: *mut Self, zone: *mut Zone, new_minimum_capacity: usize) {
        let mut old = *this;
        let new_capacity = MIN_CAPACITY.max(new_minimum_capacity);
        (*this).storage_begin = Zone::allocate_array::<T>(zone, new_capacity);
        (*this).storage_end = (*this).storage_begin.add(new_capacity);
        let remaining_capacity = new_capacity.wrapping_sub(Self::size(&raw const old));
        let remaining_capacity_front: usize =
            if DIRECTION == GrowthDirection::Front as u32 { remaining_capacity } else { remaining_capacity / 2 };
        (*this).data_begin = (*this).storage_begin.add(remaining_capacity_front);
        (*this).data_end = (*this).data_begin.add(Self::size(&raw const old));
        copy::<*mut T, *mut T, *mut T>(Self::begin(&raw mut old), Self::end(&raw mut old), (*this).data_begin);
    }
}

impl DoubleEndedSplitVector<UseInterval> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const UseInterval { (*this).data_begin }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const UseInterval { (*this).data_begin }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const UseInterval { (*this).data_end }
}

impl DoubleEndedSplitVector<*mut UsePosition> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut UsePosition { (*this).data_begin }
}

pub const MIN_CAPACITY: usize = 2;

impl<T: Copy> Size for DoubleEndedSplitVector<T> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { DoubleEndedSplitVector::<T>::size(this) }
}

impl Data<*mut DoubleEndedSplitVector<*mut UsePosition>, *mut *mut UsePosition>
    for DoubleEndedSplitVector<*mut UsePosition>
{
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut *mut UsePosition { DoubleEndedSplitVector::<*mut UsePosition>::data(this) }
}

impl Data<*const DoubleEndedSplitVector<UseInterval>, *const UseInterval> for DoubleEndedSplitVector<UseInterval> {
    #[inline(always)]
    unsafe fn data(this: *const Self) -> *const UseInterval { DoubleEndedSplitVector::<UseInterval>::data_const(this) }
}

pub trait EnsureOneMoreCapacityAt<const DIRECTION: u32>: Sized {
    unsafe fn ensure_one_more_capacity_at(this: *mut Self, zone: *mut Zone);
}

impl<T: Copy> EnsureOneMoreCapacityAt<{ GrowthDirection::Front as u32 }> for DoubleEndedSplitVector<T> {
    #[inline(always)]
    unsafe fn ensure_one_more_capacity_at(this: *mut Self, zone: *mut Zone) {
        DoubleEndedSplitVector::<T>::ensure_one_more_capacity_at(this, zone)
    }
}

impl<T: Copy> EnsureOneMoreCapacityAt<{ GrowthDirection::FrontOrBack as u32 }> for DoubleEndedSplitVector<T> {
    #[inline(always)]
    unsafe fn ensure_one_more_capacity_at(this: *mut Self, zone: *mut Zone) {
        DoubleEndedSplitVector::<T>::ensure_one_more_capacity_at_front_or_back(this, zone)
    }
}

/// Representation of SSA values' live ranges as a collection of (continuous)
/// intervals over the instruction ordering.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRange {
    /// Unique among children of the same virtual register.
    pub relative_id: i32,
    pub bits: u32,
    pub intervals: DoubleEndedSplitVector<UseInterval>,
    /// This is a view into the `positions` owned by the `TopLevelLiveRange`.
    /// This allows cheap splitting and merging of `LiveRange`s.
    pub positions_span: Vector<*mut UsePosition>,
    pub top_level: *mut TopLevelLiveRange,
    /// TODO(dlehmann): Remove linked list fully and instead use only the
    /// `TopLevelLiveRange::children` vector. This requires API changes to
    /// `split_at` and `attach_to_next`, as they need access to a vector iterator.
    pub next: *mut LiveRange,
    /// This is used as a cache in `first_search_interval_for_position`.
    pub current_interval: *mut UseInterval,
    /// This is used as a cache in `register_from_first_hint` during register
    /// allocation.
    pub current_hint_position_index: usize,
    /// Next interval start, relative to the current linear scan position.
    pub next_start: LifetimePosition,
    /// Just a cache for `start()` and `End()` that improves locality
    /// (i.e., one less pointer indirection).
    pub start: LifetimePosition,
    pub end: LifetimePosition,
}

impl LiveRange {
    #[inline]
    pub unsafe fn intervals(this: *const Self) -> *const DoubleEndedSplitVector<UseInterval> {
        &raw const (*this).intervals
    }

    #[inline]
    pub unsafe fn positions(this: *const Self) -> Vector<*mut UsePosition> { (*this).positions_span }

    #[inline]
    pub unsafe fn top_level(this: *mut Self) -> *mut TopLevelLiveRange { (*this).top_level }

    #[inline]
    pub unsafe fn top_level_const(this: *const Self) -> *const TopLevelLiveRange { (*this).top_level }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self { (*this).next }

    #[inline]
    pub unsafe fn relative_id(this: *const Self) -> i32 { (*this).relative_id }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        DoubleEndedSplitVector::<UseInterval>::empty(&raw const (*this).intervals)
    }

    #[inline]
    pub unsafe fn representation(this: *const Self) -> MachineRepresentation {
        BitFieldMachineRepresentation0::decode_machine_representation((*this).bits)
    }

    #[inline]
    pub unsafe fn assigned_register(this: *const Self) -> i32 {
        BitFieldI32_8::decode_u32::<{ BitFieldI32_8::MASK_I32 }, { BIT_FIELD_SHIFT_8 }>((*this).bits)
    }

    #[inline]
    pub unsafe fn has_register_assigned(this: *const Self) -> bool {
        Self::assigned_register(this) != UNASSIGNED_REGISTER
    }

    #[inline]
    pub unsafe fn should_recombine(this: *const Self) -> bool {
        BitFieldBool6U32::decode::<{ BitFieldBool6U32::MASK_BOOL }>((*this).bits)
    }

    #[inline]
    pub unsafe fn set_recombine(this: *mut Self) {
        (*this).bits =
            BitFieldBool6U32::update::<{ BitFieldBool6U32::MASK_BOOL }, { BIT_FIELD_SHIFT_6 }, 0>((*this).bits, true);
    }

    #[inline]
    pub unsafe fn set_controlflow_hint(this: *mut Self, reg: i32) {
        (*this).bits = BitFieldU8_14::update::<
            { BitFieldU8_14::MASK_U8 },
            { BIT_FIELD_SHIFT_14 },
            { BitFieldU8_14::MAX },
        >((*this).bits, reg as u8);
    }

    #[inline]
    pub unsafe fn controlflow_hint(this: *const Self) -> i32 {
        BitFieldU8_14::decode_u32_2::<{ BitFieldU8_14::MASK_U8 }, { BIT_FIELD_SHIFT_14 }>((*this).bits) as i32
    }

    #[inline]
    pub unsafe fn register_from_control_flow(this: *mut Self, reg: *mut i32) -> bool {
        let hint = Self::controlflow_hint(this);
        if hint != UNASSIGNED_REGISTER {
            *reg = hint;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn spilled(this: *const Self) -> bool {
        BitFieldBool5U32::decode::<{ BitFieldBool5U32::MASK_BOOL }>((*this).bits)
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> LifetimePosition { (*this).start }

    #[inline]
    pub unsafe fn end(this: *const Self) -> LifetimePosition { (*this).end }

    #[inline]
    pub unsafe fn next_start(this: *const Self) -> LifetimePosition { (*this).next_start }

    #[inline]
    pub unsafe fn set_spilled(this: *mut Self, value: bool) {
        (*this).bits =
            BitFieldBool5U32::update::<{ BitFieldBool5U32::MASK_BOOL }, { BIT_FIELD_SHIFT_5 }, 0>((*this).bits, value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeOrdering {
    pub _empty: u8,
}

impl LiveRangeOrdering {
    #[inline]
    pub unsafe fn call(self, left: *const LiveRange, right: *const LiveRange) -> bool {
        LiveRange::start(left).lt(LiveRange::start(right))
    }
}

/// Bundle live ranges that are connected by phis and do not overlap. This tries
/// to restore some pre-SSA information and is used as a hint to allocate the
/// same spill slot or reuse the same register for connected live ranges.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeBundle {
    /// A flat set, sorted by `LiveRangeOrdering`.
    pub ranges: ZoneVector<*mut TopLevelLiveRange>,
    /// A flat set, sorted by their `start()` position.
    pub intervals: ZoneVector<UseInterval>,
    pub id: i32,
    pub reg: i32,
}

impl LiveRangeBundle {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, id: i32) -> Self {
        Self {
            ranges: ZoneVector::<*mut TopLevelLiveRange>::new(zone),
            intervals: ZoneVector::<UseInterval>::new(zone),
            id,
            reg: UNASSIGNED_REGISTER,
        }
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> i32 { (*this).id }

    #[inline]
    pub unsafe fn reg(this: *const Self) -> i32 { (*this).reg }

    #[inline]
    pub unsafe fn set_reg(this: *mut Self, reg: i32) { (*this).reg = reg; }
}

/// Register allocation splits LiveRanges so it can make more fine-grained
/// allocation and spilling decisions. The LiveRanges that belong to the same
/// virtual register form a linked-list, and the head of this list is a
/// TopLevelLiveRange.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopLevelLiveRange {
    /// Unique among children of the same virtual register.
    pub relative_id: i32,
    pub bits: u32,
    pub intervals: DoubleEndedSplitVector<UseInterval>,
    /// This is a view into the `positions` owned by the `TopLevelLiveRange`.
    /// This allows cheap splitting and merging of `LiveRange`s.
    pub positions_span: Vector<*mut UsePosition>,
    pub top_level: *mut TopLevelLiveRange,
    /// TODO(dlehmann): Remove linked list fully and instead use only the
    /// `TopLevelLiveRange::children` vector. This requires API changes to
    /// `split_at` and `attach_to_next`, as they need access to a vector iterator.
    pub next: *mut LiveRange,
    /// This is used as a cache in `first_search_interval_for_position`.
    pub current_interval: *mut UseInterval,
    /// This is used as a cache in `register_from_first_hint` during register
    /// allocation.
    pub current_hint_position_index: usize,
    /// Next interval start, relative to the current linear scan position.
    pub next_start: LifetimePosition,
    /// Just a cache for `start()` and `End()` that improves locality
    /// (i.e., one less pointer indirection).
    pub start: LifetimePosition,
    pub end: LifetimePosition,
    pub vreg: i32,
    pub last_child_id: i32,
    pub spill_start_index: i32,
    /// Correct value determined by spill_type()
    pub spill_operand: *mut InstructionOperand,
    pub spill_move_insertion_locations: *mut SpillMoveInsertionList,
    pub bundle: *mut LiveRangeBundle,
    pub positions: DoubleEndedSplitVector<*mut UsePosition>,
    /// This is a cache for the binary search in `get_child_covers`.
    /// The `LiveRange`s are sorted by their `start()` position.
    pub children: ZoneVector<*mut LiveRange>,
}

impl TopLevelLiveRange {
    #[inline(always)]
    pub unsafe fn spill_range(&self) -> *mut *mut SpillRange { &raw const self.spill_operand as *mut *mut SpillRange }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SlotUseKind {
    NoSlotUse,
    DeferredSlotUse,
    GeneralSlotUse,
}

/// Encodes whether a range is also available from a memory location:
///   NoSpillType: not available in memory location.
///   SpillOperand: computed in a memory location at range start.
///   SpillRange: copied (spilled) to memory location at the definition or
///                at the beginning of some later blocks.
///
/// Ranges either start out at SpillOperand, which is also their final
/// state, or NoSpillType. When spilled, a range ends up with SpillRange.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SpillType {
    NoSpillType,
    SpillOperand,
    SpillRange,
}

impl TopLevelLiveRange {
    #[inline]
    pub unsafe fn spill_start_index(this: *const Self) -> i32 { (*this).spill_start_index }

    #[inline]
    pub unsafe fn is_fixed(this: *const Self) -> bool { (*this).vreg < 0 }

    #[inline]
    pub unsafe fn is_deferred_fixed(this: *const Self) -> bool {
        BitFieldBool26::decode::<{ BitFieldBool26::MASK_BOOL }>((*this).bits)
    }

    #[inline]
    pub unsafe fn set_deferred_fixed(this: *mut Self) {
        (*this).bits =
            BitFieldBool26::update::<{ BitFieldBool26::MASK_BOOL }, { BIT_FIELD_SHIFT_26 }, 0>((*this).bits, true);
    }

    #[inline]
    pub unsafe fn is_phi(this: *const Self) -> bool {
        BitFieldBool22::decode::<{ BitFieldBool22::MASK_BOOL }>((*this).bits)
    }

    #[inline]
    pub unsafe fn set_is_phi(this: *mut Self, value: bool) {
        (*this).bits =
            BitFieldBool22::update::<{ BitFieldBool22::MASK_BOOL }, { BIT_FIELD_SHIFT_22 }, 0>((*this).bits, value);
    }

    #[inline]
    pub unsafe fn is_loop_phi(this: *const Self) -> bool {
        BitFieldBool23::decode::<{ BitFieldBool23::MASK_BOOL }>((*this).bits)
    }

    #[inline]
    pub unsafe fn set_is_loop_phi(this: *mut Self, value: bool) {
        (*this).bits =
            BitFieldBool23::update::<{ BitFieldBool23::MASK_BOOL }, { BIT_FIELD_SHIFT_23 }, 0>((*this).bits, value);
    }

    #[inline]
    pub unsafe fn spill_at_loop_header_not_beneficial(this: *const Self) -> bool {
        BitFieldBool27::decode::<{ BitFieldBool27::MASK_BOOL }>((*this).bits)
    }

    #[inline]
    pub unsafe fn set_spilling_at_loop_header_not_beneficial(this: *mut Self) {
        (*this).bits =
            BitFieldBool27::update::<{ BitFieldBool27::MASK_BOOL }, { BIT_FIELD_SHIFT_27 }, 0>((*this).bits, true);
    }
}

impl SlotUseKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn slot_use_kind(number: u32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl TopLevelLiveRange {
    #[inline]
    pub unsafe fn has_slot_use(this: *const Self) -> bool {
        Self::slot_use_kind(this) as i32 > SlotUseKind::NoSlotUse as i32
    }

    #[inline]
    pub unsafe fn has_non_deferred_slot_use(this: *const Self) -> bool {
        matches!(Self::slot_use_kind(this), SlotUseKind::GeneralSlotUse)
    }

    #[inline]
    pub unsafe fn register_slot_use(this: *mut Self, value: SlotUseKind) {
        (*this).bits = BitFieldSlotUseKind::update::<{ BitFieldSlotUseKind::MASK_SLOT_USE_KIND }, 0, 0>(
            (*this).bits,
            *max::<SlotUseKind>(&Self::slot_use_kind(this), &raw const value),
        );
    }
}

impl SpillType {
    #[inline(always)]
    pub const fn spill_type(number: u8) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl TopLevelLiveRange {
    #[inline]
    pub unsafe fn spill_type(this: *const Self) -> SpillType { BitFieldSpillType::decode_spill_type((*this).bits) }

    #[inline]
    pub unsafe fn get_spill_operand(this: *const Self) -> *mut InstructionOperand { (*this).spill_operand }

    #[inline]
    pub unsafe fn get_spill_range(this: *const Self) -> *mut SpillRange { *(*this).spill_range() }

    #[inline]
    pub unsafe fn has_no_spill_type(this: *const Self) -> bool {
        matches!(Self::spill_type(this), SpillType::NoSpillType)
    }

    #[inline]
    pub unsafe fn has_spill_operand(this: *const Self) -> bool {
        matches!(Self::spill_type(this), SpillType::SpillOperand)
    }

    #[inline]
    pub unsafe fn has_spill_range(this: *const Self) -> bool { matches!(Self::spill_type(this), SpillType::SpillRange) }

    #[inline]
    pub unsafe fn set_spill_start_index(this: *mut Self, start: i32) {
        (*this).spill_start_index = start.min((*this).spill_start_index);
    }

    #[inline]
    pub unsafe fn vreg(this: *const Self) -> i32 { (*this).vreg }

    #[inline]
    pub unsafe fn children(this: *const Self) -> *const ZoneVector<*mut LiveRange> { &raw const (*this).children }

    #[inline]
    pub unsafe fn get_next_child_id(this: *mut Self) -> i32 {
        (*this).last_child_id = (*this).last_child_id.wrapping_add(1);
        (*this).last_child_id
    }

    #[inline]
    pub unsafe fn has_spill_move_insertion_locations(this: *const Self) -> bool {
        !(*this).spill_move_insertion_locations.is_null()
    }

    #[inline]
    pub unsafe fn mark_has_preassigned_slot(this: *mut Self) {
        (*this).bits =
            BitFieldBool28::update::<{ BitFieldBool28::MASK_BOOL }, { BIT_FIELD_SHIFT_28 }, 0>((*this).bits, true);
    }

    #[inline]
    pub unsafe fn has_preassigned_slot(this: *const Self) -> bool {
        BitFieldBool28::decode::<{ BitFieldBool28::MASK_BOOL }>((*this).bits)
    }

    #[inline]
    pub unsafe fn get_bundle(this: *const Self) -> *mut LiveRangeBundle { (*this).bundle }

    #[inline]
    pub unsafe fn set_bundle(this: *mut Self, bundle: *mut LiveRangeBundle) { (*this).bundle = bundle; }

    #[inline]
    pub unsafe fn slot_use_kind(this: *const Self) -> SlotUseKind {
        BitFieldSlotUseKind::decode_slot_use_kind((*this).bits)
    }

    #[inline]
    pub unsafe fn set_spill_type(this: *mut Self, value: SpillType) {
        (*this).bits = BitFieldSpillType::update::<{ BitFieldSpillType::MASK_SPILL_TYPE }, 0, 0>((*this).bits, value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintableLiveRange {
    pub register_configuration: *const RegisterConfiguration,
    pub range: *const LiveRange,
}

/// Represent the spill operand of a LiveRange and its use intervals. After
/// register allocation, disjoint spill ranges are merged and they get assigned
/// the same spill slot by OperandAssigner::assign_spill_slots().
/// TODO(dlehmann): `SpillRange`s seem awefully similar to `LiveRangeBundle`s,
/// especially since both store `ranges` and `intervals` and check for
/// intersection in exactly the same way. I wonder if we can merge those two
/// concepts and save a bunch of memory by not storing ranges and intervals
/// twice.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpillRange {
    pub ranges: ZoneVector<*mut TopLevelLiveRange>,
    /// A flat set, sorted by their `start()` position.
    pub intervals: ZoneVector<UseInterval>,
    pub assigned_slot: i32,
    pub byte_width: i32,
}

impl SpillRange {
    pub const UNASSIGNED_SLOT: i32 = -1;

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        ZoneVector::<*mut TopLevelLiveRange>::empty(&raw const (*this).ranges)
    }

    #[inline]
    pub unsafe fn has_slot(this: *const Self) -> bool { (*this).assigned_slot != Self::UNASSIGNED_SLOT }

    #[inline]
    pub unsafe fn set_assigned_slot(this: *mut Self, index: i32) { (*this).assigned_slot = index; }

    #[inline]
    pub unsafe fn assigned_slot(this: *const Self) -> i32 { (*this).assigned_slot }

    /// Spill slots can be 4, 8, or 16 bytes wide.
    #[inline]
    pub unsafe fn byte_width(this: *const Self) -> i32 { (*this).byte_width }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstraintBuilder {
    pub data: *mut RegisterAllocationData,
}

impl ConstraintBuilder {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut InstructionSequence { RegisterAllocationData::code(Self::data(this)) }

    #[inline]
    pub unsafe fn allocation_zone(this: *const Self) -> *mut Zone {
        RegisterAllocationData::allocation_zone(Self::data(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeBuilder {
    pub data: *mut RegisterAllocationData,
    pub phi_hints: ZoneMapUsePosition,
}

impl LiveRangeBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneMapUsePosition::destroy(&raw mut (*this).phi_hints); }

    pub const NUMBER_OF_FIXED_RANGES_PER_REGISTER: i32 = RegisterAllocationData::NUMBER_OF_FIXED_RANGES_PER_REGISTER;

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut InstructionSequence { RegisterAllocationData::code(Self::data(this)) }

    #[inline]
    pub unsafe fn allocation_zone(this: *const Self) -> *mut Zone {
        RegisterAllocationData::allocation_zone(Self::data(this))
    }

    #[inline]
    pub unsafe fn config(this: *const Self) -> *const RegisterConfiguration {
        RegisterAllocationData::config(Self::data(this))
    }

    #[inline]
    pub unsafe fn live_in_sets(this: *const Self) -> *mut ZoneVector<*mut SparseBitVector> {
        RegisterAllocationData::live_in_sets(Self::data(this))
    }

    #[inline]
    pub unsafe fn fixed_live_range_id(index: i32) -> i32 { index.wrapping_neg().wrapping_sub(1) }

    #[inline]
    pub unsafe fn new_use_position(this: *mut Self, pos: LifetimePosition) -> *mut UsePosition {
        Self::new_use_position_with_operand(
            this,
            pos,
            std::ptr::null_mut::<InstructionOperand>(),
            std::ptr::null_mut::<rt::c_void>(),
            UsePositionHintType::None,
        )
    }

    #[inline]
    pub unsafe fn define(
        this: *mut Self,
        position: LifetimePosition,
        operand: *mut InstructionOperand,
        in_deferred: bool,
    ) {
        Self::define_void(
            this,
            position,
            operand,
            std::ptr::null_mut::<rt::c_void>(),
            UsePositionHintType::None,
            in_deferred,
        );
    }

    #[inline]
    pub unsafe fn use_(
        this: *mut Self,
        block_start: LifetimePosition,
        position: LifetimePosition,
        operand: *mut InstructionOperand,
        in_deferred: bool,
    ) {
        Self::use_void(
            this,
            block_start,
            position,
            operand,
            std::ptr::null_mut::<rt::c_void>(),
            UsePositionHintType::None,
            in_deferred,
        );
    }
}

impl rt::Destroy for LiveRangeBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveRangeBuilder) { LiveRangeBuilder::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BundleBuilder {
    pub data: *mut RegisterAllocationData,
    pub next_bundle_id: i32,
}

impl BundleBuilder {
    #[inline]
    pub unsafe fn new(data: *mut RegisterAllocationData) -> Self { Self { data, next_bundle_id: 0 } }

    #[inline]
    pub unsafe fn data(self) -> *mut RegisterAllocationData { self.data }

    #[inline]
    pub unsafe fn code(self) -> *mut InstructionSequence { RegisterAllocationData::code(self.data) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocator {
    pub data: *mut RegisterAllocationData,
    pub mode: RegisterKind,
    pub num_registers: i32,
    pub num_allocatable_registers: i32,
    pub allocatable_register_codes: *const i32,
    pub check_fp_aliasing: bool,
}

impl RegisterAllocator {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut InstructionSequence { RegisterAllocationData::code(Self::data(this)) }

    #[inline]
    pub unsafe fn mode(this: *const Self) -> RegisterKind { (*this).mode }

    #[inline]
    pub unsafe fn num_registers(this: *const Self) -> i32 { (*this).num_registers }

    #[inline]
    pub unsafe fn num_allocatable_registers(this: *const Self) -> i32 { (*this).num_allocatable_registers }

    #[inline]
    pub unsafe fn allocatable_register_codes(this: *const Self) -> *const i32 { (*this).allocatable_register_codes }

    /// Returns true iff. we must check float register aliasing.
    #[inline]
    pub unsafe fn check_fp_aliasing(this: *const Self) -> bool { (*this).check_fp_aliasing }

    #[inline]
    pub unsafe fn allocation_zone(this: *const Self) -> *mut Zone {
        RegisterAllocationData::allocation_zone(Self::data(this))
    }

    #[inline]
    pub unsafe fn can_process_range(this: *const Self, range: *mut LiveRange) -> bool {
        !range.is_null() && !LiveRange::is_empty(range) && LiveRange::kind(range) == Self::mode(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator {
    pub base: RegisterAllocator,
    pub unhandled_live_ranges: ZoneMultiset,
    pub active_live_ranges: ZoneVector<*mut LiveRange>,
    pub inactive_live_ranges: ZoneVector<ZoneVector<*mut LiveRange>>,
    /// Approximate at what position the set of ranges will change next.
    /// Used to avoid scanning for updates even if none are present.
    pub next_active_ranges_change: LifetimePosition,
    pub next_inactive_ranges_change: LifetimePosition,
}

impl LinearScanAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneMultiset::destroy(&raw mut (*this).unhandled_live_ranges); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnhandledLiveRangeOrdering {
    pub _empty: u8,
}

impl UnhandledLiveRangeOrdering {
    #[inline]
    pub unsafe fn call(self, a: *const LiveRange, b: *const LiveRange) -> bool {
        LiveRange::should_be_allocated_before(a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InactiveLiveRangeOrdering {
    pub _empty: u8,
}

impl InactiveLiveRangeOrdering {
    #[inline]
    pub unsafe fn call(self, a: *const LiveRange, b: *const LiveRange) -> bool {
        LiveRange::next_start(a).lt(LiveRange::next_start(b))
    }
}

impl LinearScanAllocator {
    #[inline]
    pub unsafe fn unhandled_live_ranges(this: *mut Self) -> *mut ZoneMultiset { &raw mut (*this).unhandled_live_ranges }

    #[inline]
    pub unsafe fn active_live_ranges(this: *mut Self) -> *mut ZoneVector<*mut LiveRange> {
        &raw mut (*this).active_live_ranges
    }

    #[inline]
    pub unsafe fn inactive_live_ranges(this: *mut Self, reg: i32) -> *mut ZoneVector<*mut LiveRange> {
        ZoneVector::<ZoneVector<*mut LiveRange>>::index(&raw mut (*this).inactive_live_ranges, reg as usize)
    }
}

impl rt::Destroy for LinearScanAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut LinearScanAllocator) { LinearScanAllocator::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandAssigner {
    pub data: *mut RegisterAllocationData,
}

impl OperandAssigner {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReferenceMapPopulator {
    pub data: *mut RegisterAllocationData,
}

impl ReferenceMapPopulator {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data }
}

/// Insert moves of the form
///
///          Operand(child(k+1)) = Operand(child_k)
///
/// where child_k and child(k+1) are consecutive children of a range (so
/// child_k->next() == child(k+1)), and Operand(...) refers to the
/// assigned operand, be it a register or a slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeConnector {
    pub data: *mut RegisterAllocationData,
}

impl LiveRangeConnector {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut RegisterAllocationData { (*this).data }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *mut InstructionSequence { RegisterAllocationData::code(Self::data(this)) }

    #[inline]
    pub unsafe fn code_zone(this: *const Self) -> *mut Zone { InstructionSequence::zone(Self::code(this)) }
}

macro_rules! trace {
    ($a:expr, $a_2:expr, $a_3:expr, $a_4:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_TURBO_ALLOC.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!($a_2, $a_3, $a_4));
        }
    };
    ($a:expr, $a_2:expr, $a_3:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_TURBO_ALLOC.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!($a_2, $a_3));
        }
    };
    ($a:expr, $a_2:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_TURBO_ALLOC.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!($a_2));
        }
    };
    ($a:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_TURBO_ALLOC.to_bool() {
            crate::src::utils::utils::print_f($a, rt::va!());
        }
    };
}
pub(crate) use trace;

pub const FLOAT32_BIT: i32 = 131072;

pub const SIMD128_BIT: i32 = 524288;

pub unsafe fn get_containing_loop(
    sequence: *const InstructionSequence,
    block: *const InstructionBlock,
) -> *const InstructionBlock {
    let index = InstructionBlock::loop_header(block);
    if !index.is_valid() {
        return std::ptr::null::<InstructionBlock>();
    }
    InstructionSequence::instruction_block_at_const(sequence, index)
}

pub unsafe fn get_instruction_block(
    code: *const InstructionSequence,
    pos: LifetimePosition,
) -> *const InstructionBlock {
    InstructionSequence::get_instruction_block(code, pos.to_instruction_index())
}

pub unsafe fn get_last_instruction(code: *mut InstructionSequence, block: *const InstructionBlock) -> *mut Instruction {
    InstructionSequence::instruction_at(code, InstructionBlock::last_instruction_index(block))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedInsertionMapCompare {
    pub _empty: u8,
}

impl DelayedInsertionMapCompare {
    #[inline]
    pub unsafe fn call(
        self,
        a: pair<*mut ParallelMove, InstructionOperand>,
        b: pair<*mut ParallelMove, InstructionOperand>,
    ) -> bool {
        if a.first == b.first {
            return a.second.compare(b.second);
        }
        a.first < b.first
    }
}

impl UsePosition {
    pub unsafe fn construct(
        this: *mut Self,
        pos: LifetimePosition,
        operand: *mut InstructionOperand,
        hint: *mut rt::c_void,
        hint_type: UsePositionHintType,
    ) {
        (*this).operand = operand;
        (*this).hint = hint;
        (*this).pos = pos;
        (*this).flags = 0;
        let mut register_beneficial = true;
        let mut type_ = UsePositionType::RegisterOrSlot;
        if !(*this).operand.is_null() && (*(*this).operand).is_unallocated() {
            let unalloc = UnallocatedOperand::cast((*this).operand) as *const UnallocatedOperand;
            if (*unalloc).has_register_policy() {
                type_ = UsePositionType::RequiresRegister;
            } else if (*unalloc).has_slot_policy() {
                type_ = UsePositionType::RequiresSlot;
                register_beneficial = false;
            } else if (*unalloc).has_register_or_slot_or_constant_policy() {
                type_ = UsePositionType::RegisterOrSlotOrConstant;
                register_beneficial = false;
            } else {
                register_beneficial = !(*unalloc).has_register_or_slot_policy();
            }
        }
        (*this).flags = BitFieldUsePositionType::encode_use_position_type(type_)
            | BitFieldUsePositionHintType::encode_use_position_hint_type(hint_type)
            | BitFieldBool5U32::encode_bool::<{ BIT_FIELD_SHIFT_5 }>(register_beneficial)
            | BitFieldI32_6::encode_i32::<{ BitFieldI32_6::MAX }, { BIT_FIELD_SHIFT_6 }>(UNASSIGNED_REGISTER);
    }

    pub unsafe fn has_hint(this: *const Self) -> bool {
        let mut hint_register: i32 = 0;
        Self::hint_register(this, &raw mut hint_register)
    }

    pub unsafe fn hint_register(this: *const Self, register_code: *mut i32) -> bool {
        if (*this).hint.is_null() {
            return false;
        }
        match BitFieldUsePositionHintType::decode_use_position_hint_type((*this).flags) {
            UsePositionHintType::None | UsePositionHintType::Unresolved => false,
            UsePositionHintType::UsePos => {
                let use_pos = (*this).hint as *mut Self;
                let assigned_register =
                    BitFieldI32_6::decode_u32::<{ BitFieldI32_6::MASK_I32 }, { BIT_FIELD_SHIFT_6 }>((*use_pos).flags);
                if assigned_register == UNASSIGNED_REGISTER {
                    return false;
                }
                *register_code = assigned_register;
                true
            }
            UsePositionHintType::Operand => {
                let operand = (*this).hint as *mut InstructionOperand;
                *register_code = (*LocationOperand::cast(operand)).register_code();
                true
            }
            UsePositionHintType::Phi => {
                let phi = (*this).hint as *mut PhiMapValue;
                let assigned_register = PhiMapValue::assigned_register(phi);
                if assigned_register == UNASSIGNED_REGISTER {
                    return false;
                }
                *register_code = assigned_register;
                true
            }
        }
    }

    pub unsafe fn hint_type_for_operand(op: *const InstructionOperand) -> UsePositionHintType {
        match (*op).kind() {
            InstructionOperandKind::CONSTANT | InstructionOperandKind::IMMEDIATE => return UsePositionHintType::None,
            InstructionOperandKind::UNALLOCATED => return UsePositionHintType::Unresolved,
            InstructionOperandKind::ALLOCATED => {
                if InstructionOperand::is_register(op) || InstructionOperand::is_fp_register(op) {
                    return UsePositionHintType::Operand;
                } else {
                    return UsePositionHintType::None;
                }
            }
            InstructionOperandKind::PENDING | InstructionOperandKind::INVALID => {}
        }
        unreachable!()
    }

    pub unsafe fn resolve_hint(this: *mut Self, use_pos: *mut Self) {
        if !matches!(
            BitFieldUsePositionHintType::decode_use_position_hint_type((*this).flags),
            UsePositionHintType::Unresolved
        ) {
            return;
        }
        (*this).hint = use_pos as *mut rt::c_void;
        (*this).flags = BitFieldUsePositionHintType::update::<
            { BitFieldUsePositionHintType::MASK_USE_POSITION_HINT_TYPE },
            0,
            0,
        >((*this).flags, UsePositionHintType::UsePos);
    }
}

impl LifetimePosition {
    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn print(this: *const Self) {
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            basic_ostream::shl(shl_4::<StdoutStream, Self>(t.live(), *this) as *mut basic_ostream, Some(endl));
        }
    }
}

impl LiveRange {
    pub unsafe fn construct(
        this: *mut Self,
        relative_id: i32,
        rep: MachineRepresentation,
        top_level: *mut TopLevelLiveRange,
    ) {
        (*this).relative_id = relative_id;
        (*this).bits = 0;
        (*this).intervals = DoubleEndedSplitVector::<UseInterval>::new();
        (*this).positions_span = Vector::<*mut UsePosition>::new();
        (*this).top_level = top_level;
        (*this).next = std::ptr::null_mut::<Self>();
        (*this).current_interval = DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals);
        (*this).current_hint_position_index = 0;
        (*this).next_start = LifetimePosition::new();
        (*this).start = LifetimePosition::new();
        (*this).end = LifetimePosition::new();
        (*this).bits = BitFieldI32_8::encode_i32::<{ BitFieldI32_8::MAX }, { BIT_FIELD_SHIFT_8 }>(UNASSIGNED_REGISTER)
            | BitFieldMachineRepresentation0::encode_machine_representation(rep)
            | BitFieldU8_14::encode_u8_2::<{ BitFieldU8_14::MAX }, { BIT_FIELD_SHIFT_14 }>(UNASSIGNED_REGISTER as u8);
    }

    pub unsafe fn set_assigned_register(this: *mut Self, reg: i32) {
        (*this).bits = BitFieldI32_8::update_u32_i32::<
            { BitFieldI32_8::MASK_I32 },
            { BitFieldI32_8::MAX },
            { BIT_FIELD_SHIFT_8 },
        >((*this).bits, reg);
    }

    pub unsafe fn attach_to_next(this: *mut Self, zone: *mut Zone) {
        // Update cache for `TopLevelLiveRange::get_child_covers()`.
        let children = &raw mut (*Self::top_level(this)).children;
        ZoneVector::<*mut Self>::erase(
            children,
            lower_bound_with_comp_ptr::<*mut Self, *mut Self, LiveRangeOrdering>(
                ZoneVector::<*mut Self>::begin(children),
                ZoneVector::<*mut Self>::end(children),
                &raw const (*this).next,
                rt::zeroed!(LiveRangeOrdering),
            ),
        );
        // Merge use intervals.
        DoubleEndedSplitVector::<UseInterval>::append(&raw mut (*this).intervals, zone, (*(*this).next).intervals);
        // `start` doesn't change.
        (*this).end = (*(*this).next).end;
        // Merge use positions.
        let _cmp =
            cmp_eq_impl_ptr_6::<*mut UsePosition>((*this).positions_span.end(), (*(*this).next).positions_span.begin());
        rt::check!(_cmp, v8_fatal, c"positions_span_.end() == next_->positions_span_.begin()");
        (*this).positions_span = vector_of_with_size::<*mut *mut UsePosition, Vector<*mut UsePosition>>(
            (*this).positions_span.begin(),
            (*this).positions_span.size().wrapping_add((*(*this).next).positions_span.size()),
        );
        // Join linked lists of live ranges.
        let old_next = (*this).next;
        (*this).next = (*(*this).next).next;
        (*old_next).next = std::ptr::null_mut::<Self>();
    }

    pub unsafe fn unspill(this: *mut Self) {
        Self::set_spilled(this, false);
        (*this).bits = BitFieldI32_8::update_u32_i32::<
            { BitFieldI32_8::MASK_I32 },
            { BitFieldI32_8::MAX },
            { BIT_FIELD_SHIFT_8 },
        >((*this).bits, UNASSIGNED_REGISTER);
    }

    pub unsafe fn spill(this: *mut Self) {
        Self::set_spilled(this, true);
        (*this).bits = BitFieldI32_8::update_u32_i32::<
            { BitFieldI32_8::MASK_I32 },
            { BitFieldI32_8::MAX },
            { BIT_FIELD_SHIFT_8 },
        >((*this).bits, UNASSIGNED_REGISTER);
    }

    pub unsafe fn kind(this: *const Self) -> RegisterKind {
        if matches!(FP_ALIASING, AliasingKind::Independent) && is_simd128(Self::representation(this)) {
            RegisterKind::Simd128
        } else if is_floating_point(Self::representation(this)) {
            RegisterKind::Double
        } else {
            RegisterKind::General
        }
    }

    /// Returns false when no register is hinted, otherwise sets register_index.
    /// Uses {current_hint_position_index} as a cache, and tries to update it.
    pub unsafe fn register_from_first_hint(this: *mut Self, register_index: *mut i32) -> bool {
        if (*this).current_hint_position_index == (*this).positions_span.size() {
            return false;
        }
        let mut needs_revisit = false;
        let mut pos_it = (*this).positions_span.begin().add((*this).current_hint_position_index);
        while pos_it != (*this).positions_span.end() {
            if UsePosition::hint_register(*pos_it, register_index) {
                break;
            }
            // Phi and use position hints can be assigned during allocation which
            // would invalidate the cached hint position. Make sure we revisit them.
            needs_revisit = needs_revisit
                || matches!(UsePosition::hint_type(*pos_it), UsePositionHintType::Phi)
                || matches!(UsePosition::hint_type(*pos_it), UsePositionHintType::UsePos);
            pos_it = pos_it.add(1);
        }
        if !needs_revisit {
            (*this).current_hint_position_index =
                distance::<*mut *mut UsePosition>((*this).positions_span.begin(), pos_it) as usize;
        }
        pos_it != (*this).positions_span.end()
    }

    /// Returns use position in this live range that follows both start
    /// and last processed use position.
    pub unsafe fn next_use_position(this: *const Self, start: LifetimePosition) -> *const *mut UsePosition {
        lower_bound_with_comp::<*const *mut UsePosition, LifetimePosition, NextUsePositionClosure>(
            (*this).positions_span.cbegin(),
            (*this).positions_span.cend(),
            &raw const start,
            NextUsePositionClosure { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NextUsePositionClosure {
    pub _empty: u8,
}

impl NextUsePositionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, use_: *mut UsePosition, start: LifetimePosition) -> bool {
        UsePosition::pos(use_).lt(start)
    }
}

impl Call<*mut UsePosition, LifetimePosition, bool> for NextUsePositionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, use_: *mut UsePosition, start: LifetimePosition) -> bool {
        NextUsePositionClosure::call(this, use_, start)
    }
}

impl LiveRange {
    /// Returns use position for which register is beneficial in this live
    /// range and which follows both start and last processed use position
    pub unsafe fn next_use_position_register_is_beneficial(
        this: *const Self,
        start: LifetimePosition,
    ) -> *mut UsePosition {
        let use_pos_it = find_if_use_position::<NextUsePositionRegisterIsBeneficialClosure>(
            Self::next_use_position(this, start),
            (*this).positions_span.cend(),
            NextUsePositionRegisterIsBeneficialClosure { _empty: 0 },
        );
        if use_pos_it == (*this).positions_span.cend() { std::ptr::null_mut::<UsePosition>() } else { *use_pos_it }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NextUsePositionRegisterIsBeneficialClosure {
    pub _empty: u8,
}

impl NextUsePositionRegisterIsBeneficialClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pos: *const UsePosition) -> bool { UsePosition::register_is_beneficial(pos) }
}

impl builder::Call<UsePosition> for NextUsePositionRegisterIsBeneficialClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, pos: *const UsePosition) -> bool {
        NextUsePositionRegisterIsBeneficialClosure::call(this, pos)
    }
}

impl LiveRange {
    /// Returns lifetime position for which register is beneficial in this live
    /// range and which follows both start and last processed use position.
    pub unsafe fn next_lifetime_position_register_is_beneficial(
        this: *const Self,
        start: *const LifetimePosition,
    ) -> LifetimePosition {
        let next_use = Self::next_use_position_register_is_beneficial(this, *start);
        if next_use.is_null() {
            return Self::end(this);
        }
        UsePosition::pos(next_use)
    }

    /// Returns use position for which spilling is detrimental in this live
    /// range and which follows both start and last processed use position
    pub unsafe fn next_use_position_spill_detrimental(this: *const Self, start: LifetimePosition) -> *mut UsePosition {
        let use_pos_it = find_if_use_position::<NextUsePositionSpillDetrimentalClosure>(
            Self::next_use_position(this, start),
            (*this).positions_span.cend(),
            NextUsePositionSpillDetrimentalClosure { _empty: 0 },
        );
        if use_pos_it == (*this).positions_span.cend() { std::ptr::null_mut::<UsePosition>() } else { *use_pos_it }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NextUsePositionSpillDetrimentalClosure {
    pub _empty: u8,
}

impl NextUsePositionSpillDetrimentalClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pos: *const UsePosition) -> bool {
        matches!(UsePosition::type_(pos), UsePositionType::RequiresRegister) || UsePosition::spill_detrimental(pos)
    }
}

impl builder::Call<UsePosition> for NextUsePositionSpillDetrimentalClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, pos: *const UsePosition) -> bool {
        NextUsePositionSpillDetrimentalClosure::call(this, pos)
    }
}

impl LiveRange {
    /// Returns use position for which register is required in this live
    /// range and which follows both start and last processed use position
    pub unsafe fn next_register_position(this: *const Self, start: LifetimePosition) -> *mut UsePosition {
        let use_pos_it = find_if_use_position::<NextRegisterPositionClosure>(
            Self::next_use_position(this, start),
            (*this).positions_span.cend(),
            NextRegisterPositionClosure { _empty: 0 },
        );
        if use_pos_it == (*this).positions_span.cend() { std::ptr::null_mut::<UsePosition>() } else { *use_pos_it }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NextRegisterPositionClosure {
    pub _empty: u8,
}

impl NextRegisterPositionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pos: *const UsePosition) -> bool {
        matches!(UsePosition::type_(pos), UsePositionType::RequiresRegister)
    }
}

impl builder::Call<UsePosition> for NextRegisterPositionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, pos: *const UsePosition) -> bool { NextRegisterPositionClosure::call(this, pos) }
}

impl LiveRange {
    /// Can this live range be spilled at this position.
    pub unsafe fn can_be_spilled(this: *const Self, pos: LifetimePosition) -> bool {
        // We cannot spill a live range that has a use requiring a register
        // at the current or the immediate next position.
        let use_pos = Self::next_register_position(this, pos);
        if use_pos.is_null() {
            return true;
        }
        UsePosition::pos(use_pos).gt(pos.next_start().end())
    }

    pub unsafe fn is_top_level(this: *const Self) -> bool { (*this).top_level as *const Self == this }

    pub unsafe fn get_assigned_operand(this: *const Self) -> InstructionOperand {
        if Self::has_register_assigned(this) {
            return AllocatedOperand::new(
                LocationKind::REGISTER,
                Self::representation(this),
                Self::assigned_register(this),
            )
            .base
            .base;
        }
        if TopLevelLiveRange::has_spill_operand(Self::top_level_const(this)) {
            let op = TopLevelLiveRange::get_spill_operand(Self::top_level_const(this));
            return *op;
        }
        TopLevelLiveRange::get_spill_range_operand(Self::top_level_const(this)).base.base
    }

    pub unsafe fn first_search_interval_for_position(this: *mut Self, position: LifetimePosition) -> *mut UseInterval {
        if (*(*this).current_interval).start().gt(position) {
            (*this).current_interval =
                lower_bound_with_comp::<*mut UseInterval, LifetimePosition, FirstSearchIntervalForPositionClosure>(
                    DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals),
                    DoubleEndedSplitVector::<UseInterval>::end(&raw mut (*this).intervals),
                    &raw const position,
                    FirstSearchIntervalForPositionClosure { _empty: 0 },
                );
        }
        (*this).current_interval
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstSearchIntervalForPositionClosure {
    pub _empty: u8,
}

impl FirstSearchIntervalForPositionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, interval: UseInterval, position: LifetimePosition) -> bool {
        interval.end().lt(position)
    }
}

impl Call<UseInterval, LifetimePosition, bool> for FirstSearchIntervalForPositionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, interval: UseInterval, position: LifetimePosition) -> bool {
        FirstSearchIntervalForPositionClosure::call(this, interval, position)
    }
}

impl LiveRange {
    pub unsafe fn advance_last_processed_marker(
        this: *mut Self,
        to_start_of: *mut UseInterval,
        but_not_past: LifetimePosition,
    ) {
        if (*to_start_of).start().gt(but_not_past) {
            return;
        }
        if (*to_start_of).start().gt((*(*this).current_interval).start()) {
            (*this).current_interval = to_start_of;
        }
    }

    /// Splits this live range and links the resulting ranges together.
    /// Returns the child, which starts at position.
    /// All uses following the given position will be moved from this
    /// live range to the result live range.
    /// The current range will terminate at position, while result will start from
    /// position.
    pub unsafe fn split_at(this: *mut Self, position: LifetimePosition, zone: *mut Zone) -> *mut Self {
        let _cmp = cmp_lt_impl(Self::start(this), position);
        rt::check!(_cmp, v8_fatal, c"Start() < position");
        let _cmp = cmp_gt_impl(Self::end(this), position);
        rt::check!(_cmp, v8_fatal, c"End() > position");
        let new_id = TopLevelLiveRange::get_next_child_id(Self::top_level(this));
        let result = Zone::make_live_range(zone, new_id, Self::representation(this), Self::top_level(this));
        // Partition original use intervals to the two live ranges.

        // Find the first interval that ends after the position. (This either needs
        // to be split or completely belongs to the split-off LiveRange.)
        let mut split_interval = upper_bound_with_comp::<*mut UseInterval, LifetimePosition, LiveRangeSplitAtClosure>(
            DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals),
            DoubleEndedSplitVector::<UseInterval>::end(&raw mut (*this).intervals),
            &raw const position,
            LiveRangeSplitAtClosure { _empty: 0 },
        );
        let mut split_at_start = false;
        if (*split_interval).start().eq(position) {
            split_at_start = true;
        } else if UseInterval::contains(split_interval, position) {
            let new_interval = UseInterval::split_at(split_interval, position);
            split_interval = DoubleEndedSplitVector::<UseInterval>::insert::<{ GrowthDirection::FrontOrBack as u32 }>(
                &raw mut (*this).intervals,
                zone,
                split_interval.add(1),
                &raw const new_interval,
            );
        }
        (*result).intervals =
            DoubleEndedSplitVector::<UseInterval>::split_at(&raw mut (*this).intervals, split_interval);
        (*result).start = (*DoubleEndedSplitVector::<UseInterval>::front(&raw mut (*result).intervals)).start();
        (*result).end = (*this).end;
        (*this).end = (*DoubleEndedSplitVector::<UseInterval>::back(&raw mut (*this).intervals)).end();
        // Partition use positions.
        let split_position_it: *mut *mut UsePosition = if split_at_start {
            // The split position coincides with the beginning of a use interval
            // (the end of a lifetime hole). Use at this position should be attributed
            // to the split child because split child owns use interval covering it.
            lower_bound_with_comp::<*mut *mut UsePosition, LifetimePosition, LiveRangeSplitAtClosure_2>(
                (*this).positions_span.begin(),
                (*this).positions_span.end(),
                &raw const position,
                LiveRangeSplitAtClosure_2 { _empty: 0 },
            )
        } else {
            lower_bound_with_comp::<*mut *mut UsePosition, LifetimePosition, LiveRangeSplitAtClosure_3>(
                (*this).positions_span.begin(),
                (*this).positions_span.end(),
                &raw const position,
                LiveRangeSplitAtClosure_3 { _empty: 0 },
            )
        };
        let result_size = distance::<*mut *mut UsePosition>(split_position_it, (*this).positions_span.end()) as usize;
        (*result).positions_span =
            vector_of_with_size::<*mut *mut UsePosition, Vector<*mut UsePosition>>(split_position_it, result_size);
        Vector::<*mut UsePosition>::truncate(
            &raw mut (*this).positions_span,
            (*this).positions_span.size().wrapping_sub(result_size),
        );
        // Update or discard cached iteration state to make sure it does not point
        // to use positions and intervals that no longer belong to this live range.
        if (*this).current_hint_position_index >= (*this).positions_span.size() {
            (*result).current_hint_position_index =
                (*this).current_hint_position_index.wrapping_sub((*this).positions_span.size());
            (*this).current_hint_position_index = 0;
        }
        (*this).current_interval = DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals);
        (*result).current_interval = DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*result).intervals);
        (*result).top_level = Self::top_level(this);
        (*result).next = (*this).next;
        (*this).next = result;
        // Update cache for `TopLevelLiveRange::get_child_covers()`.
        let children = &raw mut (*Self::top_level(this)).children;
        ZoneVector::<*mut Self>::insert_ptr_3(
            children,
            upper_bound_with_comp::<*mut *mut Self, *mut Self, LiveRangeOrdering>(
                ZoneVector::<*mut Self>::begin(children),
                ZoneVector::<*mut Self>::end(children),
                &raw const result,
                rt::zeroed!(LiveRangeOrdering),
            ),
            1,
            &raw const result,
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeSplitAtClosure {
    pub _empty: u8,
}

impl LiveRangeSplitAtClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, position: LifetimePosition, interval: UseInterval) -> bool {
        position.lt(interval.end())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeSplitAtClosure_2 {
    pub _empty: u8,
}

impl LiveRangeSplitAtClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, use_pos: *const UsePosition, pos: LifetimePosition) -> bool {
        UsePosition::pos(use_pos).lt(pos)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeSplitAtClosure_3 {
    pub _empty: u8,
}

impl LiveRangeSplitAtClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, use_pos: *const UsePosition, pos: LifetimePosition) -> bool {
        UsePosition::pos(use_pos).le(pos)
    }
}

impl Call<LifetimePosition, UseInterval, bool> for LiveRangeSplitAtClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, position: LifetimePosition, interval: UseInterval) -> bool {
        LiveRangeSplitAtClosure::call(this, position, interval)
    }
}

impl Call<*const UsePosition, LifetimePosition, bool> for LiveRangeSplitAtClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, use_pos: *const UsePosition, pos: LifetimePosition) -> bool {
        LiveRangeSplitAtClosure_2::call(this, use_pos, pos)
    }
}

impl Call<*const UsePosition, LifetimePosition, bool> for LiveRangeSplitAtClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, use_pos: *const UsePosition, pos: LifetimePosition) -> bool {
        LiveRangeSplitAtClosure_3::call(this, use_pos, pos)
    }
}

impl LiveRange {
    pub unsafe fn convert_uses_to_operand(
        this: *mut Self,
        op: *const InstructionOperand,
        spill_op: *const InstructionOperand,
    ) {
        for pos in rt::values((*this).positions_span.begin(), (*this).positions_span.end()) {
            if !UsePosition::has_operand(pos) {
                continue;
            }
            match UsePosition::type_(pos) {
                UsePositionType::RequiresSlot => {
                    InstructionOperand::replace_with(UsePosition::operand(pos), spill_op);
                }
                UsePositionType::RequiresRegister
                | UsePositionType::RegisterOrSlot
                | UsePositionType::RegisterOrSlotOrConstant => {
                    InstructionOperand::replace_with(UsePosition::operand(pos), op);
                }
            }
        }
    }

    /// This implements an ordering on live ranges so that they are ordered by their
    /// start positions.  This is needed for the correctness of the register
    /// allocation algorithm.  If two live ranges start at the same offset then there
    /// is a tie breaker based on where the value is first used.  This part of the
    /// ordering is merely a heuristic.
    pub unsafe fn should_be_allocated_before(this: *const Self, other: *const Self) -> bool {
        let start = Self::start(this);
        let other_start = Self::start(other);
        if start.eq(other_start) {
            // Prefer register that has a controlflow hint to make sure it gets
            // allocated first. This allows the control flow aware alloction to
            // just put ranges back into the queue without other ranges interfering.
            if Self::controlflow_hint(this) < Self::controlflow_hint(other) {
                return true;
            }
            // The other has a smaller hint.
            if Self::controlflow_hint(this) > Self::controlflow_hint(other) {
                return false;
            }
            // Both have the same hint or no hint at all. Use first use position.
            // To make the order total, handle the case where both positions are null.
            if (*this).positions_span.empty() && (*other).positions_span.empty() {
                return TopLevelLiveRange::vreg(Self::top_level_const(this))
                    < TopLevelLiveRange::vreg(Self::top_level_const(other));
            }
            if (*this).positions_span.empty() {
                return false;
            }
            if (*other).positions_span.empty() {
                return true;
            }
            let pos = *(*this).positions_span.front();
            let other_pos = *(*other).positions_span.front();
            // To make the order total, handle the case where both positions are equal.
            if UsePosition::pos(pos).eq(UsePosition::pos(other_pos)) {
                return TopLevelLiveRange::vreg(Self::top_level_const(this))
                    < TopLevelLiveRange::vreg(Self::top_level_const(other));
            }
            return UsePosition::pos(pos).lt(UsePosition::pos(other_pos));
        }
        start.lt(other_start)
    }

    pub unsafe fn set_use_hints(this: *mut Self, register_index: i32) {
        for pos in rt::values((*this).positions_span.begin(), (*this).positions_span.end()) {
            if !UsePosition::has_operand(pos) {
                continue;
            }
            match UsePosition::type_(pos) {
                UsePositionType::RequiresSlot => {}
                UsePositionType::RequiresRegister
                | UsePositionType::RegisterOrSlot
                | UsePositionType::RegisterOrSlotOrConstant => {
                    UsePosition::set_assigned_register(pos, register_index);
                }
            }
        }
    }

    pub unsafe fn can_cover(this: *const Self, position: LifetimePosition) -> bool {
        if Self::is_empty(this) {
            return false;
        }
        Self::start(this).le(position) && position.lt(Self::end(this))
    }

    pub unsafe fn covers(this: *mut Self, position: LifetimePosition) -> bool {
        if !Self::can_cover(this, position) {
            return false;
        }
        let mut covers = false;
        let mut interval = Self::first_search_interval_for_position(this, position);
        while interval as *const UseInterval != DoubleEndedSplitVector::<UseInterval>::end_const(Self::intervals(this))
            && (*interval).start().le(position)
        {
            // The list of `UseInterval`s shall be sorted.
            if UseInterval::contains(interval, position) {
                covers = true;
                break;
            }
            interval = interval.add(1);
        }
        if !covers && interval > DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals) {
            // To ensure that we advance {current_interval} below, move back to the
            // last interval starting before position.
            interval = interval.sub(1);
        }
        Self::advance_last_processed_marker(this, interval, position);
        covers
    }

    pub unsafe fn next_end_after(this: *mut Self, position: LifetimePosition) -> LifetimePosition {
        // NOTE: A binary search was measured to be slower, e.g., on the binary from
        // https://crbug.com/v8/9529.
        let interval = find_if_ptr::<UseInterval, NextEndAfterClosure>(
            Self::first_search_interval_for_position(this, position),
            DoubleEndedSplitVector::<UseInterval>::end(&raw mut (*this).intervals),
            NextEndAfterClosure { position },
        );
        (*interval).end()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NextEndAfterClosure {
    pub position: LifetimePosition,
}

impl NextEndAfterClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, interval: UseInterval) -> bool { interval.end().ge((*this).position) }
}

impl minimize_command::Call<UseInterval, bool, 0, (), 0> for NextEndAfterClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, interval: UseInterval) -> bool { NextEndAfterClosure::call(this, interval) }
}

impl LiveRange {
    pub unsafe fn next_start_after(this: *mut Self, position: LifetimePosition) -> LifetimePosition {
        // NOTE: A binary search was measured to be slower, e.g., on the binary from
        // https://crbug.com/v8/9529.
        let interval = find_if_ptr::<UseInterval, NextStartAfterClosure>(
            Self::first_search_interval_for_position(this, position),
            DoubleEndedSplitVector::<UseInterval>::end(&raw mut (*this).intervals),
            NextStartAfterClosure { position },
        );
        (*this).next_start = (*interval).start();
        (*this).next_start
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NextStartAfterClosure {
    pub position: LifetimePosition,
}

impl NextStartAfterClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, interval: UseInterval) -> bool { interval.start().ge((*this).position) }
}

impl minimize_command::Call<UseInterval, bool, 0, (), 0> for NextStartAfterClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, interval: UseInterval) -> bool { NextStartAfterClosure::call(this, interval) }
}

impl LiveRange {
    pub unsafe fn first_intersection(this: *mut Self, other: *mut Self) -> LifetimePosition {
        if Self::is_empty(this)
            || Self::is_empty(other)
            || Self::start(other).gt(Self::end(this))
            || Self::start(this).gt(Self::end(other))
        {
            return LifetimePosition::invalid();
        }
        let min_end = *min::<LifetimePosition>(&Self::end(this), &Self::end(other));
        let mut b = DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*other).intervals);
        let advance_last_processed_up_to = (*b).start();
        let mut a = Self::first_search_interval_for_position(this, (*b).start());
        while a as *const UseInterval != DoubleEndedSplitVector::<UseInterval>::end_const(Self::intervals(this))
            && b as *const UseInterval != DoubleEndedSplitVector::<UseInterval>::end_const(Self::intervals(other))
        {
            if (*a).start().gt(min_end) || (*b).start().gt(min_end) {
                break;
            }
            let cur_intersection = UseInterval::intersect(a, b);
            if cur_intersection.is_valid() {
                return cur_intersection;
            }
            if (*a).start().lt((*b).start()) {
                a = a.add(1);
                if a as *const UseInterval == DoubleEndedSplitVector::<UseInterval>::end_const(Self::intervals(this))
                    || (*a).start().gt(Self::end(other))
                {
                    break;
                }
                Self::advance_last_processed_marker(this, a, advance_last_processed_up_to);
            } else {
                b = b.add(1);
            }
        }
        LifetimePosition::invalid()
    }

    pub unsafe fn print_register_configuration(
        this: *const Self,
        config: *const RegisterConfiguration,
        with_children: bool,
    ) {
        rt::object!(os = StdoutStream::construct());
        let mut wrapper = rt::room!(PrintableLiveRange);
        wrapper.register_configuration = config;
        let mut i = this;
        while !i.is_null() {
            wrapper.range = i;
            basic_ostream::shl(print_printable_live_range(os as *mut basic_ostream, &raw const wrapper), Some(endl));
            if !with_children {
                break;
            }
            i = Self::next(i);
        }
    }

    pub unsafe fn print(this: *const Self, with_children: bool) {
        Self::print_register_configuration(this, RegisterConfiguration::default(), with_children);
    }

    pub unsafe fn register_from_bundle(this: *const Self, hint: *mut i32) -> bool {
        let bundle = TopLevelLiveRange::get_bundle(Self::top_level_const(this));
        if bundle.is_null() || LiveRangeBundle::reg(bundle) == UNASSIGNED_REGISTER {
            return false;
        }
        *hint = LiveRangeBundle::reg(bundle);
        true
    }

    pub unsafe fn update_bundle_register(this: *const Self, reg: i32) {
        let bundle = TopLevelLiveRange::get_bundle(Self::top_level_const(this));
        if bundle.is_null() || LiveRangeBundle::reg(bundle) != UNASSIGNED_REGISTER {
            return;
        }
        LiveRangeBundle::set_reg(bundle, reg);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpillMoveInsertionList {
    pub gap_index: i32,
    pub operand: *mut InstructionOperand,
    pub next: *mut SpillMoveInsertionList,
}

impl SpillMoveInsertionList {
    #[inline]
    pub unsafe fn new(gap_index: i32, operand: *mut InstructionOperand, next: *mut Self) -> Self {
        Self { gap_index, operand, next }
    }
}

impl TopLevelLiveRange {
    pub unsafe fn construct(this: *mut Self, vreg: i32, rep: MachineRepresentation, zone: *mut Zone) {
        LiveRange::construct(this as *mut LiveRange, 0, rep, this);
        (*this).vreg = vreg;
        (*this).last_child_id = 0;
        (*this).spill_start_index = MAX_INT;
        (*this).spill_operand = std::ptr::null_mut::<InstructionOperand>();
        (*this).spill_move_insertion_locations = std::ptr::null_mut::<SpillMoveInsertionList>();
        (*this).bundle = std::ptr::null_mut::<LiveRangeBundle>();
        (*this).positions = DoubleEndedSplitVector::<*mut UsePosition>::new();
        (*this).children = ZoneVector::<*mut LiveRange>::with_list(
            initializer_list::<*mut LiveRange> {
                __begin: &[this as *mut LiveRange] as *const [*mut LiveRange; 1] as *const *mut LiveRange,
                __size: 1,
            },
            zone,
        );
        (*this).bits |= BitFieldSpillType::encode_spill_type(SpillType::NoSpillType);
    }

    pub unsafe fn record_spill_location(
        this: *mut Self,
        zone: *mut Zone,
        gap_index: i32,
        operand: *mut InstructionOperand,
    ) {
        (*this).spill_move_insertion_locations = Zone::make::<SpillMoveInsertionList>(
            zone,
            SpillMoveInsertionList::new(gap_index, operand, (*this).spill_move_insertion_locations),
        );
    }

    /// Writes all moves from spill_move_insertion_locations to the schedule.
    pub unsafe fn commit_spill_moves(this: *mut Self, data: *mut RegisterAllocationData) {
        let sequence = RegisterAllocationData::code(data);
        let zone = InstructionSequence::zone(sequence);
        let op = Self::get_spill_range_operand(this);
        let mut to_spill = (*this).spill_move_insertion_locations;
        while !to_spill.is_null() {
            let instr = InstructionSequence::instruction_at(sequence, (*to_spill).gap_index);
            let move_ = Instruction::get_or_create_parallel_move(instr, GapPosition::START, zone);
            ParallelMove::add_move(move_, (*to_spill).operand, &raw const op.base.base);
            InstructionBlock::mark_needs_frame(Instruction::block(instr));
            to_spill = (*to_spill).next;
        }
    }

    /// Omits any moves from spill_move_insertion_locations that can be skipped.
    pub unsafe fn filter_spill_moves(this: *mut Self, data: *mut RegisterAllocationData) {
        let might_be_duplicated = Self::has_slot_use(this) || LiveRange::spilled(this as *const LiveRange);
        let sequence = RegisterAllocationData::code(data);
        let op = Self::get_spill_range_operand(this);
        let mut previous: *mut SpillMoveInsertionList = std::ptr::null_mut::<SpillMoveInsertionList>();
        let mut to_spill = (*this).spill_move_insertion_locations;
        while !to_spill.is_null() {
            let instr = InstructionSequence::instruction_at(sequence, (*to_spill).gap_index);
            let move_ = Instruction::get_parallel_move(instr, GapPosition::START);
            // Skip insertion if it's possible that the move exists already as a
            // constraint move from a fixed output register to a slot.
            let mut found = false;
            if !move_.is_null() && (might_be_duplicated || Self::has_preassigned_slot(this)) {
                for move_op in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(move_ as *mut ZoneVector<*mut MoveOperands>),
                    ZoneVector::<*mut MoveOperands>::end(move_ as *mut ZoneVector<*mut MoveOperands>),
                ) {
                    if MoveOperands::is_eliminated(move_op) {
                        continue;
                    }
                    if InstructionOperand::equals(MoveOperands::source_mut(move_op), (*to_spill).operand)
                        && InstructionOperand::equals(MoveOperands::destination_mut(move_op), &raw const op.base.base)
                    {
                        found = true;
                        if Self::has_preassigned_slot(this) {
                            MoveOperands::eliminate(move_op);
                        }
                        break;
                    }
                }
            }
            if found || Self::has_preassigned_slot(this) {
                // Remove the item from the list.
                if previous.is_null() {
                    (*this).spill_move_insertion_locations = (*to_spill).next;
                } else {
                    (*previous).next = (*to_spill).next;
                }
                // Even though this location doesn't need a spill instruction, the
                // block does require a frame.
                InstructionBlock::mark_needs_frame(Instruction::block(instr));
            }
            previous = to_spill;
            to_spill = (*to_spill).next;
        }
    }

    pub unsafe fn set_spill_operand(this: *mut Self, operand: *mut InstructionOperand) {
        Self::set_spill_type(this, SpillType::SpillOperand);
        (*this).spill_operand = operand;
    }

    /// Spill range management.
    pub unsafe fn set_spill_range(this: *mut Self, spill_range: *mut SpillRange) {
        Self::set_spill_type(this, SpillType::SpillRange);
        *(*this).spill_range() = spill_range;
    }

    pub unsafe fn get_spill_range_operand(this: *const Self) -> AllocatedOperand {
        let spill_range = Self::get_spill_range(this);
        let index = SpillRange::assigned_slot(spill_range);
        AllocatedOperand::new(LocationKind::STACK_SLOT, LiveRange::representation(this as *const LiveRange), index)
    }

    /// Returns the child `LiveRange` covering the given position, or `nullptr`
    /// if no such range exists. Uses a binary search.
    pub unsafe fn get_child_covers(this: *mut Self, pos: LifetimePosition) -> *mut LiveRange {
        let child_it = lower_bound_with_comp::<*mut *mut LiveRange, LifetimePosition, GetChildCoversClosure>(
            ZoneVector::<*mut LiveRange>::begin(&raw mut (*this).children),
            ZoneVector::<*mut LiveRange>::end(&raw mut (*this).children),
            &raw const pos,
            GetChildCoversClosure { _empty: 0 },
        );
        if child_it == ZoneVector::<*mut LiveRange>::end(&raw mut (*this).children)
            || !LiveRange::covers(*child_it, pos)
        {
            std::ptr::null_mut::<LiveRange>()
        } else {
            *child_it
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetChildCoversClosure {
    pub _empty: u8,
}

impl GetChildCoversClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, range: *const LiveRange, pos: LifetimePosition) -> bool {
        LiveRange::end(range).le(pos)
    }
}

impl Call<*const LiveRange, LifetimePosition, bool> for GetChildCoversClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, range: *const LiveRange, pos: LifetimePosition) -> bool {
        GetChildCoversClosure::call(this, range, pos)
    }
}

impl TopLevelLiveRange {
    /// Shorten the most recently added interval by setting a new start.
    pub unsafe fn shorten_to(this: *mut Self, start: LifetimePosition) {
        trace!(c"Shorten live range %d to [%d\n".as_ptr(), Self::vreg(this), start.value());
        UseInterval::set_start(DoubleEndedSplitVector::<UseInterval>::front(&raw mut (*this).intervals), start);
        (*this).start = start;
    }

    /// Add a new interval or a new use position to this live range.
    pub unsafe fn ensure_interval(this: *mut Self, start: LifetimePosition, end: LifetimePosition, zone: *mut Zone) {
        trace!(c"Ensure live range %d in interval [%d %d[\n".as_ptr(), Self::vreg(this), start.value(), end.value());
        // Drop front intervals until intervals.front().start() > end.
        let mut new_end = end;
        while !DoubleEndedSplitVector::<UseInterval>::empty(&raw const (*this).intervals)
            && (*DoubleEndedSplitVector::<UseInterval>::front(&raw mut (*this).intervals)).start().le(end)
        {
            if (*DoubleEndedSplitVector::<UseInterval>::front(&raw mut (*this).intervals)).end().gt(end) {
                new_end = (*DoubleEndedSplitVector::<UseInterval>::front(&raw mut (*this).intervals)).end();
            }
            DoubleEndedSplitVector::<UseInterval>::pop_front(&raw mut (*this).intervals);
        }
        DoubleEndedSplitVector::<UseInterval>::push_front(
            &raw mut (*this).intervals,
            zone,
            &UseInterval::new(start, new_end),
        );
        (*this).current_interval = DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals);
        if (*this).end.lt(new_end) {
            (*this).end = new_end;
        }
        if (*this).start.gt(start) {
            (*this).start = start;
        }
    }

    pub unsafe fn add_use_interval(this: *mut Self, start: LifetimePosition, end: LifetimePosition, zone: *mut Zone) {
        trace!(c"Add to live range %d interval [%d %d[\n".as_ptr(), Self::vreg(this), start.value(), end.value());
        if DoubleEndedSplitVector::<UseInterval>::empty(&raw const (*this).intervals) {
            DoubleEndedSplitVector::<UseInterval>::push_front(
                &raw mut (*this).intervals,
                zone,
                &UseInterval::new(start, end),
            );
            (*this).start = start;
            (*this).end = end;
        } else {
            let first_interval = DoubleEndedSplitVector::<UseInterval>::front(&raw mut (*this).intervals);
            if end.eq((*first_interval).start()) {
                // Coalesce directly adjacent intervals.
                UseInterval::set_start(first_interval, start);
                (*this).start = start;
            } else if end.lt((*first_interval).start()) {
                DoubleEndedSplitVector::<UseInterval>::push_front(
                    &raw mut (*this).intervals,
                    zone,
                    &UseInterval::new(start, end),
                );
                (*this).start = start;
            } else {
                // Order of instruction's processing (see process_instructions) guarantees
                // that each new use interval either precedes, intersects with or touches
                // the last added interval.
                UseInterval::set_start(
                    first_interval,
                    *min::<LifetimePosition>(&raw const start, &(*first_interval).start()),
                );
                UseInterval::set_end(
                    first_interval,
                    *max::<LifetimePosition>(&raw const end, &(*first_interval).end()),
                );
                if (*this).start.gt(start) {
                    (*this).start = start;
                }
                if (*this).end.lt(end) {
                    (*this).end = end;
                }
            }
        }
        (*this).current_interval = DoubleEndedSplitVector::<UseInterval>::begin(&raw mut (*this).intervals);
    }

    pub unsafe fn add_use_position(this: *mut Self, use_pos: *mut UsePosition, zone: *mut Zone) {
        trace!(c"Add to live range %d use position %d\n".as_ptr(), Self::vreg(this), UsePosition::pos(use_pos).value());
        // Since we `process_instructions` in reverse, the `use_pos` is almost always
        // inserted at the front of `positions`, hence (i) use linear instead of
        // binary search and (ii) grow towards the `Front` exclusively on `insert`.
        let insert_it = algorithm::find_if_use_position(
            DoubleEndedSplitVector::<*mut UsePosition>::begin(&raw mut (*this).positions),
            DoubleEndedSplitVector::<*mut UsePosition>::end(&raw mut (*this).positions),
            AddUsePositionClosure { use_pos },
        );
        DoubleEndedSplitVector::<*mut UsePosition>::insert::<{ GrowthDirection::Front as u32 }>(
            &raw mut (*this).positions,
            zone,
            insert_it,
            &raw const use_pos,
        );
        (*this).positions_span =
            vector_of::<DoubleEndedSplitVector<*mut UsePosition>, *mut UsePosition>(&raw mut (*this).positions);
        // We must not have child `LiveRange`s yet (e.g. from splitting), otherwise we
        // would have to adjust their `positions_span` as well.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddUsePositionClosure {
    pub use_pos: *mut UsePosition,
}

impl AddUsePositionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pos: *const UsePosition) -> bool {
        rt::zeroed!(UsePositionOrdering).call((*this).use_pos, pos)
    }
}

impl builder::Call<UsePosition> for AddUsePositionClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, pos: *const UsePosition) -> bool { AddUsePositionClosure::call(this, pos) }
}

pub unsafe fn print_printable_live_range(
    os: *mut basic_ostream,
    printable_range: *const PrintableLiveRange,
) -> *mut basic_ostream {
    let range = (*printable_range).range;
    print_str(
        basic_ostream::shl_i32(
            print_str(
                basic_ostream::shl_i32(
                    print_str(os, c"Range: ".as_ptr()),
                    TopLevelLiveRange::vreg(LiveRange::top_level_const(range)),
                ),
                c":".as_ptr(),
            ),
            LiveRange::relative_id(range),
        ),
        c" ".as_ptr(),
    );
    if TopLevelLiveRange::is_phi(LiveRange::top_level_const(range)) {
        print_str(os, c"phi ".as_ptr());
    }
    if TopLevelLiveRange::is_loop_phi(LiveRange::top_level_const(range)) {
        print_str(os, c"lphi ".as_ptr());
    }
    basic_ostream::shl(print_str(os, c"{".as_ptr()), Some(endl));
    let range_2 = LiveRange::positions(range);
    for use_pos in rt::values(range_2.begin(), range_2.end()) {
        if UsePosition::has_operand(use_pos) {
            print_str(
                print_lifetime_position(
                    print_instruction_operand(os, UsePosition::operand(use_pos)),
                    UsePosition::pos(use_pos),
                ),
                c" ".as_ptr(),
            );
        }
    }
    basic_ostream::shl(os, Some(endl));
    let range_3 = LiveRange::intervals(range);
    for interval in rt::each(
        DoubleEndedSplitVector::<UseInterval>::begin_const(range_3),
        DoubleEndedSplitVector::<UseInterval>::end_const(range_3),
    ) {
        UseInterval::pretty_print(interval, os);
        basic_ostream::shl(os, Some(endl));
    }
    print_str(os, c"}".as_ptr());
    os
}

pub unsafe fn print_block_row(os: *mut basic_ostream, blocks: *const ZoneVector<*mut InstructionBlock>) {
    print_str(os, c"     ".as_ptr());
    for block in rt::values(
        ZoneVector::<*mut InstructionBlock>::begin_const(blocks),
        ZoneVector::<*mut InstructionBlock>::end_const(blocks),
    ) {
        let start_pos = LifetimePosition::gap_from_instruction_index(InstructionBlock::first_instruction_index(block));
        let end_pos = LifetimePosition::gap_from_instruction_index(InstructionBlock::last_instruction_index(block))
            .next_full_start();
        let length = end_pos.value().wrapping_sub(start_pos.value());
        let max_prefix_length: i32 = 32;
        rt::local!(buffer, [i8; 32]);
        let rpo_number = InstructionBlock::rpo_number(block).to_int();
        let deferred_marker: *const i8 =
            if InstructionBlock::is_deferred(block) { c"(deferred)".as_ptr() } else { rt::EMPTY.as_ptr() };
        let max_prefix_length_2 = length.min(max_prefix_length);
        let prefix: i32 = rt::snprintf(
            buffer as *mut i8,
            max_prefix_length_2 as usize,
            c"[-B%d-%s".as_ptr(),
            rt::va!(rpo_number, deferred_marker),
        );
        print_str(os, buffer as *const i8);
        let remaining = length.wrapping_sub(prefix.min(max_prefix_length_2)).wrapping_sub(1);
        for _ in 0..remaining {
            print_i8(os, b'-' as i8);
        }
        print_i8(os, b']' as i8);
    }
    print_i8(os, b'\n' as i8);
}

impl LinearScanAllocator {
    pub unsafe fn print_range_row(this: *mut Self, os: *mut basic_ostream, toplevel: *const TopLevelLiveRange) {
        let mut position: i32 = 0;
        print_str(
            basic_ostream::shl_i32(print___iom_t6(os, setw(3)), TopLevelLiveRange::vreg(toplevel)),
            c": ".as_ptr(),
        );
        let kind_string: *const i8 = match TopLevelLiveRange::spill_type(toplevel) {
            SpillType::SpillRange => c"ss".as_ptr(),
            SpillType::SpillOperand => c"so".as_ptr(),
            SpillType::NoSpillType => c"s?".as_ptr(),
        };
        let mut range = toplevel as *const LiveRange;
        while !range.is_null() {
            let range_2 = LiveRange::intervals(range);
            for interval in rt::each(
                DoubleEndedSplitVector::<UseInterval>::begin_const(range_2),
                DoubleEndedSplitVector::<UseInterval>::end_const(range_2),
            ) {
                let start = (*interval).start();
                let end = (*interval).end();
                check_ge!(start.value(), position, c"start.value() >= position");
                while start.value() > position {
                    print_i8(os, b' ' as i8);
                    position += 1;
                }
                let length = end.value().wrapping_sub(start.value());
                let max_prefix_length: i32 = 32;
                rt::local!(buffer, [i8; 32]);
                let max_prefix_length_2 = length.wrapping_add(1).min(max_prefix_length);
                let prefix: i32 = if LiveRange::spilled(range) {
                    rt::snprintf(buffer as *mut i8, max_prefix_length_2 as usize, c"|%s".as_ptr(), rt::va!(kind_string))
                } else {
                    rt::snprintf(
                        buffer as *mut i8,
                        max_prefix_length_2 as usize,
                        c"|%s".as_ptr(),
                        rt::va!(RegisterAllocator::register_name_machine_representation(
                            this as *const RegisterAllocator,
                            LiveRange::assigned_register(range),
                            LiveRange::representation(range)
                        )),
                    )
                };
                print_str(os, buffer as *const i8);
                position = position.wrapping_add(prefix.min(max_prefix_length_2.wrapping_sub(1)));
                check_ge!(end.value(), position, c"end.value() >= position");
                let line_style: i8 = if LiveRange::spilled(range) { b'-' as i8 } else { b'=' as i8 };
                while end.value() > position {
                    print_i8(os, line_style);
                    position += 1;
                }
            }
            range = LiveRange::next(range);
        }
        print_i8(os, b'\n' as i8);
    }

    pub unsafe fn print_range_overview(this: *mut Self) {
        rt::object!(os = basic_ostringstream::construct());
        print_block_row(
            os as *mut basic_ostream,
            InstructionSequence::instruction_blocks(RegisterAllocator::code(this as *const RegisterAllocator)),
        );
        let range =
            RegisterAllocationData::fixed_live_ranges_mut(RegisterAllocator::data(this as *const RegisterAllocator));
        for toplevel in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range),
            ZoneVector::<*mut TopLevelLiveRange>::end(range),
        ) {
            if toplevel.is_null() {
                continue;
            }
            Self::print_range_row(this, os as *mut basic_ostream, toplevel);
        }
        let mut rowcount: i32 = 0;
        let range_2 =
            RegisterAllocationData::live_ranges_mut(RegisterAllocator::data(this as *const RegisterAllocator));
        for toplevel in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
        ) {
            if !RegisterAllocator::can_process_range(this as *const RegisterAllocator, toplevel as *mut LiveRange) {
                continue;
            }
            let is = rowcount % 10 == 0;
            rowcount = rowcount.wrapping_add(1);
            if is {
                print_block_row(
                    os as *mut basic_ostream,
                    InstructionSequence::instruction_blocks(RegisterAllocator::code(this as *const RegisterAllocator)),
                );
            }
            Self::print_range_row(this, os as *mut basic_ostream, toplevel);
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_f(
                c"%s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), os);
                    t.live()
                })),
            );
        }
    }
}

impl SpillRange {
    pub unsafe fn construct(this: *mut Self, parent: *mut TopLevelLiveRange, zone: *mut Zone) {
        (*this).ranges = ZoneVector::<*mut TopLevelLiveRange>::new(zone);
        (*this).intervals = ZoneVector::<UseInterval>::new(zone);
        (*this).assigned_slot = Self::UNASSIGNED_SLOT;
        (*this).byte_width = byte_width_for_stack_slot(LiveRange::representation(parent as *const LiveRange));
        // Spill ranges are created for top level. This is so that, when merging
        // decisions are made, we consider the full extent of the virtual register,
        // and avoid clobbering it.
        let mut last_end = LifetimePosition::max_position();
        let mut range = parent as *const LiveRange;
        while !range.is_null() {
            // Deep copy the `UseInterval`s, since the `LiveRange`s are subsequently
            // modified, so just storing those has correctness issues.
            let range_2 = LiveRange::intervals(range);
            for interval in rt::values(
                DoubleEndedSplitVector::<UseInterval>::begin_const(range_2),
                DoubleEndedSplitVector::<UseInterval>::end_const(range_2),
            ) {
                let can_coalesce = last_end.eq(interval.start());
                if can_coalesce {
                    UseInterval::set_end(ZoneVector::<UseInterval>::back(&raw mut (*this).intervals), interval.end());
                } else {
                    ZoneVector::<UseInterval>::push_back(&raw mut (*this).intervals, &raw const interval);
                }
                last_end = interval.end();
            }
            range = LiveRange::next(range);
        }
        ZoneVector::<*mut TopLevelLiveRange>::push_back(&raw mut (*this).ranges, &raw const parent);
        TopLevelLiveRange::set_spill_range(parent, this);
    }
}

/// Checks if the `UseInterval`s in `a` intersect with those in `b`.
/// Returns the two intervals that intersected, or `std::nullopt` if none did.
pub unsafe fn are_use_intervals_intersecting_vector(
    mut a: ConstVector<UseInterval>,
    mut b: ConstVector<UseInterval>,
) -> OptionalUseInterval {
    if a.empty()
        || b.empty()
        || (*a.back()).end().le((*b.front()).start())
        || (*b.back()).end().le((*a.front()).start())
    {
        return OptionalUseInterval::new();
    }
    // `a` shall have less intervals then `b`.
    if a.size() > b.size() {
        swap_ref::<ConstVector<UseInterval>>(&raw mut a, &raw mut b);
    }
    let mut a_it = a.begin();
    // Advance `b` already to the interval that ends at or after `a_start`.
    let a_start = (*a.front()).start();
    let mut b_it = lower_bound_with_comp::<
        *const UseInterval,
        LifetimePosition,
        AreUseIntervalsIntersectingVectorClosure,
    >(b.begin(), b.end(), &raw const a_start, AreUseIntervalsIntersectingVectorClosure { _empty: 0 });
    while a_it != a.end() && b_it != b.end() {
        if (*a_it).end().le((*b_it).start()) {
            a_it = a_it.add(1);
        } else if (*b_it).end().le((*a_it).start()) {
            b_it = b_it.add(1);
        } else {
            return OptionalUseInterval::from_v_move(make_pair_2::<UseInterval, UseInterval>(*a_it, *b_it));
        }
    }
    OptionalUseInterval::new()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AreUseIntervalsIntersectingVectorClosure {
    pub _empty: u8,
}

impl AreUseIntervalsIntersectingVectorClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, interval: UseInterval, position: LifetimePosition) -> bool {
        interval.end().lt(position)
    }
}

impl Call<UseInterval, LifetimePosition, bool> for AreUseIntervalsIntersectingVectorClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, interval: UseInterval, position: LifetimePosition) -> bool {
        AreUseIntervalsIntersectingVectorClosure::call(this, interval, position)
    }
}

/// Used by `LiveRangeBundle`s and `SpillRange`s, hence allow passing different
/// containers of `UseInterval`s, as long as they can be converted to a
/// `base::Vector` (which is essentially just a memory span).
pub unsafe fn are_use_intervals_intersecting<ContainerB: Copy>(
    a: *const ZoneVector<UseInterval>,
    b: *const ContainerB,
) -> OptionalUseInterval
where
    ContainerB: Data<*const ContainerB, *const UseInterval> + Size,
{
    are_use_intervals_intersecting_vector(
        vector_of_2::<
            *const ZoneVector<UseInterval>,
            ConstVector<UseInterval>,
            *const UseInterval,
            ZoneVector<UseInterval>,
        >(a),
        vector_of_2::<*const ContainerB, ConstVector<UseInterval>, *const UseInterval, ContainerB>(b),
    )
}

impl SpillRange {
    pub unsafe fn try_merge(this: *mut Self, other: *mut Self) -> bool {
        if Self::has_slot(this) || Self::has_slot(other) {
            return false;
        }
        if Self::byte_width(this) != Self::byte_width(other) {
            return false;
        }
        if OptionalUseInterval::to_bool_4(&are_use_intervals_intersecting::<ZoneVector<UseInterval>>(
            &raw const (*this).intervals,
            &raw const (*other).intervals,
        )) {
            return false;
        }
        // Merge vectors of `UseInterval`s.
        ZoneVector::<UseInterval>::reserve(
            &raw mut (*this).intervals,
            ZoneVector::<UseInterval>::size(&raw const (*this).intervals)
                .wrapping_add(ZoneVector::<UseInterval>::size(&raw const (*other).intervals)),
        );
        for interval in rt::values(
            ZoneVector::<UseInterval>::begin(&raw mut (*other).intervals),
            ZoneVector::<UseInterval>::end(&raw mut (*other).intervals),
        ) {
            let insert_it = lower_bound::<*mut UseInterval, UseInterval>(
                ZoneVector::<UseInterval>::begin(&raw mut (*this).intervals),
                ZoneVector::<UseInterval>::end(&raw mut (*this).intervals),
                &raw const interval,
            );
            // Since the intervals didn't intersect, they should also be unique.
            ZoneVector::<UseInterval>::insert_ptr_3(&raw mut (*this).intervals, insert_it, 1, &raw const interval);
        }
        ZoneVector::<UseInterval>::clear(&raw mut (*other).intervals);
        // Merge vectors of `TopLevelLiveRange`s.
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut (*other).ranges),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut (*other).ranges),
        ) {
            TopLevelLiveRange::set_spill_range(range, this);
        }
        ZoneVector::<*mut TopLevelLiveRange>::insert_ptr_2(
            &raw mut (*this).ranges,
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut (*this).ranges),
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut (*other).ranges),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut (*other).ranges),
        );
        ZoneVector::<*mut TopLevelLiveRange>::clear(&raw mut (*other).ranges);
        true
    }

    pub unsafe fn print(this: *const Self) {
        rt::object!(os = StdoutStream::construct());
        basic_ostream::shl(print_str(os as *mut basic_ostream, c"{".as_ptr()), Some(endl));
        for at_1 in rt::each(
            ZoneVector::<*mut TopLevelLiveRange>::begin_const(&raw const (*this).ranges),
            ZoneVector::<*mut TopLevelLiveRange>::end_const(&raw const (*this).ranges),
        ) {
            let range = *at_1 as *const TopLevelLiveRange;
            print_str(basic_ostream::shl_i32(os as *mut basic_ostream, TopLevelLiveRange::vreg(range)), c" ".as_ptr());
        }
        basic_ostream::shl(os as *mut basic_ostream, Some(endl));
        for interval in rt::each(
            ZoneVector::<UseInterval>::begin_const(&raw const (*this).intervals),
            ZoneVector::<UseInterval>::end_const(&raw const (*this).intervals),
        ) {
            UseInterval::pretty_print(interval, os as *mut basic_ostream);
            basic_ostream::shl(os as *mut basic_ostream, Some(endl));
        }
        basic_ostream::shl(print_str(os as *mut basic_ostream, c"}".as_ptr()), Some(endl));
    }
}

impl PhiMapValue {
    pub unsafe fn construct(
        this: *mut Self,
        phi: *mut PhiInstruction,
        block: *const InstructionBlock,
        zone: *mut Zone,
    ) {
        (*this).phi = phi;
        (*this).block = block;
        (*this).incoming_operands = ZoneVector::<*mut InstructionOperand>::new(zone);
        (*this).assigned_register = UNASSIGNED_REGISTER;
        ZoneVector::<*mut InstructionOperand>::reserve(
            &raw mut (*this).incoming_operands,
            ZoneVector::<i32>::size(PhiInstruction::operands(phi)),
        );
    }

    pub unsafe fn add_operand(this: *mut Self, operand: *mut InstructionOperand) {
        ZoneVector::<*mut InstructionOperand>::push_back(&raw mut (*this).incoming_operands, &raw const operand);
    }

    pub unsafe fn commit_assignment(this: *mut Self, assigned: *const InstructionOperand) {
        for operand in rt::values(
            ZoneVector::<*mut InstructionOperand>::begin(&raw mut (*this).incoming_operands),
            ZoneVector::<*mut InstructionOperand>::end(&raw mut (*this).incoming_operands),
        ) {
            InstructionOperand::replace_with(operand, assigned);
        }
    }
}

impl RegisterAllocationData {
    pub unsafe fn construct(
        this: *mut Self,
        config: *const RegisterConfiguration,
        zone: *mut Zone,
        frame: *mut Frame,
        code: *mut InstructionSequence,
        tick_counter: *mut TickCounter,
        debug_name: *const i8,
    ) {
        (*this).allocation_zone = zone;
        (*this).frame = frame;
        (*this).code = code;
        (*this).debug_name = debug_name;
        (*this).config = config;
        <ZoneMap<i32, *mut PhiMapValue>>::construct(&raw mut (*this).phi_map, Self::allocation_zone(this));
        (*this).live_in_sets = ZoneVector::<*mut SparseBitVector>::with_size_and_def(
            InstructionSequence::instruction_block_count(code) as usize,
            std::ptr::null_mut::<SparseBitVector>(),
            Self::allocation_zone(this),
        );
        (*this).live_out_sets = ZoneVector::<*mut SparseBitVector>::with_size_and_def(
            InstructionSequence::instruction_block_count(code) as usize,
            std::ptr::null_mut::<SparseBitVector>(),
            Self::allocation_zone(this),
        );
        (*this).live_ranges = ZoneVector::<*mut TopLevelLiveRange>::with_size_and_def(
            InstructionSequence::virtual_register_count(code) as usize,
            std::ptr::null_mut::<TopLevelLiveRange>(),
            Self::allocation_zone(this),
        );
        (*this).fixed_live_ranges = ZoneVector::<*mut TopLevelLiveRange>::with_size_and_def(
            Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER
                .wrapping_mul(RegisterConfiguration::num_general_registers(Self::config(this))) as usize,
            std::ptr::null_mut::<TopLevelLiveRange>(),
            Self::allocation_zone(this),
        );
        (*this).fixed_float_live_ranges = ZoneVector::<*mut TopLevelLiveRange>::new(Self::allocation_zone(this));
        (*this).fixed_double_live_ranges = ZoneVector::<*mut TopLevelLiveRange>::with_size_and_def(
            Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER
                .wrapping_mul(RegisterConfiguration::num_double_registers(Self::config(this))) as usize,
            std::ptr::null_mut::<TopLevelLiveRange>(),
            Self::allocation_zone(this),
        );
        (*this).fixed_simd128_live_ranges = ZoneVector::<*mut TopLevelLiveRange>::new(Self::allocation_zone(this));
        (*this).delayed_references = ZoneVector::<DelayedReference>::new(Self::allocation_zone(this));
        (*this).assigned_registers = std::ptr::null_mut::<BitVector>();
        (*this).assigned_double_registers = std::ptr::null_mut::<BitVector>();
        (*this).preassigned_slot_ranges = ZoneVectorTopLevelLiveRange::new(zone);
        (*this).spill_state = ZoneVector::<ZoneVector<*mut LiveRange>>::with_size_and_def_3(
            InstructionSequence::instruction_block_count(code) as usize,
            &mut ZoneVector::<*mut LiveRange>::new(zone),
            zone,
        );
        (*this).tick_counter = tick_counter;
        ZoneMapAllocatedOperand::construct(&raw mut (*this).slot_for_const_range, zone);
        if matches!(FP_ALIASING, AliasingKind::Combine) {
            ZoneVector::<*mut TopLevelLiveRange>::resize_with_value(
                &raw mut (*this).fixed_float_live_ranges,
                Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER
                    .wrapping_mul(RegisterConfiguration::num_float_registers(Self::config(this)))
                    as usize,
                &std::ptr::null_mut::<TopLevelLiveRange>(),
            );
            ZoneVector::<*mut TopLevelLiveRange>::resize_with_value(
                &raw mut (*this).fixed_simd128_live_ranges,
                Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER
                    .wrapping_mul(RegisterConfiguration::num_simd128_registers(Self::config(this)))
                    as usize,
                &std::ptr::null_mut::<TopLevelLiveRange>(),
            );
        } else if matches!(FP_ALIASING, AliasingKind::Independent) {
            ZoneVector::<*mut TopLevelLiveRange>::resize_with_value(
                &raw mut (*this).fixed_simd128_live_ranges,
                Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER
                    .wrapping_mul(RegisterConfiguration::num_simd128_registers(Self::config(this)))
                    as usize,
                &std::ptr::null_mut::<TopLevelLiveRange>(),
            );
        }
        // Eagerly initialize live ranges to avoid repeated null checks.
        let mut i: i32 = 0;
        while i < InstructionSequence::virtual_register_count(code) {
            *ZoneVector::<*mut TopLevelLiveRange>::index(&raw mut (*this).live_ranges, i as usize) =
                Self::new_live_range(this, i, Self::representation_for(this, i));
            i += 1;
        }
        (*this).assigned_registers = Zone::make_bit_vector(
            Self::code_zone(this),
            RegisterConfiguration::num_general_registers(Self::config(this)),
            Self::code_zone(this),
        );
        (*this).assigned_double_registers = Zone::make_bit_vector(
            Self::code_zone(this),
            RegisterConfiguration::num_double_registers(Self::config(this)),
            Self::code_zone(this),
        );
        (*this).fixed_register_use = Zone::make_bit_vector(
            Self::code_zone(this),
            RegisterConfiguration::num_general_registers(Self::config(this)),
            Self::code_zone(this),
        );
        (*this).fixed_fp_register_use = Zone::make_bit_vector(
            Self::code_zone(this),
            RegisterConfiguration::num_double_registers(Self::config(this)),
            Self::code_zone(this),
        );
        if matches!(FP_ALIASING, AliasingKind::Independent) {
            (*this).fixed_simd128_register_use = Zone::make_bit_vector(
                Self::code_zone(this),
                RegisterConfiguration::num_simd128_registers(Self::config(this)),
                Self::code_zone(this),
            );
        }
        Frame::set_allocated_registers(Self::frame(this), (*this).assigned_registers);
        Frame::set_allocated_double_registers(Self::frame(this), (*this).assigned_double_registers);
    }

    pub unsafe fn add_gap_move(
        this: *mut Self,
        index: i32,
        position: GapPosition,
        from: *const InstructionOperand,
        to: *const InstructionOperand,
    ) -> *mut MoveOperands {
        let instr = InstructionSequence::instruction_at(Self::code(this), index);
        let moves = Instruction::get_or_create_parallel_move(instr, position, Self::code_zone(this));
        ParallelMove::add_move(moves, from, to)
    }

    pub unsafe fn representation_for(this: *mut Self, virtual_register: i32) -> MachineRepresentation {
        InstructionSequence::get_representation(Self::code(this), virtual_register)
    }

    pub unsafe fn get_live_range_for(this: *mut Self, index: i32) -> *mut TopLevelLiveRange {
        let result = *ZoneVector::<*mut TopLevelLiveRange>::index(Self::live_ranges_mut(this), index as usize);
        result
    }

    /// Creates a new live range.
    pub unsafe fn new_live_range(this: *mut Self, index: i32, rep: MachineRepresentation) -> *mut TopLevelLiveRange {
        Zone::make_top_level_live_range(Self::allocation_zone(this), index, rep, Self::allocation_zone(this))
    }

    pub unsafe fn initialize_phi_map(
        this: *mut Self,
        block: *const InstructionBlock,
        phi: *mut PhiInstruction,
    ) -> *mut PhiMapValue {
        let map_value = Zone::make_phi_map_value(Self::allocation_zone(this), phi, block, Self::allocation_zone(this));
        MapPhiMapValue::insert_pair::<(), ()>(
            &raw mut (*this).phi_map.base,
            &mut make_pair::<i32, *mut PhiMapValue>(PhiInstruction::virtual_register(phi), map_value),
        );
        map_value
    }

    pub unsafe fn get_phi_map_value_for(this: *mut Self, virtual_register: i32) -> *mut PhiMapValue {
        let it = MapPhiMapValue::find(&raw mut (*this).phi_map.base, &raw const virtual_register);
        (*__map_iterator::<TreeIteratorPhiMapValue>::arrow(&raw const it)).second
    }

    pub unsafe fn get_phi_map_value_for_top_level_live_range(
        this: *mut Self,
        top_range: *mut TopLevelLiveRange,
    ) -> *mut PhiMapValue {
        Self::get_phi_map_value_for(this, TopLevelLiveRange::vreg(top_range))
    }

    pub unsafe fn exists_use_without_definition(this: *mut Self) -> bool {
        let mut found = false;
        let range = *ZoneVector::<*mut SparseBitVector>::index(Self::live_in_sets(this), 0);
        let mut begin = SparseBitVector::begin(range);
        let end = SparseBitVector::end(range);
        while begin.ne(end) {
            let operand_index = begin.deref();
            found = true;
            print_f(c"Register allocator error: live v%d reached first block.\n".as_ptr(), rt::va!(operand_index));
            let range = Self::get_live_range_for(this, operand_index) as *mut LiveRange;
            print_f(
                c"  (first use is at position %d in instruction %d)\n".as_ptr(),
                rt::va!(
                    UsePosition::pos(*LiveRange::positions(range).front()).value(),
                    UsePosition::pos(*LiveRange::positions(range).front()).to_instruction_index()
                ),
            );
            if Self::debug_name(this).is_null() {
                print_f(c"\n".as_ptr(), rt::va!());
            } else {
                print_f(c"  (function: %s)\n".as_ptr(), rt::va!(Self::debug_name(this)));
            }
            SparseBitVectorIterator::inc(&raw mut begin);
        }
        found
    }

    /// If a range is defined in a deferred block, we can expect all the range
    /// to only cover positions in deferred blocks. Otherwise, a block on the
    /// hot path would be dominated by a deferred block, meaning it is unreachable
    /// without passing through the deferred block, which is contradictory.
    /// In particular, when such a range contributes a result back on the hot
    /// path, it will be as one of the inputs of a phi. In that case, the value
    /// will be transferred via a move in the Gap::END's of the last instruction
    /// of a deferred block.
    pub unsafe fn ranges_defined_in_deferred_stay_in_deferred(this: *mut Self) -> bool {
        let live_ranges_size = ZoneVector::<*mut TopLevelLiveRange>::size(Self::live_ranges_mut(this));
        let range = Self::live_ranges_mut(this);
        for at_1 in rt::each(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range),
            ZoneVector::<*mut TopLevelLiveRange>::end(range),
        ) {
            let range = *at_1 as *const TopLevelLiveRange;
            // TODO(neis): crbug.com/831822
            let _cmp = cmp_eq_impl_usize_2(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(Self::live_ranges_mut(this)),
            );
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == live_ranges().size()");
            if LiveRange::is_empty(range as *const LiveRange)
                || !InstructionBlock::is_deferred(InstructionSequence::get_instruction_block(
                    Self::code(this),
                    LiveRange::start(range as *const LiveRange).to_instruction_index(),
                ))
            {
                continue;
            }
            let range_2 = LiveRange::intervals(range as *const LiveRange);
            for interval in rt::each(
                DoubleEndedSplitVector::<UseInterval>::begin_const(range_2),
                DoubleEndedSplitVector::<UseInterval>::end_const(range_2),
            ) {
                let first = (*interval).first_gap_index();
                let last = (*interval).last_gap_index();
                let mut instr = first;
                while instr <= last {
                    let block =
                        InstructionSequence::get_instruction_block(Self::code(this), instr) as *const InstructionBlock;
                    if !InstructionBlock::is_deferred(block) {
                        return false;
                    }
                    instr = InstructionBlock::last_instruction_index(block).wrapping_add(1);
                }
            }
        }
        true
    }

    pub unsafe fn assign_spill_range_to_live_range(this: *mut Self, range: *mut TopLevelLiveRange) -> *mut SpillRange {
        Zone::make_spill_range(Self::allocation_zone(this), range, Self::allocation_zone(this))
    }

    pub unsafe fn mark_fixed_use(this: *mut Self, rep: MachineRepresentation, index: i32) {
        match rep {
            MachineRepresentation::Float16
            | MachineRepresentation::Float32
            | MachineRepresentation::Simd128
            | MachineRepresentation::Simd256 => {
                if matches!(FP_ALIASING, AliasingKind::Overlap) {
                    BitVector::add((*this).fixed_fp_register_use, index);
                } else if matches!(FP_ALIASING, AliasingKind::Independent) {
                    if matches!(rep, MachineRepresentation::Float16 | MachineRepresentation::Float32) {
                        BitVector::add((*this).fixed_fp_register_use, index);
                    } else {
                        BitVector::add((*this).fixed_simd128_register_use, index);
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases = RegisterConfiguration::get_aliases(
                        Self::config(this),
                        rep,
                        index,
                        MachineRepresentation::Float64,
                        &raw mut alias_base_index,
                    );
                    while {
                        let v = aliases;
                        aliases = v.wrapping_sub(1);
                        v
                    } != 0
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        BitVector::add((*this).fixed_fp_register_use, aliased_reg);
                    }
                }
            }
            MachineRepresentation::Float64 => {
                BitVector::add((*this).fixed_fp_register_use, index);
            }
            _ => {
                BitVector::add((*this).fixed_register_use, index);
            }
        }
    }

    pub unsafe fn has_fixed_use(this: *mut Self, rep: MachineRepresentation, index: i32) -> bool {
        match rep {
            MachineRepresentation::Float16
            | MachineRepresentation::Float32
            | MachineRepresentation::Simd128
            | MachineRepresentation::Simd256 => {
                if matches!(FP_ALIASING, AliasingKind::Overlap) {
                    BitVector::contains((*this).fixed_fp_register_use, index)
                } else if matches!(FP_ALIASING, AliasingKind::Independent) {
                    if matches!(rep, MachineRepresentation::Float16 | MachineRepresentation::Float32) {
                        BitVector::contains((*this).fixed_fp_register_use, index)
                    } else {
                        BitVector::contains((*this).fixed_simd128_register_use, index)
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases = RegisterConfiguration::get_aliases(
                        Self::config(this),
                        rep,
                        index,
                        MachineRepresentation::Float64,
                        &raw mut alias_base_index,
                    );
                    let mut result = false;
                    while {
                        let v = aliases;
                        aliases = v.wrapping_sub(1);
                        v
                    } != 0
                        && !result
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        result |= BitVector::contains((*this).fixed_fp_register_use, aliased_reg);
                    }
                    result
                }
            }
            MachineRepresentation::Float64 => BitVector::contains((*this).fixed_fp_register_use, index),
            _ => BitVector::contains((*this).fixed_register_use, index),
        }
    }

    pub unsafe fn mark_allocated(this: *mut Self, rep: MachineRepresentation, index: i32) {
        match rep {
            MachineRepresentation::Float16
            | MachineRepresentation::Float32
            | MachineRepresentation::Simd128
            | MachineRepresentation::Simd256 => {
                if matches!(FP_ALIASING, AliasingKind::Overlap) {
                    BitVector::add((*this).assigned_double_registers, index);
                } else if matches!(FP_ALIASING, AliasingKind::Independent) {
                    if matches!(rep, MachineRepresentation::Float16 | MachineRepresentation::Float32) {
                        BitVector::add((*this).assigned_double_registers, index);
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases = RegisterConfiguration::get_aliases(
                        Self::config(this),
                        rep,
                        index,
                        MachineRepresentation::Float64,
                        &raw mut alias_base_index,
                    );
                    while {
                        let v = aliases;
                        aliases = v.wrapping_sub(1);
                        v
                    } != 0
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        BitVector::add((*this).assigned_double_registers, aliased_reg);
                    }
                }
            }
            MachineRepresentation::Float64 => {
                BitVector::add((*this).assigned_double_registers, index);
            }
            _ => {
                BitVector::add((*this).assigned_registers, index);
            }
        }
    }

    pub unsafe fn is_block_boundary(this: *const Self, pos: LifetimePosition) -> bool {
        pos.is_full_start()
            && (pos.to_instruction_index() as usize
                == ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(Self::code(this)))
                || InstructionBlock::code_start(InstructionSequence::get_instruction_block(
                    Self::code(this),
                    pos.to_instruction_index(),
                )) == pos.to_instruction_index())
    }
}

impl ConstraintBuilder {
    pub unsafe fn construct(this: *mut Self, data: *mut RegisterAllocationData) { (*this).data = data; }

    pub unsafe fn allocate_fixed(
        this: *mut Self,
        operand: *mut UnallocatedOperand,
        pos: i32,
        is_tagged: bool,
        is_input: bool,
        is_output: bool,
    ) {
        trace!(c"Allocating fixed reg for op %d\n".as_ptr(), (*operand).virtual_register());
        let mut rep = InstructionSequence::default_representation();
        let virtual_register = (*operand).virtual_register();
        if virtual_register != InstructionOperand::INVALID_VIRTUAL_REGISTER {
            rep = RegisterAllocationData::representation_for(Self::data(this), virtual_register);
        }
        let allocated: InstructionOperand = if (*operand).has_fixed_slot_policy() {
            // A fixed slot is only ever used for ABI-visible locations (e.g. a wasm
            // return value spilled to its caller frame slot), and Simd256 is never
            // an ABI-visible type. So a Simd256 representation here can only come
            // from an ExtractF128 node with lane 0 that got elided and aliased to
            // its Simd256 input (see visit_extract_f128 on x64). Narrow it back to
            // Simd128 so the move only writes the low 128 bits into the fixed slot,
            // instead of overwriting the adjacent stack slot with the upper 128
            // bits of the aliased Simd256 value.
            if matches!(rep, MachineRepresentation::Simd256) {
                rep = MachineRepresentation::Simd128;
            }
            AllocatedOperand::new(LocationKind::STACK_SLOT, rep, (*operand).fixed_slot_index()).base.base
        } else if (*operand).has_fixed_register_policy() {
            AllocatedOperand::new(LocationKind::REGISTER, rep, (*operand).fixed_register_index()).base.base
        } else if (*operand).has_fixed_fp_register_policy() {
            if !matches!(rep, MachineRepresentation::Float16 | MachineRepresentation::Float32) {
                if !matches!(rep, MachineRepresentation::Float64) {
                    if matches!(rep, MachineRepresentation::Simd128) {
                        // The ExtractF128 node with lane 0 to Simd128 maybe elided as alias to
                        // the corresponding Simd256 ymm register on x64.
                    } else if !matches!(rep, MachineRepresentation::Simd256) {
                        unreachable!();
                    }
                }
            }
            AllocatedOperand::new(LocationKind::REGISTER, rep, (*operand).fixed_register_index()).base.base
        } else {
            unreachable!()
        };
        if is_input && InstructionOperand::is_any_register(&raw const allocated) {
            RegisterAllocationData::mark_fixed_use(Self::data(this), rep, (*operand).fixed_register_index());
        }
        InstructionOperand::replace_with(operand as *mut InstructionOperand, &raw const allocated);
        if is_tagged {
            trace!(c"Fixed reg is tagged at %d\n".as_ptr(), pos);
            let instr = InstructionSequence::instruction_at(Self::code(this), pos);
            if Instruction::has_reference_map(instr) {
                ReferenceMap::record_reference(
                    Instruction::reference_map(instr),
                    AllocatedOperand::cast(operand as *mut InstructionOperand),
                );
            }
        }
    }

    /// Phase 1 : insert moves to account for fixed register operands.
    pub unsafe fn meet_register_constraints(this: *mut Self) {
        let range = InstructionSequence::instruction_blocks(Self::code(this));
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin_const(range),
            ZoneVector::<*mut InstructionBlock>::end_const(range),
        ) {
            TickCounter::tick_and_maybe_enter_safepoint(RegisterAllocationData::tick_counter((*this).data));
            Self::meet_register_constraints_with_block(this, block);
        }
    }

    pub unsafe fn meet_register_constraints_with_block(this: *mut Self, block: *const InstructionBlock) {
        let start = InstructionBlock::first_instruction_index(block);
        let end = InstructionBlock::last_instruction_index(block);
        let mut i = start;
        while i <= end {
            Self::meet_constraints_before(this, i);
            if i != end {
                Self::meet_constraints_after(this, i);
            }
            i = i.wrapping_add(1);
        }
        // Meet register constraints for the instruction in the end.
        Self::meet_register_constraints_for_last_instruction_in_block(this, block);
    }

    pub unsafe fn meet_register_constraints_for_last_instruction_in_block(
        this: *mut Self,
        block: *const InstructionBlock,
    ) {
        let end = InstructionBlock::last_instruction_index(block);
        let last_instruction = InstructionSequence::instruction_at(Self::code(this), end);
        let mut i: usize = 0;
        while i < Instruction::output_count(last_instruction) {
            let output_operand = Instruction::output_at_mut(last_instruction, i);
            let output = UnallocatedOperand::cast(output_operand);
            let output_vreg = (*output).virtual_register();
            let range = RegisterAllocationData::get_live_range_for(Self::data(this), output_vreg);
            let mut assigned = false;
            if (*output).has_fixed_policy() {
                Self::allocate_fixed(this, output, -1, false, false, true);
                // This value is produced on the stack, we never need to spill it.
                if InstructionOperand::is_stack_slot(output as *const InstructionOperand) {
                    TopLevelLiveRange::set_spill_operand(
                        range,
                        LocationOperand::cast(output as *mut InstructionOperand) as *mut InstructionOperand,
                    );
                    TopLevelLiveRange::set_spill_start_index(range, end);
                    assigned = true;
                }
                let range_2 = InstructionBlock::successors_const(block);
                for succ in
                    rt::each(ZoneVector::<RpoNumber>::begin_const(range_2), ZoneVector::<RpoNumber>::end_const(range_2))
                {
                    let successor =
                        InstructionSequence::instruction_block_at(Self::code(this), *succ) as *const InstructionBlock;
                    let gap_index = InstructionBlock::first_instruction_index(successor);
                    // Create an unconstrained operand for the same virtual register
                    // and insert a gap move from the fixed output to the operand.
                    let output_copy = UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, output_vreg);
                    RegisterAllocationData::add_gap_move(
                        Self::data(this),
                        gap_index,
                        GapPosition::START,
                        output as *const InstructionOperand,
                        &raw const output_copy.base,
                    );
                }
            }
            if !assigned {
                let range_2 = InstructionBlock::successors_const(block);
                for succ in
                    rt::each(ZoneVector::<RpoNumber>::begin_const(range_2), ZoneVector::<RpoNumber>::end_const(range_2))
                {
                    let successor =
                        InstructionSequence::instruction_block_at(Self::code(this), *succ) as *const InstructionBlock;
                    let gap_index = InstructionBlock::first_instruction_index(successor);
                    TopLevelLiveRange::record_spill_location(
                        range,
                        Self::allocation_zone(this),
                        gap_index,
                        output as *mut InstructionOperand,
                    );
                    TopLevelLiveRange::set_spill_start_index(range, gap_index);
                }
            }
            i += 1;
        }
    }

    pub unsafe fn meet_constraints_after(this: *mut Self, instr_index: i32) {
        let first = InstructionSequence::instruction_at(Self::code(this), instr_index);
        // Handle fixed temporaries.
        let mut i: usize = 0;
        while i < Instruction::temp_count(first) {
            let temp = UnallocatedOperand::cast(Instruction::temp_at_mut(first, i));
            if (*temp).has_fixed_policy() {
                Self::allocate_fixed(this, temp, instr_index, false, false, false);
            }
            i += 1;
        }
        // Handle constant/fixed output operands.
        let mut i: usize = 0;
        while i < Instruction::output_count(first) {
            'next: {
                let output = Instruction::output_at_mut(first, i);
                if (*output).is_constant() {
                    let output_vreg = (*ConstantOperand::cast(output)).virtual_register();
                    let range = RegisterAllocationData::get_live_range_for(Self::data(this), output_vreg);
                    TopLevelLiveRange::set_spill_start_index(range, instr_index.wrapping_add(1));
                    TopLevelLiveRange::set_spill_operand(range, output);
                    break 'next;
                }
                let first_output = UnallocatedOperand::cast(output);
                let range =
                    RegisterAllocationData::get_live_range_for(Self::data(this), (*first_output).virtual_register());
                let mut assigned = false;
                if (*first_output).has_fixed_policy() {
                    let output_vreg = (*first_output).virtual_register();
                    let output_copy = UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, output_vreg);
                    let is_tagged = InstructionSequence::is_reference(Self::code(this), output_vreg);
                    if (*first_output).has_secondary_storage() {
                        TopLevelLiveRange::mark_has_preassigned_slot(range);
                        ZoneVectorTopLevelLiveRange::push_back_move_3(
                            RegisterAllocationData::preassigned_slot_ranges(Self::data(this)),
                            &mut make_pair::<*mut TopLevelLiveRange, i32>(
                                range,
                                (*first_output).get_secondary_storage(),
                            ),
                        );
                    }
                    Self::allocate_fixed(this, first_output, instr_index, is_tagged, false, true);
                    // This value is produced on the stack, we never need to spill it.
                    if InstructionOperand::is_stack_slot(first_output as *const InstructionOperand) {
                        TopLevelLiveRange::set_spill_operand(
                            range,
                            LocationOperand::cast(first_output as *mut InstructionOperand) as *mut InstructionOperand,
                        );
                        TopLevelLiveRange::set_spill_start_index(range, instr_index.wrapping_add(1));
                        assigned = true;
                    }
                    RegisterAllocationData::add_gap_move(
                        Self::data(this),
                        instr_index.wrapping_add(1),
                        GapPosition::START,
                        first_output as *const InstructionOperand,
                        &raw const output_copy.base,
                    );
                }
                // Make sure we add a gap move for spilling (if we have not done
                // so already).
                if !assigned {
                    TopLevelLiveRange::record_spill_location(
                        range,
                        Self::allocation_zone(this),
                        instr_index.wrapping_add(1),
                        first_output as *mut InstructionOperand,
                    );
                    TopLevelLiveRange::set_spill_start_index(range, instr_index.wrapping_add(1));
                }
            }
            i += 1;
        }
    }

    pub unsafe fn meet_constraints_before(this: *mut Self, instr_index: i32) {
        let second = InstructionSequence::instruction_at(Self::code(this), instr_index);
        // Handle fixed input operands of second instruction.
        let mut spilled_consts: *mut ZoneVector<*mut TopLevelLiveRange> =
            std::ptr::null_mut::<ZoneVector<*mut TopLevelLiveRange>>();
        let mut i: usize = 0;
        while i < Instruction::input_count(second) {
            'next: {
                let input = Instruction::input_at_mut(second, i);
                if (*input).is_immediate() {
                    // Ignore immediates.
                    break 'next;
                }
                let cur_input = UnallocatedOperand::cast(input);
                if (*cur_input).has_slot_policy() {
                    let mut range =
                        RegisterAllocationData::get_live_range_for(Self::data(this), (*cur_input).virtual_register());
                    if TopLevelLiveRange::has_spill_operand(range)
                        && (*TopLevelLiveRange::get_spill_operand(range)).is_constant()
                    {
                        let mut already_spilled = false;
                        if spilled_consts.is_null() {
                            spilled_consts = Zone::make::<ZoneVector<*mut TopLevelLiveRange>>(
                                Self::allocation_zone(this),
                                ZoneVector::<*mut TopLevelLiveRange>::new(Self::allocation_zone(this)),
                            );
                        } else {
                            let mut it = find_ptr::<
                                *mut *mut TopLevelLiveRange,
                                *const *mut TopLevelLiveRange,
                                *mut TopLevelLiveRange,
                            >(
                                ZoneVector::<*mut TopLevelLiveRange>::begin(spilled_consts),
                                ZoneVector::<*mut TopLevelLiveRange>::end(spilled_consts),
                                &raw const range,
                            );
                            already_spilled = it != ZoneVector::<*mut TopLevelLiveRange>::end(spilled_consts);
                        }
                        let mut it = MapAllocatedOperandPtr::find(
                            RegisterAllocationData::slot_for_const_range(Self::data(this))
                                as *mut MapAllocatedOperandPtr,
                            &raw const range,
                        );
                        if map::eq::<*mut TopLevelLiveRange, *mut AllocatedOperand, TreeNodeAllocatedOperandPtr>(
                            it,
                            MapAllocatedOperandPtr::end(RegisterAllocationData::slot_for_const_range(Self::data(this))
                                as *mut MapAllocatedOperandPtr),
                        ) {
                            let width = byte_width_for_stack_slot(LiveRange::representation(range as *const LiveRange));
                            let index = Frame::allocate_spill_slot(
                                RegisterAllocationData::frame(Self::data(this)),
                                width,
                                0,
                                false,
                            );
                            let mut slot = AllocatedOperand::make(
                                Self::allocation_zone(this),
                                LocationKind::STACK_SLOT,
                                LiveRange::representation(range as *const LiveRange),
                                index,
                            );
                            it = MapAllocatedOperandPtr::emplace::<
                                *mut *mut TopLevelLiveRange,
                                *mut *mut AllocatedOperand,
                                *mut *mut TopLevelLiveRange,
                                *mut *mut AllocatedOperand,
                                (),
                                (),
                            >(
                                RegisterAllocationData::slot_for_const_range(Self::data(this))
                                    as *mut MapAllocatedOperandPtr,
                                &raw mut range,
                                &raw mut slot,
                            )
                            .first;
                        }
                        if !already_spilled {
                            let mut slot =
                                (*__map_iterator::<TreeIteratorAllocatedOperandPtr>::arrow(&raw const it)).second;
                            let input_vreg = (*cur_input).virtual_register();
                            let input_copy =
                                UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, input_vreg);
                            // Spill at every use position for simplicity, this case is very rare.
                            RegisterAllocationData::add_gap_move(
                                Self::data(this),
                                instr_index,
                                GapPosition::END,
                                &raw const input_copy.base,
                                &raw const (*slot).base.base,
                            );
                            if Instruction::has_reference_map(second)
                                && InstructionSequence::is_reference(Self::code(this), input_vreg)
                            {
                                ReferenceMap::record_reference(Instruction::reference_map(second), slot);
                            }
                            ZoneVector::<*mut TopLevelLiveRange>::push_back(spilled_consts, &raw const range);
                        }
                    }
                }
                if (*cur_input).has_fixed_policy() {
                    let input_vreg = (*cur_input).virtual_register();
                    let input_copy = UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, input_vreg);
                    let is_tagged = InstructionSequence::is_reference(Self::code(this), input_vreg);
                    Self::allocate_fixed(this, cur_input, instr_index, is_tagged, true, false);
                    RegisterAllocationData::add_gap_move(
                        Self::data(this),
                        instr_index,
                        GapPosition::END,
                        &raw const input_copy.base,
                        cur_input as *const InstructionOperand,
                    );
                }
            }
            i += 1;
        }
        // Handle "output same as input" for second instruction.
        let mut i: usize = 0;
        while i < Instruction::output_count(second) {
            'next: {
                let output = Instruction::output_at_mut(second, i);
                if !(*output).is_unallocated() {
                    break 'next;
                }
                let second_output = UnallocatedOperand::cast(output);
                if !(*second_output).has_same_as_input_policy() {
                    break 'next;
                }
                let cur_input = UnallocatedOperand::cast(Instruction::input_at_mut(
                    second,
                    (*second_output).input_index() as usize,
                ));
                let output_vreg = (*second_output).virtual_register();
                let input_vreg = (*cur_input).virtual_register();
                let input_copy = UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, input_vreg);
                *cur_input = UnallocatedOperand::with_other(*cur_input, (*second_output).virtual_register());
                let gap_move = RegisterAllocationData::add_gap_move(
                    Self::data(this),
                    instr_index,
                    GapPosition::END,
                    &raw const input_copy.base,
                    cur_input as *const InstructionOperand,
                );
                if InstructionSequence::is_reference(Self::code(this), input_vreg)
                    && !InstructionSequence::is_reference(Self::code(this), output_vreg)
                {
                    if Instruction::has_reference_map(second) {
                        let delayed_reference = DelayedReference {
                            map: Instruction::reference_map(second),
                            operand: MoveOperands::source_mut(gap_move),
                        };
                        ZoneVector::<DelayedReference>::push_back(
                            RegisterAllocationData::delayed_references(Self::data(this)),
                            &raw const delayed_reference,
                        );
                    }
                }
            }
            i += 1;
        }
    }

    /// Phase 2: deconstruct SSA by inserting moves in successors and the headers
    /// of blocks containing phis.
    pub unsafe fn resolve_phis(this: *mut Self) {
        // Process the blocks in reverse order.
        let range = reversed::<
            *const ZoneVector<*mut InstructionBlock>,
            reverse_iterator<*const *mut InstructionBlock>,
            ZoneVector<*mut InstructionBlock>,
        >(InstructionSequence::instruction_blocks(Self::code(this)));
        let mut begin = range.begin();
        let end = range.end();
        while ne::<*mut InstructionBlock>(begin, end) {
            let block = *begin.deref_2();
            TickCounter::tick_and_maybe_enter_safepoint(RegisterAllocationData::tick_counter((*this).data));
            Self::resolve_phis_with_block(this, block);
            reverse_iterator::<*const *mut InstructionBlock>::inc_2(&raw mut begin);
        }
    }

    pub unsafe fn resolve_phis_with_block(this: *mut Self, block: *const InstructionBlock) {
        let range = InstructionBlock::phis(block);
        for phi in rt::values(
            ZoneVector::<*mut PhiInstruction>::begin_const(range),
            ZoneVector::<*mut PhiInstruction>::end_const(range),
        ) {
            let phi_vreg = PhiInstruction::virtual_register(phi);
            let map_value = RegisterAllocationData::initialize_phi_map(Self::data(this), block, phi);
            let output = PhiInstruction::output_mut(phi);
            // Map the destination operands, so the commitment phase can find them.
            let mut i: usize = 0;
            while i < ZoneVector::<i32>::size(PhiInstruction::operands(phi)) {
                let cur_block = InstructionSequence::instruction_block_at(
                    Self::code(this),
                    *ZoneVector::<RpoNumber>::index_const(InstructionBlock::predecessors_const(block), i),
                );
                let input = UnallocatedOperand::with_policy(
                    ExtendedPolicy::REGISTER_OR_SLOT,
                    *ZoneVector::<i32>::index_const(PhiInstruction::operands(phi), i),
                );
                let move_ = RegisterAllocationData::add_gap_move(
                    Self::data(this),
                    InstructionBlock::last_instruction_index(cur_block),
                    GapPosition::END,
                    &raw const input.base,
                    output,
                );
                PhiMapValue::add_operand(map_value, MoveOperands::destination_mut(move_));
                i += 1;
            }
            let live_range = RegisterAllocationData::get_live_range_for(Self::data(this), phi_vreg);
            let gap_index = InstructionBlock::first_instruction_index(block);
            TopLevelLiveRange::record_spill_location(live_range, Self::allocation_zone(this), gap_index, output);
            TopLevelLiveRange::set_spill_start_index(live_range, gap_index);
            // We use the phi-ness of some nodes in some later heuristics.
            TopLevelLiveRange::set_is_phi(live_range, true);
            TopLevelLiveRange::set_is_loop_phi(live_range, InstructionBlock::is_loop_header(block));
        }
    }
}

impl LiveRangeBuilder {
    pub unsafe fn construct(this: *mut Self, data: *mut RegisterAllocationData, local_zone: *mut Zone) {
        (*this).data = data;
        ZoneMapUsePosition::construct(&raw mut (*this).phi_hints, local_zone);
    }

    pub unsafe fn compute_live_out(
        block: *const InstructionBlock,
        data: *mut RegisterAllocationData,
    ) -> *mut SparseBitVector {
        let block_index = InstructionBlock::rpo_number(block).to_size();
        let mut live_out =
            *ZoneVector::<*mut SparseBitVector>::index(RegisterAllocationData::live_out_sets(data), block_index);
        if live_out.is_null() {
            // Compute live out for the given block, except not including backward
            // successor edges.
            let zone = RegisterAllocationData::allocation_zone(data);
            let code = RegisterAllocationData::code(data) as *const InstructionSequence;
            live_out = Zone::make::<SparseBitVector>(zone, SparseBitVector::new(zone));
            // Process all successor blocks.
            let range = InstructionBlock::successors_const(block);
            for succ in rt::each(ZoneVector::<RpoNumber>::begin_const(range), ZoneVector::<RpoNumber>::end_const(range))
            {
                // Add values live on entry to the successor.
                if (*succ).le(InstructionBlock::rpo_number(block)) {
                    continue;
                }
                let live_in = *ZoneVector::<*mut SparseBitVector>::index(
                    RegisterAllocationData::live_in_sets(data),
                    (*succ).to_size(),
                );
                if !live_in.is_null() {
                    SparseBitVector::union_(live_out, live_in);
                }
                // All phi input operands corresponding to this successor edge are live
                // out from this block.
                let successor = InstructionSequence::instruction_block_at_const(code, *succ);
                let index = InstructionBlock::predecessor_index_of(successor, InstructionBlock::rpo_number(block));
                let range_2 = InstructionBlock::phis(successor);
                for phi in rt::values(
                    ZoneVector::<*mut PhiInstruction>::begin_const(range_2),
                    ZoneVector::<*mut PhiInstruction>::end_const(range_2),
                ) {
                    SparseBitVector::add(
                        live_out,
                        *ZoneVector::<i32>::index_const(PhiInstruction::operands(phi), index),
                    );
                }
            }
            *ZoneVector::<*mut SparseBitVector>::index(RegisterAllocationData::live_out_sets(data), block_index) =
                live_out;
        }
        live_out
    }

    /// Liveness analysis support.
    pub unsafe fn add_initial_intervals(
        this: *mut Self,
        block: *const InstructionBlock,
        live_out: *mut SparseBitVector,
    ) {
        // Add an interval that includes the entire block to the live range for
        // each live_out value.
        let start = LifetimePosition::gap_from_instruction_index(InstructionBlock::first_instruction_index(block));
        let end = LifetimePosition::instruction_from_instruction_index(InstructionBlock::last_instruction_index(block))
            .next_start();
        let mut begin = SparseBitVector::begin(live_out);
        let end_2 = SparseBitVector::end(live_out);
        while begin.ne(end_2) {
            let operand_index = begin.deref();
            let range = RegisterAllocationData::get_live_range_for(Self::data(this), operand_index);
            TopLevelLiveRange::add_use_interval(range, start, end, Self::allocation_zone(this));
            SparseBitVectorIterator::inc(&raw mut begin);
        }
    }

    pub unsafe fn fixed_fp_live_range_id(this: *mut Self, index: i32, rep: MachineRepresentation) -> i32 {
        let mut result = index.wrapping_neg().wrapping_sub(1);
        match rep {
            MachineRepresentation::Simd256
            | MachineRepresentation::Simd128
            | MachineRepresentation::Float32
            | MachineRepresentation::Float64 => {
                'case: {
                    'case2: {
                        'case3: {
                            match rep {
                                MachineRepresentation::Simd256 => {}
                                MachineRepresentation::Simd128 => break 'case3,
                                MachineRepresentation::Float32 => break 'case2,
                                _ => break 'case,
                            }
                            result =
                                result
                                    .wrapping_sub(Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER.wrapping_mul(
                                        RegisterConfiguration::num_simd128_registers(Self::config(this)),
                                    ));
                        }
                        result = result.wrapping_sub(
                            Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER
                                .wrapping_mul(RegisterConfiguration::num_float_registers(Self::config(this))),
                        );
                    }
                    result = result.wrapping_sub(
                        Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER
                            .wrapping_mul(RegisterConfiguration::num_double_registers(Self::config(this))),
                    );
                }
                result = result.wrapping_sub(
                    Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER
                        .wrapping_mul(RegisterConfiguration::num_general_registers(Self::config(this))),
                );
            }
            _ => {
                unreachable!();
            }
        }
        result
    }

    pub unsafe fn fixed_live_range_for(this: *mut Self, index: i32, in_deferred: bool) -> *mut TopLevelLiveRange {
        let offset: i32 =
            if in_deferred { RegisterConfiguration::num_general_registers(Self::config(this)) } else { 0 };
        let mut result = *ZoneVector::<*mut TopLevelLiveRange>::index(
            RegisterAllocationData::fixed_live_ranges_mut(Self::data(this)),
            offset.wrapping_add(index) as usize,
        );
        if result.is_null() {
            let rep = InstructionSequence::default_representation();
            result = RegisterAllocationData::new_live_range(
                Self::data(this),
                Self::fixed_live_range_id(offset.wrapping_add(index)),
                rep,
            );
            LiveRange::set_assigned_register(result as *mut LiveRange, index);
            RegisterAllocationData::mark_allocated(Self::data(this), rep, index);
            if in_deferred {
                TopLevelLiveRange::set_deferred_fixed(result);
            }
            *ZoneVector::<*mut TopLevelLiveRange>::index(
                RegisterAllocationData::fixed_live_ranges_mut(Self::data(this)),
                offset.wrapping_add(index) as usize,
            ) = result;
        }
        result
    }

    pub unsafe fn fixed_fp_live_range_for(
        this: *mut Self,
        index: i32,
        rep: MachineRepresentation,
        in_deferred: bool,
    ) -> *mut TopLevelLiveRange {
        let mut num_regs = RegisterConfiguration::num_double_registers(Self::config(this));
        let mut live_ranges = RegisterAllocationData::fixed_double_live_ranges(Self::data(this));
        if matches!(FP_ALIASING, AliasingKind::Combine) {
            match rep {
                MachineRepresentation::Float16 | MachineRepresentation::Float32 => {
                    num_regs = RegisterConfiguration::num_float_registers(Self::config(this));
                    live_ranges = RegisterAllocationData::fixed_float_live_ranges(Self::data(this));
                }
                MachineRepresentation::Simd128 => {
                    num_regs = RegisterConfiguration::num_simd128_registers(Self::config(this));
                    live_ranges = RegisterAllocationData::fixed_simd128_live_ranges(Self::data(this));
                }
                _ => {}
            }
        }
        let offset: i32 = if in_deferred { num_regs } else { 0 };
        let mut result = *ZoneVector::<*mut TopLevelLiveRange>::index(live_ranges, offset.wrapping_add(index) as usize);
        if result.is_null() {
            result = RegisterAllocationData::new_live_range(
                Self::data(this),
                Self::fixed_fp_live_range_id(this, offset.wrapping_add(index), rep),
                rep,
            );
            LiveRange::set_assigned_register(result as *mut LiveRange, index);
            RegisterAllocationData::mark_allocated(Self::data(this), rep, index);
            if in_deferred {
                TopLevelLiveRange::set_deferred_fixed(result);
            }
            *ZoneVector::<*mut TopLevelLiveRange>::index(live_ranges, offset.wrapping_add(index) as usize) = result;
        }
        result
    }

    pub unsafe fn fixed_simd128_live_range_for(
        this: *mut Self,
        index: i32,
        in_deferred: bool,
    ) -> *mut TopLevelLiveRange {
        let num_regs = RegisterConfiguration::num_simd128_registers(Self::config(this));
        let live_ranges = RegisterAllocationData::fixed_simd128_live_ranges(Self::data(this));
        let offset: i32 = if in_deferred { num_regs } else { 0 };
        let mut result = *ZoneVector::<*mut TopLevelLiveRange>::index(live_ranges, offset.wrapping_add(index) as usize);
        if result.is_null() {
            result = RegisterAllocationData::new_live_range(
                Self::data(this),
                Self::fixed_fp_live_range_id(this, offset.wrapping_add(index), MachineRepresentation::Simd128),
                MachineRepresentation::Simd128,
            );
            LiveRange::set_assigned_register(result as *mut LiveRange, index);
            RegisterAllocationData::mark_allocated(Self::data(this), MachineRepresentation::Simd128, index);
            if in_deferred {
                TopLevelLiveRange::set_deferred_fixed(result);
            }
            *ZoneVector::<*mut TopLevelLiveRange>::index(live_ranges, offset.wrapping_add(index) as usize) = result;
        }
        result
    }

    pub unsafe fn live_range_for(
        this: *mut Self,
        operand: *mut InstructionOperand,
        in_deferred: bool,
    ) -> *mut TopLevelLiveRange {
        if (*operand).is_unallocated() {
            RegisterAllocationData::get_live_range_for(
                Self::data(this),
                (*UnallocatedOperand::cast(operand)).virtual_register(),
            )
        } else if (*operand).is_constant() {
            RegisterAllocationData::get_live_range_for(
                Self::data(this),
                (*ConstantOperand::cast(operand)).virtual_register(),
            )
        } else if InstructionOperand::is_register(operand) {
            Self::fixed_live_range_for(
                this,
                (*LocationOperand::cast(operand)).get_register().base.code() as i32,
                in_deferred,
            )
        } else if InstructionOperand::is_fp_register(operand) {
            let op = LocationOperand::cast(operand);
            if matches!(FP_ALIASING, AliasingKind::Independent)
                && matches!((*op).representation(), MachineRepresentation::Simd128)
            {
                return Self::fixed_simd128_live_range_for(this, (*op).register_code(), in_deferred);
            }
            Self::fixed_fp_live_range_for(this, (*op).register_code(), (*op).representation(), in_deferred)
        } else {
            std::ptr::null_mut::<TopLevelLiveRange>()
        }
    }

    pub unsafe fn new_use_position_with_operand(
        this: *mut Self,
        pos: LifetimePosition,
        operand: *mut InstructionOperand,
        hint: *mut rt::c_void,
        hint_type: UsePositionHintType,
    ) -> *mut UsePosition {
        Zone::make_use_position(Self::allocation_zone(this), pos, operand, hint, hint_type)
    }

    /// Helper methods for building intervals.
    pub unsafe fn define_void(
        this: *mut Self,
        position: LifetimePosition,
        operand: *mut InstructionOperand,
        hint: *mut rt::c_void,
        hint_type: UsePositionHintType,
        in_deferred: bool,
    ) -> *mut UsePosition {
        let range = Self::live_range_for(this, operand, in_deferred);
        if range.is_null() {
            return std::ptr::null_mut::<UsePosition>();
        }
        if LiveRange::is_empty(range as *const LiveRange) || LiveRange::start(range as *const LiveRange).gt(position) {
            // Can happen if there is a definition without use.
            TopLevelLiveRange::add_use_interval(range, position, position.next_start(), Self::allocation_zone(this));
            TopLevelLiveRange::add_use_position(
                range,
                Self::new_use_position(this, position.next_start()),
                Self::allocation_zone(this),
            );
        } else {
            TopLevelLiveRange::shorten_to(range, position);
        }
        if !(*operand).is_unallocated() {
            return std::ptr::null_mut::<UsePosition>();
        }
        let unalloc_operand = UnallocatedOperand::cast(operand);
        let use_pos = Self::new_use_position_with_operand(
            this,
            position,
            unalloc_operand as *mut InstructionOperand,
            hint,
            hint_type,
        );
        TopLevelLiveRange::add_use_position(range, use_pos, Self::allocation_zone(this));
        use_pos
    }

    pub unsafe fn use_void(
        this: *mut Self,
        block_start: LifetimePosition,
        position: LifetimePosition,
        operand: *mut InstructionOperand,
        hint: *mut rt::c_void,
        hint_type: UsePositionHintType,
        in_deferred: bool,
    ) -> *mut UsePosition {
        let range = Self::live_range_for(this, operand, in_deferred);
        if range.is_null() {
            return std::ptr::null_mut::<UsePosition>();
        }
        let mut use_pos: *mut UsePosition = std::ptr::null_mut::<UsePosition>();
        if (*operand).is_unallocated() {
            let unalloc_operand = UnallocatedOperand::cast(operand);
            use_pos = Self::new_use_position_with_operand(
                this,
                position,
                unalloc_operand as *mut InstructionOperand,
                hint,
                hint_type,
            );
            TopLevelLiveRange::add_use_position(range, use_pos, Self::allocation_zone(this));
        }
        TopLevelLiveRange::add_use_interval(range, block_start, position, Self::allocation_zone(this));
        use_pos
    }

    pub unsafe fn process_instructions(this: *mut Self, block: *const InstructionBlock, live: *mut SparseBitVector) {
        let block_start = InstructionBlock::first_instruction_index(block);
        let block_start_position = LifetimePosition::gap_from_instruction_index(block_start);
        let mut fixed_float_live_ranges = false;
        let mut fixed_simd128_live_ranges = false;
        if matches!(FP_ALIASING, AliasingKind::Combine) {
            let mask = InstructionSequence::representation_mask(RegisterAllocationData::code(Self::data(this)));
            fixed_float_live_ranges = (mask & FLOAT32_BIT) != 0;
            fixed_simd128_live_ranges = (mask & SIMD128_BIT) != 0;
        } else if matches!(FP_ALIASING, AliasingKind::Independent) {
            let mask = InstructionSequence::representation_mask(RegisterAllocationData::code(Self::data(this)));
            fixed_simd128_live_ranges = (mask & SIMD128_BIT) != 0;
        }
        let in_deferred = InstructionBlock::is_deferred(block);
        let mut index = InstructionBlock::last_instruction_index(block);
        while index >= block_start {
            let mut curr_position = LifetimePosition::instruction_from_instruction_index(index);
            let instr = InstructionSequence::instruction_at(Self::code(this), index);
            // Process output, inputs, and temps of this instruction.
            let mut i: usize = 0;
            while i < Instruction::output_count(instr) {
                let output = Instruction::output_at_mut(instr, i);
                if (*output).is_unallocated() {
                    // Unsupported.
                    let out_vreg = (*UnallocatedOperand::cast(output)).virtual_register();
                    SparseBitVector::remove(live, out_vreg);
                } else if (*output).is_constant() {
                    let out_vreg = (*ConstantOperand::cast(output)).virtual_register();
                    SparseBitVector::remove(live, out_vreg);
                }
                if InstructionBlock::is_handler(block)
                    && index == block_start
                    && (*output).is_allocated()
                    && InstructionOperand::is_register(output)
                    && (*AllocatedOperand::cast(output)).base.get_register().base.eq(RETURN_REGISTER0.base)
                {
                    // The register defined here is blocked from gap start - it is the
                    // exception value.
                    // TODO(mtrofin): should we explore an explicit opcode for
                    // the first instruction in the handler?
                    Self::define(this, LifetimePosition::gap_from_instruction_index(index), output, in_deferred);
                } else {
                    Self::define(this, curr_position, output, in_deferred);
                }
                i += 1;
            }
            if Instruction::clobbers_registers(instr) {
                let mut i: i32 = 0;
                while i < RegisterConfiguration::num_allocatable_general_registers(Self::config(this)) {
                    // Create a UseInterval at this instruction for all fixed registers,
                    // (including the instruction outputs). Adding another UseInterval here
                    // is OK because add_use_interval will just merge it with the existing
                    // one at the end of the range.
                    let code = RegisterConfiguration::get_allocatable_general_code(Self::config(this), i);
                    let range = Self::fixed_live_range_for(this, code, in_deferred);
                    TopLevelLiveRange::add_use_interval(
                        range,
                        curr_position,
                        curr_position.end(),
                        Self::allocation_zone(this),
                    );
                    i += 1;
                }
            }
            if Instruction::clobbers_double_registers(instr) {
                let mut i: i32 = 0;
                while i < RegisterConfiguration::num_allocatable_double_registers(Self::config(this)) {
                    // Add a UseInterval for all DoubleRegisters. See comment above for
                    // general registers.
                    let code = RegisterConfiguration::get_allocatable_double_code(Self::config(this), i);
                    let range = Self::fixed_fp_live_range_for(this, code, MachineRepresentation::Float64, in_deferred);
                    TopLevelLiveRange::add_use_interval(
                        range,
                        curr_position,
                        curr_position.end(),
                        Self::allocation_zone(this),
                    );
                    i += 1;
                }
                // Clobber fixed float registers on archs with non-simple aliasing.
                if matches!(FP_ALIASING, AliasingKind::Combine) {
                    if fixed_float_live_ranges {
                        let mut i: i32 = 0;
                        while i < RegisterConfiguration::num_allocatable_float_registers(Self::config(this)) {
                            // Add a UseInterval for all FloatRegisters. See comment above for
                            // general registers.
                            let code = RegisterConfiguration::get_allocatable_float_code(Self::config(this), i);
                            let range =
                                Self::fixed_fp_live_range_for(this, code, MachineRepresentation::Float32, in_deferred);
                            TopLevelLiveRange::add_use_interval(
                                range,
                                curr_position,
                                curr_position.end(),
                                Self::allocation_zone(this),
                            );
                            i += 1;
                        }
                    }
                    if fixed_simd128_live_ranges {
                        let mut i: i32 = 0;
                        while i < RegisterConfiguration::num_allocatable_simd128_registers(Self::config(this)) {
                            let code = RegisterConfiguration::get_allocatable_simd128_code(Self::config(this), i);
                            let range =
                                Self::fixed_fp_live_range_for(this, code, MachineRepresentation::Simd128, in_deferred);
                            TopLevelLiveRange::add_use_interval(
                                range,
                                curr_position,
                                curr_position.end(),
                                Self::allocation_zone(this),
                            );
                            i += 1;
                        }
                    }
                } else if matches!(FP_ALIASING, AliasingKind::Independent) {
                    if fixed_simd128_live_ranges {
                        let mut i: i32 = 0;
                        while i < RegisterConfiguration::num_allocatable_simd128_registers(Self::config(this)) {
                            let code = RegisterConfiguration::get_allocatable_simd128_code(Self::config(this), i);
                            let range = Self::fixed_simd128_live_range_for(this, code, in_deferred);
                            TopLevelLiveRange::add_use_interval(
                                range,
                                curr_position,
                                curr_position.end(),
                                Self::allocation_zone(this),
                            );
                            i += 1;
                        }
                    }
                }
            }
            let mut i: usize = 0;
            while i < Instruction::input_count(instr) {
                'next: {
                    let input = Instruction::input_at_mut(instr, i);
                    if (*input).is_immediate() {
                        // Ignore immediates.
                        break 'next;
                    }
                    let use_pos: LifetimePosition =
                        if (*input).is_unallocated() && (*UnallocatedOperand::cast(input)).is_used_at_start() {
                            curr_position
                        } else {
                            curr_position.end()
                        };
                    if (*input).is_unallocated() {
                        let unalloc = UnallocatedOperand::cast(input);
                        let vreg = (*unalloc).virtual_register();
                        SparseBitVector::add(live, vreg);
                        if (*unalloc).has_slot_policy() {
                            TopLevelLiveRange::register_slot_use(
                                RegisterAllocationData::get_live_range_for(Self::data(this), vreg),
                                if in_deferred { SlotUseKind::DeferredSlotUse } else { SlotUseKind::GeneralSlotUse },
                            );
                        }
                    }
                    Self::use_(this, block_start_position, use_pos, input, in_deferred);
                }
                i += 1;
            }
            let mut i: usize = 0;
            while i < Instruction::temp_count(instr) {
                'next: {
                    let temp = Instruction::temp_at_mut(instr, i);
                    // Unsupported.
                    if Instruction::clobbers_temps(instr) {
                        if InstructionOperand::is_register(temp) {
                            break 'next;
                        }
                        if (*temp).is_unallocated() {
                            let temp_unalloc = UnallocatedOperand::cast(temp);
                            if (*temp_unalloc).has_fixed_policy() {
                                break 'next;
                            }
                        }
                    }
                    Self::use_(this, block_start_position, curr_position.end(), temp, in_deferred);
                    Self::define(this, curr_position, temp, in_deferred);
                }
                i += 1;
            }
            // Process the moves of the instruction's gaps, making their sources live.
            curr_position = curr_position.prev_start();
            for position in rt::each_in(PROCESS_INSTRUCTIONS_POSITIONS.p()) {
                let move_ = Instruction::get_parallel_move(instr, *position);
                if move_.is_null() {
                    continue;
                }
                if matches!(*position, GapPosition::END) {
                    curr_position = curr_position.end();
                } else {
                    curr_position = curr_position.start();
                }
                for cur in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(move_ as *mut ZoneVector<*mut MoveOperands>),
                    ZoneVector::<*mut MoveOperands>::end(move_ as *mut ZoneVector<*mut MoveOperands>),
                ) {
                    let from = MoveOperands::source_mut(cur);
                    let to = MoveOperands::destination_mut(cur);
                    let mut hint = to as *mut rt::c_void;
                    let mut hint_type = UsePosition::hint_type_for_operand(to);
                    let mut to_use: *mut UsePosition = std::ptr::null_mut::<UsePosition>();
                    let mut phi_vreg: i32 = -1;
                    if (*to).is_unallocated() {
                        let to_vreg = UnallocatedOperand::cast_instruction_operand(to).virtual_register();
                        let to_range = RegisterAllocationData::get_live_range_for(Self::data(this), to_vreg);
                        if TopLevelLiveRange::is_phi(to_range) {
                            phi_vreg = to_vreg;
                            if TopLevelLiveRange::is_loop_phi(to_range) {
                                hint_type = UsePositionHintType::Phi;
                                hint = RegisterAllocationData::get_phi_map_value_for(Self::data(this), to_vreg)
                                    as *mut rt::c_void;
                            } else {
                                hint_type = UsePositionHintType::None;
                                hint = std::ptr::null_mut::<rt::c_void>();
                            }
                        } else if SparseBitVector::contains(live, to_vreg) {
                            to_use = Self::define_void(
                                this,
                                curr_position,
                                to,
                                from as *mut rt::c_void,
                                UsePosition::hint_type_for_operand(from),
                                in_deferred,
                            );
                            SparseBitVector::remove(live, to_vreg);
                        } else {
                            MoveOperands::eliminate(cur);
                            continue;
                        }
                    } else {
                        Self::define(this, curr_position, to, in_deferred);
                    }
                    let from_use =
                        Self::use_void(this, block_start_position, curr_position, from, hint, hint_type, in_deferred);
                    // Mark range live.
                    if (*from).is_unallocated() {
                        SparseBitVector::add(
                            live,
                            UnallocatedOperand::cast_instruction_operand(from).virtual_register(),
                        );
                    }
                    // When the value is moved to a register to meet input constraints,
                    // we should consider this value use similar as a register use in the
                    // backward spilling heuristics, even though this value use is not
                    // register benefical at the allocate_blocked_reg stage.
                    if InstructionOperand::is_any_register(to)
                        || ((*to).is_unallocated() && (*UnallocatedOperand::cast(to)).has_register_policy())
                    {
                        UsePosition::set_spill_detrimental(from_use);
                    }
                    // Resolve use position hints just created.
                    if !to_use.is_null() && !from_use.is_null() {
                        UsePosition::resolve_hint(to_use, from_use);
                        UsePosition::resolve_hint(from_use, to_use);
                    }
                    // Potentially resolve phi hint.
                    if phi_vreg != -1 {
                        Self::resolve_phi_hint(this, from, from_use);
                    }
                }
            }
            index = index.wrapping_sub(1);
        }
    }
}

/// Process the moves of the instruction's gaps, making their sources live.
pub static PROCESS_INSTRUCTIONS_POSITIONS: rt::Const<[GapPosition; 2]> =
    rt::Const::new([GapPosition::END, GapPosition::START]);

impl LiveRangeBuilder {
    pub unsafe fn process_phis(this: *mut Self, block: *const InstructionBlock, live: *mut SparseBitVector) {
        let range = InstructionBlock::phis(block);
        for phi in rt::values(
            ZoneVector::<*mut PhiInstruction>::begin_const(range),
            ZoneVector::<*mut PhiInstruction>::end_const(range),
        ) {
            // The live range interval already ends at the first instruction of the
            // block.
            let phi_vreg = PhiInstruction::virtual_register(phi);
            SparseBitVector::remove(live, phi_vreg);
            // Select a hint from a predecessor block that precedes this block in the
            // rpo order. In order of priority:
            // - Avoid hints from deferred blocks.
            // - Prefer hints from allocated (or explicit) operands.
            // - Prefer hints from empty blocks (containing just parallel moves and a
            //   jump). In these cases, if we can elide the moves, the jump threader
            //   is likely to be able to elide the jump.
            // The enforcement of hinting in rpo order is required because hint
            // resolution that happens later in the compiler pipeline visits
            // instructions in reverse rpo order, relying on the fact that phis are
            // encountered before their hints.
            let mut hint: *mut InstructionOperand = std::ptr::null_mut::<InstructionOperand>();
            let mut hint_preference: i32 = 0;
            // The cost of hinting increases with the number of predecessors. At the
            // same time, the typical benefit decreases, since this hinting only
            // optimises the execution path through one predecessor. A limit of 2 is
            // sufficient to hit the common if/else pattern.
            let mut predecessor_limit: i32 = 2;
            let range_2 = InstructionBlock::predecessors_const(block);
            for predecessor in
                rt::values(ZoneVector::<RpoNumber>::begin_const(range_2), ZoneVector::<RpoNumber>::end_const(range_2))
            {
                let predecessor_block =
                    InstructionSequence::instruction_block_at(Self::code(this), predecessor) as *const InstructionBlock;
                // Only take hints from earlier rpo numbers.
                if predecessor.ge(InstructionBlock::rpo_number(block)) {
                    continue;
                }
                // Look up the predecessor instruction.
                let predecessor_instr = get_last_instruction(Self::code(this), predecessor_block) as *const Instruction;
                let mut predecessor_hint: *mut InstructionOperand = std::ptr::null_mut::<InstructionOperand>();
                // Phis are assigned in the END position of the last instruction in each
                // predecessor block.
                let range_3 = Instruction::get_parallel_move_const(predecessor_instr, GapPosition::END);
                for move_ in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin_const(range_3 as *const ZoneVector<*mut MoveOperands>),
                    ZoneVector::<*mut MoveOperands>::end_const(range_3 as *const ZoneVector<*mut MoveOperands>),
                ) {
                    let to = MoveOperands::destination_mut(move_);
                    if (*to).is_unallocated()
                        && UnallocatedOperand::cast_instruction_operand(to).virtual_register() == phi_vreg
                    {
                        predecessor_hint = MoveOperands::source_mut(move_);
                        break;
                    }
                }
                // For each predecessor, generate a score according to the priorities
                // described above, and pick the best one. Flags in higher-order bits have
                // a higher priority than those in lower-order bits.
                let mut predecessor_hint_preference: i32 = 0;
                let not_deferred_block_preference: i32 = 1 << 2;
                let move_is_allocated_preference: i32 = 1 << 1;
                let block_is_empty_preference: i32 = 1 << 0;
                // - Avoid hints from deferred blocks.
                if !InstructionBlock::is_deferred(predecessor_block) {
                    predecessor_hint_preference |= not_deferred_block_preference;
                }
                // - Prefer hints from allocated operands.
                //
                // Already-allocated operands are typically assigned using the parallel
                // moves on the last instruction. For example:
                //
                //      gap (v101 = [x0|R|w32]) (v100 = v101)
                //      ArchJmp
                //    ...
                //    phi: v100 = v101 v102
                //
                // We have already found the END move, so look for a matching START move
                // from an allocated operand.
                //
                // Note that we cannot simply look up data()->live_ranges()[vreg] here
                // because the live ranges are still being built when this function is
                // called.
                // TODO(v8): Find a way to separate hinting from live range analysis in
                // build_live_ranges so that we can use the O(1) live-range look-up.
                let moves = Instruction::get_parallel_move_const(predecessor_instr, GapPosition::START);
                if !moves.is_null() {
                    for move_ in rt::values(
                        ZoneVector::<*mut MoveOperands>::begin_const(moves as *const ZoneVector<*mut MoveOperands>),
                        ZoneVector::<*mut MoveOperands>::end_const(moves as *const ZoneVector<*mut MoveOperands>),
                    ) {
                        let to = MoveOperands::destination_mut(move_);
                        if InstructionOperand::equals(predecessor_hint, to) {
                            if (*MoveOperands::source_mut(move_)).is_allocated() {
                                predecessor_hint_preference |= move_is_allocated_preference;
                            }
                            break;
                        }
                    }
                }
                // - Prefer hints from empty blocks.
                if InstructionBlock::last_instruction_index(predecessor_block)
                    == InstructionBlock::first_instruction_index(predecessor_block)
                {
                    predecessor_hint_preference |= block_is_empty_preference;
                }
                if hint.is_null() || predecessor_hint_preference > hint_preference {
                    // Take the hint from this predecessor.
                    hint = predecessor_hint;
                    hint_preference = predecessor_hint_preference;
                }
                predecessor_limit = predecessor_limit.wrapping_sub(1);
                if predecessor_limit <= 0 {
                    break;
                }
            }
            let block_start =
                LifetimePosition::gap_from_instruction_index(InstructionBlock::first_instruction_index(block));
            let use_pos = Self::define_void(
                this,
                block_start,
                PhiInstruction::output_mut(phi),
                hint as *mut rt::c_void,
                UsePosition::hint_type_for_operand(hint),
                InstructionBlock::is_deferred(block),
            );
            Self::map_phi_hint(this, hint, use_pos);
        }
    }

    pub unsafe fn process_loop_header(this: *mut Self, block: *const InstructionBlock, live: *mut SparseBitVector) {
        // Add a live range stretching from the first loop instruction to the last
        // for each value live on entry to the header.
        let start = LifetimePosition::gap_from_instruction_index(InstructionBlock::first_instruction_index(block));
        let end = LifetimePosition::gap_from_instruction_index(InstructionSequence::last_loop_instruction_index(
            Self::code(this),
            block,
        ))
        .next_full_start();
        let mut begin = SparseBitVector::begin(live);
        let end_2 = SparseBitVector::end(live);
        while begin.ne(end_2) {
            let operand_index = begin.deref();
            let range = RegisterAllocationData::get_live_range_for(Self::data(this), operand_index);
            TopLevelLiveRange::ensure_interval(range, start, end, Self::allocation_zone(this));
            SparseBitVectorIterator::inc(&raw mut begin);
        }
        // Insert all values into the live in sets of all blocks in the loop.
        let mut i = InstructionBlock::rpo_number(block).to_int().wrapping_add(1);
        while i < InstructionBlock::loop_end(block).to_int() {
            SparseBitVector::union_(
                *ZoneVector::<*mut SparseBitVector>::index(Self::live_in_sets(this), i as usize),
                live,
            );
            i += 1;
        }
    }

    /// Phase 3: compute liveness of all virtual register.
    pub unsafe fn build_live_ranges(this: *mut Self) {
        // Process the blocks in reverse order.
        let mut block_id = InstructionSequence::instruction_block_count(Self::code(this)).wrapping_sub(1);
        while block_id >= 0 {
            TickCounter::tick_and_maybe_enter_safepoint(RegisterAllocationData::tick_counter((*this).data));
            let block = InstructionSequence::instruction_block_at(Self::code(this), RpoNumber::from_int(block_id));
            let live = Self::compute_live_out(block, Self::data(this));
            // Initially consider all live_out values live for the entire block. We
            // will shorten these intervals if necessary.
            Self::add_initial_intervals(this, block, live);
            // Process the instructions in reverse order, generating and killing
            // live values.
            Self::process_instructions(this, block, live);
            // All phi output operands are killed by this block.
            Self::process_phis(this, block, live);
            // Now live is live_in for this block except not including values live
            // out on backward successor edges.
            if InstructionBlock::is_loop_header(block) {
                Self::process_loop_header(this, block, live);
            }
            *ZoneVector::<*mut SparseBitVector>::index(Self::live_in_sets(this), block_id as usize) = live;
            block_id -= 1;
        }
        // Postprocess the ranges.
        let live_ranges_size =
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this)));
        let range = RegisterAllocationData::live_ranges_mut(Self::data(this));
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range),
            ZoneVector::<*mut TopLevelLiveRange>::end(range),
        ) {
            TickCounter::tick_and_maybe_enter_safepoint(RegisterAllocationData::tick_counter((*this).data));
            // TODO(neis): crbug.com/831822
            let _cmp = cmp_eq_impl_usize_2(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this))),
            );
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == data()->live_ranges().size()");
            // Give slots to all ranges with a non fixed slot use.
            if TopLevelLiveRange::has_slot_use(range) && TopLevelLiveRange::has_no_spill_type(range) {
                RegisterAllocationData::assign_spill_range_to_live_range(Self::data(this), range);
            }
            // TODO(bmeurer): This is a horrible hack to make sure that for constant
            // live ranges, every use requires the constant to be in a register.
            // Without this hack, all uses with "any" policy would get the constant
            // operand assigned.
            if TopLevelLiveRange::has_spill_operand(range)
                && (*TopLevelLiveRange::get_spill_operand(range)).is_constant()
            {
                let range_2 = LiveRange::positions(range as *const LiveRange);
                for pos in rt::values(range_2.begin(), range_2.end()) {
                    if matches!(UsePosition::type_(pos), UsePositionType::RequiresSlot)
                        || matches!(UsePosition::type_(pos), UsePositionType::RegisterOrSlotOrConstant)
                    {
                        continue;
                    }
                    let mut new_type = UsePositionType::RegisterOrSlot;
                    // Can't mark phis as needing a register.
                    if !UsePosition::pos(pos).is_gap_position() {
                        new_type = UsePositionType::RequiresRegister;
                    }
                    UsePosition::set_register_beneficial(pos, new_type);
                }
            }
        }
        let range_2 = RegisterAllocationData::preassigned_slot_ranges(Self::data(this));
        for preassigned in
            rt::values(ZoneVectorTopLevelLiveRange::begin(range_2), ZoneVectorTopLevelLiveRange::end(range_2))
        {
            let range = preassigned.first;
            let slot_id = preassigned.second;
            let spill: *mut SpillRange = if TopLevelLiveRange::has_spill_range(range) {
                TopLevelLiveRange::get_spill_range(range)
            } else {
                RegisterAllocationData::assign_spill_range_to_live_range(Self::data(this), range)
            };
            SpillRange::set_assigned_slot(spill, slot_id);
        }
    }

    pub unsafe fn map_phi_hint(this: *mut Self, operand: *mut InstructionOperand, use_pos: *mut UsePosition) {
        MapUsePosition::insert_pair::<(), ()>(
            &raw mut (*this).phi_hints.base,
            &mut make_pair::<*mut InstructionOperand, *mut UsePosition>(operand, use_pos),
        );
    }

    pub unsafe fn resolve_phi_hint(this: *mut Self, operand: *mut InstructionOperand, use_pos: *mut UsePosition) {
        let it = MapUsePosition::find(&raw mut (*this).phi_hints.base, &raw const operand);
        if map::eq::<*mut InstructionOperand, *mut UsePosition, TreeNodeUsePosition>(
            it,
            MapUsePosition::end(&raw mut (*this).phi_hints.base),
        ) {
            return;
        }
        UsePosition::resolve_hint((*__map_iterator::<TreeIteratorUsePosition>::arrow(&raw const it)).second, use_pos);
    }
}

impl BundleBuilder {
    pub unsafe fn build_bundles(this: *mut Self) {
        trace!(c"Build bundles\n".as_ptr());
        // Process the blocks in reverse order.
        let mut block_id = InstructionSequence::instruction_block_count((*this).code()).wrapping_sub(1);
        while block_id >= 0 {
            let block = InstructionSequence::instruction_block_at((*this).code(), RpoNumber::from_int(block_id));
            trace!(c"Block B%d\n".as_ptr(), block_id);
            let range = InstructionBlock::phis(block);
            for phi in rt::values(
                ZoneVector::<*mut PhiInstruction>::begin_const(range),
                ZoneVector::<*mut PhiInstruction>::end_const(range),
            ) {
                let out_range =
                    RegisterAllocationData::get_live_range_for((*this).data(), PhiInstruction::virtual_register(phi));
                let mut out = TopLevelLiveRange::get_bundle(out_range);
                if out.is_null() {
                    out = Zone::make::<LiveRangeBundle>(
                        RegisterAllocationData::allocation_zone((*this).data()),
                        LiveRangeBundle::new(RegisterAllocationData::allocation_zone((*this).data()), {
                            let v = (*this).next_bundle_id;
                            (*this).next_bundle_id = v.wrapping_add(1);
                            v
                        }),
                    );
                    LiveRangeBundle::try_add_range(out, out_range);
                }
                trace!(
                    c"Processing phi for v%d with %d:%d\n".as_ptr(),
                    PhiInstruction::virtual_register(phi),
                    TopLevelLiveRange::vreg(LiveRange::top_level(out_range as *mut LiveRange)),
                    LiveRange::relative_id(out_range as *const LiveRange)
                );
                let mut phi_interferes_with_backedge_input = false;
                let range_2 = PhiInstruction::operands(phi);
                for input in rt::values(ZoneVector::<i32>::begin_const(range_2), ZoneVector::<i32>::end_const(range_2))
                {
                    let input_range = RegisterAllocationData::get_live_range_for((*this).data(), input);
                    trace!(
                        c"Input value v%d with range %d:%d\n".as_ptr(),
                        input,
                        TopLevelLiveRange::vreg(LiveRange::top_level(input_range as *mut LiveRange)),
                        LiveRange::relative_id(input_range as *const LiveRange)
                    );
                    let input_bundle = TopLevelLiveRange::get_bundle(input_range);
                    if !input_bundle.is_null() {
                        trace!(c"Merge\n".as_ptr());
                        let merged = LiveRangeBundle::try_merge(out, input_bundle);
                        if !merged.is_null() {
                            out = merged;
                            trace!(
                                c"Merged %d and %d to %d\n".as_ptr(),
                                PhiInstruction::virtual_register(phi),
                                input,
                                LiveRangeBundle::id(out)
                            );
                        } else if LiveRange::start(input_range as *const LiveRange)
                            .gt(LiveRange::start(out_range as *const LiveRange))
                        {
                            // We are only interested in values defined after the phi, because
                            // those are values that will go over a back-edge.
                            phi_interferes_with_backedge_input = true;
                        }
                    } else {
                        trace!(c"Add\n".as_ptr());
                        if LiveRangeBundle::try_add_range(out, input_range) {
                            trace!(
                                c"Added %d and %d to %d\n".as_ptr(),
                                PhiInstruction::virtual_register(phi),
                                input,
                                LiveRangeBundle::id(out)
                            );
                        } else if LiveRange::start(input_range as *const LiveRange)
                            .gt(LiveRange::start(out_range as *const LiveRange))
                        {
                            // We are only interested in values defined after the phi, because
                            // those are values that will go over a back-edge.
                            phi_interferes_with_backedge_input = true;
                        }
                    }
                }
                // Spilling the phi at the loop header is not beneficial if there is
                // a back-edge with an input for the phi that interferes with the phi's
                // value, because in case that input gets spilled it might introduce
                // a stack-to-stack move at the back-edge.
                if phi_interferes_with_backedge_input {
                    TopLevelLiveRange::set_spilling_at_loop_header_not_beneficial(LiveRange::top_level(
                        out_range as *mut LiveRange,
                    ));
                }
            }
            trace!(c"Done block B%d\n".as_ptr(), block_id);
            block_id -= 1;
        }
    }
}

impl LiveRangeBundle {
    pub unsafe fn try_add_range(this: *mut Self, range: *mut TopLevelLiveRange) -> bool {
        // We may only add a new live range if its use intervals do not
        // overlap with existing intervals in the bundle.
        if OptionalUseInterval::to_bool_4(&are_use_intervals_intersecting::<DoubleEndedSplitVector<UseInterval>>(
            &raw const (*this).intervals,
            LiveRange::intervals(range as *const LiveRange),
        )) {
            return false;
        }
        Self::add_range(this, range);
        true
    }

    pub unsafe fn add_range(this: *mut Self, range: *mut TopLevelLiveRange) {
        let range_insert_it =
            lower_bound_with_comp_ptr::<*mut TopLevelLiveRange, *mut TopLevelLiveRange, LiveRangeOrdering>(
                ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut (*this).ranges),
                ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut (*this).ranges),
                &raw const range,
                rt::zeroed!(LiveRangeOrdering),
            );
        // TODO(dlehmann): We might save some memory by using
        // `DoubleEndedSplitVector::insert<Front>()` here: Since we add ranges
        // mostly backwards, ranges with an earlier `start()` are inserted mostly
        // at the front.
        ZoneVector::<*mut TopLevelLiveRange>::insert_ptr_3(
            &raw mut (*this).ranges,
            range_insert_it,
            1,
            &raw const range,
        );
        TopLevelLiveRange::set_bundle(range, this);
        // We also tried `std::merge`ing the sorted vectors of `intervals` directly,
        // but it turns out the (always happening) copies are more expensive
        // than the (apparently seldom) copies due to insertion in the middle.
        let range_2 = LiveRange::intervals(range as *const LiveRange);
        for interval in rt::values(
            DoubleEndedSplitVector::<UseInterval>::begin_const(range_2),
            DoubleEndedSplitVector::<UseInterval>::end_const(range_2),
        ) {
            let interval_insert_it = lower_bound::<*mut UseInterval, UseInterval>(
                ZoneVector::<UseInterval>::begin(&raw mut (*this).intervals),
                ZoneVector::<UseInterval>::end(&raw mut (*this).intervals),
                &raw const interval,
            );
            ZoneVector::<UseInterval>::insert_ptr_3(
                &raw mut (*this).intervals,
                interval_insert_it,
                1,
                &raw const interval,
            );
        }
    }

    /// If merging is possible, merge either {lhs} into {rhs} or {rhs} into
    /// {lhs}, clear the source and return the result. Otherwise return nullptr.
    pub unsafe fn try_merge(mut lhs: *mut Self, mut rhs: *mut Self) -> *mut Self {
        if rhs == lhs {
            return lhs;
        }
        let mut found = are_use_intervals_intersecting::<ZoneVector<UseInterval>>(
            &raw const (*lhs).intervals,
            &raw const (*rhs).intervals,
        );
        if OptionalUseInterval::to_bool_4(&raw const found) {
            let pair { first: interval1, second: interval2 } = *OptionalUseInterval::deref_mut_4(&raw mut found);
            if FlagValues::TRACE_TURBO_ALLOC.to_bool() {
                print_f(
                    c"No merge %d:%d %d:%d\n".as_ptr(),
                    rt::va!(
                        interval1.start().value(),
                        interval1.end().value(),
                        interval2.start().value(),
                        interval2.end().value()
                    ),
                );
            }
            return std::ptr::null_mut::<Self>();
        }
        // Uses are disjoint, merging is possible.

        // Merge the smaller bundle into the bigger.
        if ZoneVector::<UseInterval>::size(&raw const (*lhs).intervals)
            < ZoneVector::<UseInterval>::size(&raw const (*rhs).intervals)
        {
            swap_ref::<*mut Self>(&raw mut lhs, &raw mut rhs);
        }
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut (*rhs).ranges),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut (*rhs).ranges),
        ) {
            Self::add_range(lhs, range);
        }
        ZoneVector::<*mut TopLevelLiveRange>::clear(&raw mut (*rhs).ranges);
        ZoneVector::<UseInterval>::clear(&raw mut (*rhs).intervals);
        lhs
    }

    pub unsafe fn merge_spill_ranges_and_clear(this: *mut Self) {
        let mut target: *mut SpillRange = std::ptr::null_mut::<SpillRange>();
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut (*this).ranges),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut (*this).ranges),
        ) {
            if TopLevelLiveRange::has_spill_range(LiveRange::top_level(range as *mut LiveRange)) {
                let current = TopLevelLiveRange::get_spill_range(LiveRange::top_level(range as *mut LiveRange));
                if target.is_null() {
                    target = current;
                } else if target != current {
                    SpillRange::try_merge(target, current);
                }
            }
        }
        // Clear the fields so that we don't try to merge the spill ranges again when
        // we hit the same bundle from a different LiveRange in assign_spill_slots.
        // LiveRangeBundles are not used after this.
        ZoneVector::<*mut TopLevelLiveRange>::clear(&raw mut (*this).ranges);
        ZoneVector::<UseInterval>::clear(&raw mut (*this).intervals);
    }
}

impl RegisterAllocator {
    pub unsafe fn construct(this: *mut Self, data: *mut RegisterAllocationData, kind: RegisterKind) {
        (*this).data = data;
        (*this).mode = kind;
        (*this).num_registers = get_register_count(RegisterAllocationData::config(data), kind);
        (*this).num_allocatable_registers = get_allocatable_register_count(RegisterAllocationData::config(data), kind);
        (*this).allocatable_register_codes = get_allocatable_register_codes(RegisterAllocationData::config(data), kind);
        (*this).check_fp_aliasing = false;
        if matches!(FP_ALIASING, AliasingKind::Combine) && matches!(kind, RegisterKind::Double) {
            (*this).check_fp_aliasing = (InstructionSequence::representation_mask(RegisterAllocationData::code(data))
                & (FLOAT32_BIT | SIMD128_BIT))
                != 0;
        }
    }

    /// TODO(mtrofin): explain why splitting in gap START is always OK.
    pub unsafe fn get_split_position_for_instruction(
        this: *mut Self,
        range: *const LiveRange,
        instruction_index: i32,
    ) -> LifetimePosition {
        let ret_ = LifetimePosition::gap_from_instruction_index(instruction_index);
        if LiveRange::start(range).ge(ret_) || ret_.ge(LiveRange::end(range)) {
            return LifetimePosition::invalid();
        }
        ret_
    }

    /// Find the optimal split for ranges defined by a memory operand, e.g.
    /// constants or function parameters passed on the stack.
    pub unsafe fn split_and_spill_ranges_defined_by_memory_operand(this: *mut Self) {
        let initial_range_count =
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this)));
        for i in 0..initial_range_count {
            // TODO(neis): crbug.com/831822
            let _cmp = cmp_eq_impl_usize_2(
                initial_range_count,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this))),
            );
            rt::check!(_cmp, v8_fatal, c"initial_range_count == data()->live_ranges().size()");
            let range = *ZoneVector::<*mut TopLevelLiveRange>::index(
                RegisterAllocationData::live_ranges_mut(Self::data(this)),
                i,
            );
            if !Self::can_process_range(this, range as *mut LiveRange) {
                continue;
            }
            // Only assume defined by memory operand if we are guaranteed to spill it or
            // it has a spill operand.
            if TopLevelLiveRange::has_no_spill_type(range)
                || (TopLevelLiveRange::has_spill_range(range) && !TopLevelLiveRange::has_non_deferred_slot_use(range))
            {
                continue;
            }
            let start = LiveRange::start(range as *const LiveRange);
            trace!(
                c"Live range %d:%d is defined by a spill operand.\n".as_ptr(),
                TopLevelLiveRange::vreg(LiveRange::top_level(range as *mut LiveRange)),
                LiveRange::relative_id(range as *const LiveRange)
            );
            let mut next_pos = start;
            if next_pos.is_gap_position() {
                next_pos = next_pos.next_start();
            }
            let pos = LiveRange::next_use_position_register_is_beneficial(range as *const LiveRange, next_pos);
            // If the range already has a spill operand and it doesn't need a
            // register immediately, split it and spill the first part of the range.
            if pos.is_null() {
                Self::spill(this, range as *mut LiveRange);
            } else if UsePosition::pos(pos).gt(LiveRange::start(range as *const LiveRange).next_start()) {
                // Do not spill live range eagerly if use position that can benefit from
                // the register is too close to the start of live range.
                let mut split_pos = Self::get_split_position_for_instruction(
                    this,
                    range as *const LiveRange,
                    UsePosition::pos(pos).to_instruction_index(),
                );
                // There is no place to split, so we can't split and spill.
                if !split_pos.is_valid() {
                    continue;
                }
                split_pos = Self::find_optimal_split_pos(
                    this,
                    LiveRange::start(range as *const LiveRange).next_full_start(),
                    split_pos,
                );
                Self::split_range_at(this, range as *mut LiveRange, split_pos);
                Self::spill(this, range as *mut LiveRange);
            }
        }
    }

    /// Split the given range at the given position.
    /// If range starts at or after the given position then the
    /// original range is returned.
    /// Otherwise returns the live range that starts at pos and contains
    /// all uses from the original range that follow pos. Uses at pos will
    /// still be owned by the original range after splitting.
    pub unsafe fn split_range_at(this: *mut Self, range: *mut LiveRange, pos: LifetimePosition) -> *mut LiveRange {
        trace!(
            c"Splitting live range %d:%d at %d\n".as_ptr(),
            TopLevelLiveRange::vreg(LiveRange::top_level(range)),
            LiveRange::relative_id(range),
            pos.value()
        );
        if pos.le(LiveRange::start(range)) {
            return range;
        }
        // We can't properly connect liveranges if splitting occurred at the end
        // a block.
        let result = LiveRange::split_at(range, pos, Self::allocation_zone(this));
        result
    }

    /// Split the given range in a position from the interval [start, end].
    pub unsafe fn split_between(
        this: *mut Self,
        range: *mut LiveRange,
        start: LifetimePosition,
        end: LifetimePosition,
    ) -> *mut LiveRange {
        if FlagValues::TRACE_TURBO_ALLOC.to_bool() {
            print_f(
                c"Splitting live range %d:%d in position between [%d, %d]\n".as_ptr(),
                rt::va!(
                    TopLevelLiveRange::vreg(LiveRange::top_level(range)),
                    LiveRange::relative_id(range),
                    start.value(),
                    end.value()
                ),
            );
        }
        let split_pos = Self::find_optimal_split_pos(this, start, end);
        Self::split_range_at(this, range, split_pos)
    }

    /// Find a lifetime position in the interval [start, end] which
    /// is optimal for splitting: it is either header of the outermost
    /// loop covered by this interval or the latest possible position.
    pub unsafe fn find_optimal_split_pos(
        this: *mut Self,
        start: LifetimePosition,
        end: LifetimePosition,
    ) -> LifetimePosition {
        let start_instr = start.to_instruction_index();
        let end_instr = end.to_instruction_index();
        // We have no choice
        if start_instr == end_instr {
            return end;
        }
        let start_block = get_instruction_block(Self::code(this), start);
        let end_block = get_instruction_block(Self::code(this), end);
        if end_block == start_block {
            // The interval is split in the same basic block. Split at the latest
            // possible position.
            return end;
        }
        let mut block = end_block;
        // Find header of outermost loop.
        loop {
            let loop_ = get_containing_loop(Self::code(this), block);
            if loop_.is_null()
                || InstructionBlock::rpo_number(loop_).to_int() <= InstructionBlock::rpo_number(start_block).to_int()
            {
                // No more loops or loop starts before the lifetime start.
                break;
            }
            block = loop_;
        }
        // We did not find any suitable outer loop. Split at the latest possible
        // position unless end_block is a loop header itself.
        if block == end_block && !InstructionBlock::is_loop_header(end_block) {
            return end;
        }
        LifetimePosition::gap_from_instruction_index(InstructionBlock::first_instruction_index(block))
    }

    /// If we are trying to spill a range inside the loop try to
    /// hoist spill position out to the point just before the loop.
    pub unsafe fn find_optimal_spilling_pos(
        this: *mut Self,
        range: *mut LiveRange,
        mut pos: LifetimePosition,
        begin_spill_out: *mut *mut LiveRange,
    ) -> LifetimePosition {
        *begin_spill_out = range;
        let block = get_instruction_block(Self::code(this), pos.start());
        // TODO(herhut): Be more clever here as long as we do not move pos out of
        // deferred code.
        if InstructionBlock::is_deferred(block) {
            return pos;
        }
        let mut loop_header: *const InstructionBlock =
            if InstructionBlock::is_loop_header(block) { block } else { get_containing_loop(Self::code(this), block) };
        if loop_header.is_null() {
            return pos;
        }
        while !loop_header.is_null() {
            // We are going to spill live range inside the loop.
            // If possible try to move spilling position backwards to loop header.
            // This will reduce number of memory moves on the back edge.
            let loop_start =
                LifetimePosition::gap_from_instruction_index(InstructionBlock::first_instruction_index(loop_header));
            // Stop if we moved to a loop header before the value is defined or
            // at the define position that is not beneficial to spill.
            if LiveRange::start(LiveRange::top_level(range) as *const LiveRange).gt(loop_start)
                || (LiveRange::start(LiveRange::top_level(range) as *const LiveRange).eq(loop_start)
                    && TopLevelLiveRange::spill_at_loop_header_not_beneficial(LiveRange::top_level(range)))
            {
                return pos;
            }
            let live_at_header = TopLevelLiveRange::get_child_covers(LiveRange::top_level(range), loop_start);
            if !live_at_header.is_null() && !LiveRange::spilled(live_at_header) {
                let mut check_use = live_at_header as *const LiveRange;
                while !check_use.is_null() && LiveRange::start(check_use).lt(pos) {
                    // If we find a use for which spilling is detrimental, don't spill
                    // at the loop header
                    let next_use = LiveRange::next_use_position_spill_detrimental(check_use, loop_start);
                    // UsePosition at the end of a UseInterval may
                    // have the same value as the start of next range.
                    if !next_use.is_null() && UsePosition::pos(next_use).le(pos) {
                        return pos;
                    }
                    check_use = LiveRange::next(check_use);
                }
                // No register beneficial use inside the loop before the pos.
                *begin_spill_out = live_at_header;
                pos = loop_start;
            }
            // Try hoisting out to an outer loop.
            loop_header = get_containing_loop(Self::code(this), loop_header);
        }
        pos
    }

    pub unsafe fn spill(this: *mut Self, range: *mut LiveRange) {
        let first = LiveRange::top_level(range);
        trace!(c"Spilling live range %d:%d\n".as_ptr(), TopLevelLiveRange::vreg(first), LiveRange::relative_id(range));
        trace!(c"Starting spill type is %d\n".as_ptr(), TopLevelLiveRange::spill_type(first) as i32);
        if TopLevelLiveRange::has_no_spill_type(first) {
            trace!(c"New spill range needed\n".as_ptr());
            RegisterAllocationData::assign_spill_range_to_live_range(Self::data(this), first);
        }
        trace!(c"Final spill type is %d\n".as_ptr(), TopLevelLiveRange::spill_type(first) as i32);
        LiveRange::spill(range);
    }

    pub unsafe fn register_name(this: *const Self, register_code: i32, kind: RegisterKind) -> *const i8 {
        if register_code == UNASSIGNED_REGISTER {
            return c"unassigned".as_ptr();
        }
        match kind {
            RegisterKind::General => register_name(RegisterBase::<Register>::from_code(register_code as i8)),
            RegisterKind::Double => {
                register_name_xmm_register(RegisterBase::<XMMRegister>::from_code(register_code as i8))
            }
            RegisterKind::Simd128 => {
                register_name_xmm_register(RegisterBase::<XMMRegister>::from_code(register_code as i8))
            }
            RegisterKind::Simd256 => register_name_ymm_register(YMMRegister::from_code(register_code)),
        }
    }

    pub unsafe fn register_name_machine_representation(
        this: *const Self,
        register_code: i32,
        rep: MachineRepresentation,
    ) -> *const i8 {
        Self::register_name(this, register_code, register_kind_for(rep))
    }
}

impl LinearScanAllocator {
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut RegisterAllocationData,
        kind: RegisterKind,
        local_zone: *mut Zone,
    ) {
        RegisterAllocator::construct(this as *mut RegisterAllocator, data, kind);
        ZoneMultiset::construct(&raw mut (*this).unhandled_live_ranges, local_zone);
        (*this).active_live_ranges = ZoneVector::<*mut LiveRange>::new(local_zone);
        (*this).inactive_live_ranges = ZoneVector::<ZoneVector<*mut LiveRange>>::with_size_and_def_3(
            RegisterAllocator::num_registers(this as *const RegisterAllocator) as usize,
            &mut ZoneVector::<*mut LiveRange>::new(local_zone),
            local_zone,
        );
        (*this).next_active_ranges_change = LifetimePosition::invalid();
        (*this).next_inactive_ranges_change = LifetimePosition::invalid();
        ZoneVector::<*mut LiveRange>::reserve(Self::active_live_ranges(this), 8);
    }

    pub unsafe fn maybe_spill_previous_ranges(
        this: *mut Self,
        begin_range: *mut LiveRange,
        begin_pos: LifetimePosition,
        end_range: *mut LiveRange,
    ) {
        // Spill begin_range after begin_pos, then spill every live range of this
        // virtual register until but excluding end_range.
        if begin_range != end_range {
            if !LiveRange::spilled(begin_range) {
                Self::spill_after(this, begin_range, begin_pos);
            }
            let mut range = LiveRange::next(begin_range);
            while range != end_range {
                if !LiveRange::spilled(range) {
                    LiveRange::spill(range);
                }
                range = LiveRange::next(range);
            }
        }
    }

    pub unsafe fn maybe_undo_previous_split(this: *mut Self, range: *mut LiveRange) {
        if !LiveRange::next(range).is_null() && LiveRange::should_recombine(LiveRange::next(range)) {
            let to_remove = LiveRange::next(range);
            trace!(
                c"Recombining %d:%d with %d\n".as_ptr(),
                TopLevelLiveRange::vreg(LiveRange::top_level(range)),
                LiveRange::relative_id(range),
                LiveRange::relative_id(to_remove)
            );
            // Remove the range from unhandled, as attaching it will change its
            // state and hence ordering in the unhandled set.
            MultisetLiveRange::erase_live_range(
                Self::unhandled_live_ranges(this) as *mut MultisetLiveRange,
                &raw const to_remove,
            );
            LiveRange::attach_to_next(range, RegisterAllocator::allocation_zone(this as *const RegisterAllocator));
        } else if !LiveRange::next(range).is_null() {
            trace!(
                c"No recombine for %d:%d to %d\n".as_ptr(),
                TopLevelLiveRange::vreg(LiveRange::top_level(range)),
                LiveRange::relative_id(range),
                LiveRange::relative_id(LiveRange::next(range))
            );
        }
    }

    pub unsafe fn spill_not_live_ranges(this: *mut Self, to_be_live: *mut SmallZoneMapI32, position: LifetimePosition) {
        let mut it = ZoneVector::<*mut LiveRange>::begin(Self::active_live_ranges(this));
        while it != ZoneVector::<*mut LiveRange>::end(Self::active_live_ranges(this)) {
            let active_range = *it;
            let toplevel = LiveRange::top_level(*it);
            let found = SmallMapI32TopLevelLiveRange::find(
                to_be_live as *mut SmallMapI32TopLevelLiveRange,
                &raw const toplevel,
            );
            if SmallMapIteratorTopLevelLiveRangeI32::eq(
                &raw const found,
                SmallMapI32TopLevelLiveRange::end(to_be_live as *mut SmallMapI32TopLevelLiveRange),
            ) {
                // Is not contained in {to_be_live}, spill it.
                // Fixed registers are exempt from this. They might have been
                // added from inactive at the block boundary but we know that
                // they cannot conflict as they are built before register
                // allocation starts. It would be algorithmically fine to split
                // them and reschedule but the code does not allow to do this.
                if TopLevelLiveRange::is_fixed(toplevel) {
                    trace!(
                        c"Keeping reactivated fixed range for %s\n".as_ptr(),
                        RegisterAllocator::register_name_machine_representation(
                            this as *const RegisterAllocator,
                            LiveRange::assigned_register(toplevel as *const LiveRange),
                            LiveRange::representation(toplevel as *const LiveRange)
                        )
                    );
                    it = it.add(1);
                } else {
                    // When spilling a previously spilled/reloaded range, we add back the
                    // tail that we might have split off when we reloaded/spilled it
                    // previously. Otherwise we might keep generating small split-offs.
                    Self::maybe_undo_previous_split(this, active_range);
                    trace!(
                        c"Putting back %d:%d\n".as_ptr(),
                        TopLevelLiveRange::vreg(toplevel),
                        LiveRange::relative_id(active_range)
                    );
                    let split =
                        RegisterAllocator::split_range_at(this as *mut RegisterAllocator, active_range, position);
                    // Make sure we revisit this range once it has a use that requires
                    // a register.
                    let next_use = LiveRange::next_register_position(split, position);
                    if !next_use.is_null() {
                        // Move to the start of the gap before use so that we have a space
                        // to perform the potential reload. Otherwise, do not spill but add
                        // to unhandled for reallocation.
                        let mut revisit_at = UsePosition::pos(next_use).full_start();
                        trace!(c"Next use at %d\n".as_ptr(), revisit_at.value());
                        if !RegisterAllocationData::is_block_boundary(
                            RegisterAllocator::data(this as *const RegisterAllocator),
                            revisit_at,
                        ) {
                            // Leave some space so we have enough gap room.
                            revisit_at = revisit_at.prev_start().full_start();
                        }
                        // If this range became life right at the block boundary that we are
                        // currently processing, we do not need to split it. Instead move it
                        // to unhandled right away.
                        if position.lt(revisit_at) {
                            let third_part =
                                RegisterAllocator::split_range_at(this as *mut RegisterAllocator, split, revisit_at);
                            RegisterAllocator::spill(this as *mut RegisterAllocator, split);
                            trace!(
                                c"Marking %d:%d to recombine\n".as_ptr(),
                                TopLevelLiveRange::vreg(toplevel),
                                LiveRange::relative_id(third_part)
                            );
                            LiveRange::set_recombine(third_part);
                            Self::add_to_unhandled(this, third_part);
                        } else {
                            Self::add_to_unhandled(this, split);
                        }
                    } else {
                        RegisterAllocator::spill(this as *mut RegisterAllocator, split);
                    }
                    it = Self::active_to_handled(this, it);
                }
            } else {
                // This range is contained in {to_be_live}, so we can keep it.
                let expected_register = (*SmallMapIteratorTopLevelLiveRangeI32::arrow(&raw const found)).second;
                SmallMapI32TopLevelLiveRange::erase(to_be_live as *mut SmallMapI32TopLevelLiveRange, &raw const found);
                if expected_register == LiveRange::assigned_register(active_range) {
                    // Was life and in correct register, simply pass through.
                    trace!(
                        c"Keeping %d:%d in %s\n".as_ptr(),
                        TopLevelLiveRange::vreg(toplevel),
                        LiveRange::relative_id(active_range),
                        RegisterAllocator::register_name_machine_representation(
                            this as *const RegisterAllocator,
                            LiveRange::assigned_register(active_range),
                            LiveRange::representation(active_range)
                        )
                    );
                    it = it.add(1);
                } else {
                    // Was life but wrong register. Split and schedule for
                    // allocation.
                    trace!(
                        c"Scheduling %d:%d\n".as_ptr(),
                        TopLevelLiveRange::vreg(toplevel),
                        LiveRange::relative_id(active_range)
                    );
                    let split =
                        RegisterAllocator::split_range_at(this as *mut RegisterAllocator, active_range, position);
                    LiveRange::set_controlflow_hint(split, expected_register);
                    Self::add_to_unhandled(this, split);
                    it = Self::active_to_handled(this, it);
                }
            }
        }
    }

    pub unsafe fn assign_register_on_reload(this: *mut Self, range: *mut LiveRange, reg: i32) -> *mut LiveRange {
        // We know the register is currently free but it might be in
        // use by a currently inactive range. So we might not be able
        // to reload for the full distance. In such case, split here.
        // TODO(herhut):
        // It might be better if we could use the normal unhandled queue and
        // give reloading registers pecedence. That way we would compute the
        // intersection for the entire future.
        let mut new_end = LiveRange::end(range);
        let mut cur_reg: i32 = 0;
        while cur_reg < RegisterAllocator::num_registers(this as *const RegisterAllocator) {
            'next: {
                if (!matches!(FP_ALIASING, AliasingKind::Combine)
                    || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator))
                    && cur_reg != reg
                {
                    break 'next;
                }
                let range_2 = Self::inactive_live_ranges(this, cur_reg);
                for cur_inactive in
                    rt::values(ZoneVector::<*mut LiveRange>::begin(range_2), ZoneVector::<*mut LiveRange>::end(range_2))
                {
                    if matches!(FP_ALIASING, AliasingKind::Combine)
                        && RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                        && !RegisterConfiguration::are_aliases(
                            RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                            LiveRange::representation(cur_inactive),
                            cur_reg,
                            LiveRange::representation(range),
                            reg,
                        )
                    {
                        continue;
                    }
                    if new_end.le(LiveRange::next_start(cur_inactive)) {
                        // Inactive ranges are sorted by their next start, so the remaining
                        // ranges cannot contribute to new_end.
                        break;
                    }
                    let next_intersection = LiveRange::first_intersection(cur_inactive, range);
                    if !next_intersection.is_valid() {
                        continue;
                    }
                    new_end = *min::<LifetimePosition>(&raw const new_end, &raw const next_intersection);
                }
            }
            cur_reg += 1;
        }
        if new_end.ne(LiveRange::end(range)) {
            trace!(
                c"Found new end for %d:%d at %d\n".as_ptr(),
                TopLevelLiveRange::vreg(LiveRange::top_level(range)),
                LiveRange::relative_id(range),
                new_end.value()
            );
            // Shift the split position to the last gap position. This is to ensure that
            // if a connecting move is needed, that move coincides with the start of the
            // range that it defines.
            new_end = if new_end.is_gap_position() { new_end } else { new_end.full_start().end() };
            let tail = RegisterAllocator::split_range_at(this as *mut RegisterAllocator, range, new_end);
            Self::add_to_unhandled(this, tail);
        }
        Self::set_live_range_assigned_register(this, range, reg);
        range
    }

    pub unsafe fn reload_live_ranges(this: *mut Self, to_be_live: *const SmallZoneMapI32, position: LifetimePosition) {
        // Assumption: All ranges in {to_be_live} are currently spilled and there are
        // no conflicting registers in the active ranges.
        // The former is ensured by spill_not_live_ranges, the latter is by construction
        // of the to_be_live set.
        let mut begin = SmallMapI32TopLevelLiveRange::begin_const(to_be_live as *const SmallMapI32TopLevelLiveRange);
        let end = SmallMapI32TopLevelLiveRange::end_const(to_be_live as *const SmallMapI32TopLevelLiveRange);
        while !SmallMapConstIteratorTopLevelLiveRange::eq::<TreeConstIteratorTopLevelLiveRangeI32>(
            &raw const begin,
            &raw const end,
        ) {
            let pair { first: range, second: reg } = *SmallMapConstIteratorTopLevelLiveRange::deref(&raw const begin);
            let mut to_resurrect = TopLevelLiveRange::get_child_covers(range, position);
            if to_resurrect.is_null() {
                // While the range was life until the end of the predecessor block, it is
                // not live in this block. Either there is a lifetime gap or the range
                // died.
                trace!(c"No candidate for %d at %d\n".as_ptr(), TopLevelLiveRange::vreg(range), position.value());
            } else {
                // We might be resurrecting a range that we spilled until its next use
                // before. In such cases, we have to unsplit it before processing as
                // otherwise we might get register changes from one range to the other
                // in the middle of blocks.
                // If there is a gap between this range and the next, we can just keep
                // it as a register change won't hurt.
                Self::maybe_undo_previous_split(this, to_resurrect);
                if LiveRange::start(to_resurrect).eq(position) {
                    // This range already starts at this block. It might have been spilled,
                    // so we have to unspill it. Otherwise, it is already in the unhandled
                    // queue waiting for processing.
                    trace!(
                        c"Reload %d:%d starting at %d itself\n".as_ptr(),
                        TopLevelLiveRange::vreg(range),
                        LiveRange::relative_id(to_resurrect),
                        position.value()
                    );
                    if LiveRange::spilled(to_resurrect) {
                        LiveRange::unspill(to_resurrect);
                        LiveRange::set_controlflow_hint(to_resurrect, reg);
                        Self::add_to_unhandled(this, to_resurrect);
                    } else {
                        // Assign the preassigned register if we know. Otherwise, nothing to
                        // do as already in unhandeled.
                        if reg != UNASSIGNED_REGISTER {
                            MultisetLiveRange::erase_live_range(
                                Self::unhandled_live_ranges(this) as *mut MultisetLiveRange,
                                &raw const to_resurrect,
                            );
                            // We know that there is no conflict with active ranges, so just
                            // assign the register to the range.
                            to_resurrect = Self::assign_register_on_reload(this, to_resurrect, reg);
                            Self::add_to_active(this, to_resurrect);
                        }
                    }
                } else {
                    // This range was spilled before. We have to split it and schedule the
                    // second part for allocation (or assign the register if we know).
                    let mut split =
                        RegisterAllocator::split_range_at(this as *mut RegisterAllocator, to_resurrect, position);
                    if FlagValues::TRACE_TURBO_ALLOC.to_bool() {
                        print_f(
                            c"Reload %d:%d starting at %d as %d\n".as_ptr(),
                            rt::va!(
                                TopLevelLiveRange::vreg(range),
                                LiveRange::relative_id(to_resurrect),
                                LiveRange::start(split).value(),
                                LiveRange::relative_id(split)
                            ),
                        );
                    }
                    if reg != UNASSIGNED_REGISTER {
                        // We know that there is no conflict with active ranges, so just
                        // assign the register to the range.
                        split = Self::assign_register_on_reload(this, split, reg);
                        Self::add_to_active(this, split);
                    } else {
                        // Let normal register assignment find a suitable register.
                        LiveRange::set_controlflow_hint(split, reg);
                        Self::add_to_unhandled(this, split);
                    }
                }
            }
            SmallMapConstIteratorTopLevelLiveRange::inc(&raw mut begin);
        }
    }

    pub unsafe fn choose_one_of_two_predecessor_states(
        this: *mut Self,
        current_block: *mut InstructionBlock,
        boundary: LifetimePosition,
    ) -> RpoNumber {
        // Pick the state that would generate the least spill/reloads.
        // Compute vectors of ranges with use counts for both sides.
        // We count uses only for live ranges that are unique to either the left or
        // the right predecessor since many live ranges are shared between both.
        // Shared ranges don't influence the decision anyway and this is faster.
        let left = RegisterAllocationData::get_spill_state(
            RegisterAllocator::data(this as *const RegisterAllocator),
            *ZoneVector::<RpoNumber>::index(InstructionBlock::predecessors(current_block), 0),
        );
        let right = RegisterAllocationData::get_spill_state(
            RegisterAllocator::data(this as *const RegisterAllocator),
            *ZoneVector::<RpoNumber>::index(InstructionBlock::predecessors(current_block), 1),
        );
        // Build a set of the `TopLevelLiveRange`s in the left predecessor.
        // Usually this set is very small, e.g., for JetStream2 at most 3 ranges in
        // ~72% of the cases and at most 8 ranges in ~93% of the cases. In those cases
        // `SmallMap` is backed by inline storage and uses fast linear search.
        // In some pathological cases the set grows large (e.g. the Wasm binary of
        // v8:9529) and then `SmallMap` gives us O(log n) worst case lookup when
        // intersecting with the right predecessor below. The set is encoded as a
        // `SmallMap` to `Dummy` values, since we don't have an equivalent `SmallSet`.
        rt::object!(
            left_set = SmallZoneMapChooseOneOfTwoPredecessorStatesDummy::construct(RegisterAllocator::allocation_zone(
                this as *const RegisterAllocator
            ))
        );
        for range in rt::values(ZoneVector::<*mut LiveRange>::begin(left), ZoneVector::<*mut LiveRange>::end(left)) {
            let mut parent = LiveRange::top_level(range);
            SmallMapChooseOneOfTwoPredecessorStatesDummy::emplace::<*mut TopLevelLiveRange>(
                left_set as *mut SmallMapChooseOneOfTwoPredecessorStatesDummy,
                &raw mut parent,
                &mut ChooseOneOfTwoPredecessorStatesDummy { _empty: 0 },
            );
            // The `LiveRange`s in `left` come from the spill state, which is just the
            // list of active `LiveRange`s at the end of the block (see
            // `remember_spill_state`). Since at most one `LiveRange` out of a
            // `TopLevelLiveRange` can be active at the same time, there should never be
            // the same `TopLevelLiveRange` twice in `left_set`, hence this check.
        }
        // Now build a list of ranges unique to either the left or right predecessor.
        rt::local!(SmallZoneVector<RangeUseCount, 16>, unique_range_use_counts = SmallZoneVector::<RangeUseCount, 16>::construct::<{ INLINE_SIZE_16 }>(RegisterAllocator::allocation_zone(this as *const RegisterAllocator)));
        for range in rt::values(ZoneVector::<*mut LiveRange>::begin(right), ZoneVector::<*mut LiveRange>::end(right)) {
            let mut parent = LiveRange::top_level(range);
            let left_it = SmallMapChooseOneOfTwoPredecessorStatesDummy::find(
                left_set as *mut SmallMapChooseOneOfTwoPredecessorStatesDummy,
                &raw const parent,
            );
            let range_is_shared_left_and_right =
                !SmallMapIteratorTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy::eq(
                    &raw const left_it,
                    SmallMapChooseOneOfTwoPredecessorStatesDummy::end(
                        left_set as *mut SmallMapChooseOneOfTwoPredecessorStatesDummy,
                    ),
                );
            if range_is_shared_left_and_right {
                SmallMapChooseOneOfTwoPredecessorStatesDummy::erase(
                    left_set as *mut SmallMapChooseOneOfTwoPredecessorStatesDummy,
                    &raw const left_it,
                );
            } else {
                // This range is unique to the right predecessor, so insert into the list.
                let child = TopLevelLiveRange::get_child_covers(parent, boundary);
                if !child.is_null() {
                    SmallVectorZoneAllocator::<RangeUseCount, 16>::push_back(
                        unique_range_use_counts as *mut SmallVectorZoneAllocator<RangeUseCount, 16>,
                        RangeUseCount { range: child, use_count_delta: -1 },
                    );
                }
            }
        }
        // So far `unique_range_use_counts` contains only the ranges unique in the
        // right predecessor. Now also add the ranges from the left predecessor.
        let mut begin = SmallMapChooseOneOfTwoPredecessorStatesDummy::begin(
            left_set as *mut SmallMapChooseOneOfTwoPredecessorStatesDummy,
        );
        let end = SmallMapChooseOneOfTwoPredecessorStatesDummy::end(
            left_set as *mut SmallMapChooseOneOfTwoPredecessorStatesDummy,
        );
        while !SmallMapIteratorTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy::eq(&raw const begin, end) {
            let mut parts =
                *SmallMapIteratorTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy::deref(&raw const begin);
            let mut parent = get::<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>(&raw mut parts);
            let child = TopLevelLiveRange::get_child_covers(*parent, boundary);
            if !child.is_null() {
                SmallVectorZoneAllocator::<RangeUseCount, 16>::push_back(
                    unique_range_use_counts as *mut SmallVectorZoneAllocator<RangeUseCount, 16>,
                    RangeUseCount { range: child, use_count_delta: 1 },
                );
            }
            SmallMapIteratorTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy::inc(&raw mut begin);
        }
        // Finally, count the uses for each range.
        let mut use_count_difference: i32 = 0;
        for at_4 in rt::each(
            SmallVectorZoneAllocator::<RangeUseCount, 16>::begin(
                unique_range_use_counts as *mut SmallVectorZoneAllocator<RangeUseCount, 16>,
            ),
            SmallVectorZoneAllocator::<RangeUseCount, 16>::end(
                unique_range_use_counts as *mut SmallVectorZoneAllocator<RangeUseCount, 16>,
            ),
        ) {
            let RangeUseCount { range, use_count_delta: use_count } = *at_4;
            if !LiveRange::next_use_position_register_is_beneficial(range, boundary).is_null() {
                use_count_difference = use_count_difference.wrapping_add(use_count);
            }
        }
        if use_count_difference == 0 {
            // There is a tie in beneficial register uses. Now, look at any use at all.
            // We do not account for all uses, like flowing into a phi.
            // So we just look at ranges still being live.
            trace!(c"Looking at only uses\n".as_ptr());
            for at_5 in rt::each(
                SmallVectorZoneAllocator::<RangeUseCount, 16>::begin(
                    unique_range_use_counts as *mut SmallVectorZoneAllocator<RangeUseCount, 16>,
                ),
                SmallVectorZoneAllocator::<RangeUseCount, 16>::end(
                    unique_range_use_counts as *mut SmallVectorZoneAllocator<RangeUseCount, 16>,
                ),
            ) {
                let RangeUseCount { range, use_count_delta: use_count } = *at_5;
                if LiveRange::next_use_position(range, boundary)
                    != LiveRange::positions(range).end() as *const *mut UsePosition
                {
                    use_count_difference = use_count_difference.wrapping_add(use_count);
                }
            }
        }
        trace!(c"Left predecessor has %d more uses than right\n".as_ptr(), use_count_difference);
        *if use_count_difference > 0 {
            ZoneVector::<RpoNumber>::index(InstructionBlock::predecessors(current_block), 0)
        } else {
            ZoneVector::<RpoNumber>::index(InstructionBlock::predecessors(current_block), 1)
        }
    }
}

/// Build a set of the `TopLevelLiveRange`s in the left predecessor.
/// Usually this set is very small, e.g., for JetStream2 at most 3 ranges in
/// ~72% of the cases and at most 8 ranges in ~93% of the cases. In those cases
/// `SmallMap` is backed by inline storage and uses fast linear search.
/// In some pathological cases the set grows large (e.g. the Wasm binary of
/// v8:9529) and then `SmallMap` gives us O(log n) worst case lookup when
/// intersecting with the right predecessor below. The set is encoded as a
/// `SmallMap` to `Dummy` values, since we don't have an equivalent `SmallSet`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChooseOneOfTwoPredecessorStatesDummy {
    pub _empty: u8,
}

/// Now build a list of ranges unique to either the left or right predecessor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangeUseCount {
    /// The set above contains `TopLevelLiveRange`s, but ultimately we want to
    /// count uses of the child `LiveRange` covering `boundary`.
    /// The lookup in `get_child_covers` is O(log n), so do it only once when
    /// inserting into this list.
    pub range: *mut LiveRange,
    /// +1 if used in the left predecessor, -1 if used in the right predecessor.
    pub use_count_delta: i32,
}

impl LinearScanAllocator {
    pub unsafe fn check_conflict(
        this: *mut Self,
        rep: MachineRepresentation,
        reg: i32,
        to_be_live: *const SmallZoneMapI32,
    ) -> bool {
        let mut begin = SmallMapI32TopLevelLiveRange::begin_const(to_be_live as *const SmallMapI32TopLevelLiveRange);
        let end = SmallMapI32TopLevelLiveRange::end_const(to_be_live as *const SmallMapI32TopLevelLiveRange);
        while !SmallMapConstIteratorTopLevelLiveRange::eq::<TreeConstIteratorTopLevelLiveRangeI32>(
            &raw const begin,
            &raw const end,
        ) {
            let pair { first: range, second: expected_reg } =
                *SmallMapConstIteratorTopLevelLiveRange::deref(&raw const begin);
            if RegisterConfiguration::are_aliases(
                RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                LiveRange::representation(range as *const LiveRange),
                expected_reg,
                rep,
                reg,
            ) {
                return true;
            }
            SmallMapConstIteratorTopLevelLiveRange::inc(&raw mut begin);
        }
        false
    }

    pub unsafe fn compute_state_from_many_predecessors(
        this: *mut Self,
        current_block: *mut InstructionBlock,
        to_be_live: *mut SmallZoneMapI32,
    ) {
        // Typically this map is very small, e.g., on JetStream2 it has at most 3
        // elements ~80% of the time and at most 8 elements ~94% of the time.
        // Thus use a `SmallZoneMap` to avoid allocations and because linear search
        // in an array is faster than map lookup for such small sizes.
        // We don't want too many inline elements though since `Vote` is pretty large.
        const { assert!(size_of::<SmallZoneMapComputeStateFromManyPredecessorsVote>() < 4096, "too large stack allocation") };
        rt::object!(
            counts = SmallZoneMapComputeStateFromManyPredecessorsVote::construct(
                RegisterAllocationData::allocation_zone(RegisterAllocator::data(this as *const RegisterAllocator))
            )
        );
        let mut deferred_blocks: i32 = 0;
        let range = InstructionBlock::predecessors(current_block);
        for pred in rt::values(ZoneVector::<RpoNumber>::begin(range), ZoneVector::<RpoNumber>::end(range)) {
            if !Self::consider_block_for_control_flow(this, current_block, pred) {
                // Back edges of a loop count as deferred here too.
                deferred_blocks = deferred_blocks.wrapping_add(1);
                continue;
            }
            let pred_state = RegisterAllocationData::get_spill_state(
                RegisterAllocator::data(this as *const RegisterAllocator),
                pred,
            ) as *const ZoneVector<*mut LiveRange>;
            for range in rt::values(
                ZoneVector::<*mut LiveRange>::begin_const(pred_state),
                ZoneVector::<*mut LiveRange>::end_const(pred_state),
            ) {
                // We might have spilled the register backwards, so the range we
                // stored might have lost its register. Ignore those.
                if !LiveRange::has_register_assigned(range) {
                    continue;
                }
                let toplevel = LiveRange::top_level(range);
                let pair { first: it, second: inserted } = SmallMapComputeStateFromManyPredecessorsVote::try_emplace(
                    counts as *mut SmallMapComputeStateFromManyPredecessorsVote,
                    &raw const toplevel,
                    &mut LiveRange::assigned_register(range),
                );
                if !inserted {
                    let p = &raw mut (*SmallMapIteratorTopLevelLiveRange::arrow(&raw const it)).second.count;
                    *p = (*p).wrapping_add(1);
                    let p_2 =
                        (&raw mut (*SmallMapIteratorTopLevelLiveRange::arrow(&raw const it)).second.used_registers
                            as *mut i32)
                            .offset(LiveRange::assigned_register(range) as isize);
                    *p_2 = (*p_2).wrapping_add(1);
                }
            }
        }
        // Choose the live ranges from the majority.
        let majority =
            InstructionBlock::predecessor_count(current_block).wrapping_add(2).wrapping_sub(deferred_blocks as usize)
                / 2;
        let mut taken_registers: [bool; RegisterConfiguration::MAX_REGISTERS as usize] = [
            false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
            false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
            false, false,
        ];
        let assign_to_live =
            LinearScanAllocatorComputeStateFromManyPredecessorsClosure_3 { this_: this, majority, counts };
        // First round, process fixed registers, as these have precedence.
        // There is only one fixed range per register, so we cannot have
        // conflicts.
        {
            rt::temp!(t, function_3<*mut TopLevelLiveRange>);
            <function_3<*mut TopLevelLiveRange>>::construct_2::<
                LinearScanAllocatorComputeStateFromManyPredecessorsClosure,
            >(t.p(), LinearScanAllocatorComputeStateFromManyPredecessorsClosure { _empty: 0 });
            LinearScanAllocatorComputeStateFromManyPredecessorsClosure_3::call(
                &raw const assign_to_live,
                t.live(),
                to_be_live,
                &raw mut taken_registers as *mut bool,
            );
        }
        // Second round, process the rest.
        {
            rt::temp!(t, function_3<*mut TopLevelLiveRange>);
            <function_3<*mut TopLevelLiveRange>>::construct_2::<
                LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2,
            >(t.p(), LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2 { _empty: 0 });
            LinearScanAllocatorComputeStateFromManyPredecessorsClosure_3::call(
                &raw const assign_to_live,
                t.live(),
                to_be_live,
                &raw mut taken_registers as *mut bool,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeStateFromManyPredecessorsVote {
    pub count: usize,
    pub used_registers: [i32; RegisterConfiguration::MAX_REGISTERS as usize],
}

impl ComputeStateFromManyPredecessorsVote {
    #[inline]
    pub unsafe fn construct(this: *mut Self, reg: i32) {
        (*this).count = 1;
        (*this).used_registers = [0; RegisterConfiguration::MAX_REGISTERS as usize];
        *(&raw mut (*this).used_registers as *mut i32).offset(reg as isize) = 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopLevelLiveRangeComparator {
    pub _empty: u8,
}

impl TopLevelLiveRangeComparator {
    #[inline]
    pub unsafe fn call(self, lhs: *const TopLevelLiveRange, rhs: *const TopLevelLiveRange) -> bool {
        TopLevelLiveRange::vreg(lhs) < TopLevelLiveRange::vreg(rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocatorComputeStateFromManyPredecessorsClosure_3 {
    pub this_: *mut LinearScanAllocator,
    pub majority: usize,
    pub counts: *mut SmallZoneMapComputeStateFromManyPredecessorsVote,
}

impl LinearScanAllocatorComputeStateFromManyPredecessorsClosure_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        filter: *mut function_3<*mut TopLevelLiveRange>,
        to_be_live: *mut SmallZoneMapI32,
        taken_registers: *mut bool,
    ) {
        let check_aliasing = matches!(FP_ALIASING, AliasingKind::Combine)
            && RegisterAllocator::check_fp_aliasing((*this).this_ as *const RegisterAllocator);
        let mut begin = SmallMapComputeStateFromManyPredecessorsVote::begin_2(
            (*this).counts as *mut SmallMapComputeStateFromManyPredecessorsVote,
        );
        let end = SmallMapComputeStateFromManyPredecessorsVote::end_2(
            (*this).counts as *mut SmallMapComputeStateFromManyPredecessorsVote,
        );
        while !SmallMapIteratorTopLevelLiveRange::eq(&raw const begin, end) {
            'next: {
                let val = SmallMapIteratorTopLevelLiveRange::deref(&raw const begin)
                    as *const pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>;
                if !<function_3<*mut TopLevelLiveRange>>::call(filter, (*val).first) {
                    break 'next;
                }
                if (*val).second.count >= (*this).majority {
                    let mut register_max: i32 = 0;
                    let mut reg = UNASSIGNED_REGISTER;
                    let mut conflict = false;
                    let mut num_regs = RegisterAllocator::num_registers((*this).this_ as *const RegisterAllocator);
                    let mut num_codes =
                        RegisterAllocator::num_allocatable_registers((*this).this_ as *const RegisterAllocator);
                    let mut codes =
                        RegisterAllocator::allocatable_register_codes((*this).this_ as *const RegisterAllocator);
                    let rep = LiveRange::representation((*val).first as *const LiveRange);
                    if check_aliasing
                        && matches!(
                            rep,
                            MachineRepresentation::Float32
                                | MachineRepresentation::Simd128
                                | MachineRepresentation::Simd256
                        )
                    {
                        LinearScanAllocator::get_fp_register_set(
                            (*this).this_,
                            rep,
                            &raw mut num_regs,
                            &raw mut num_codes,
                            &raw mut codes,
                        );
                    }
                    let mut idx: i32 = 0;
                    while idx < num_regs {
                        'next2: {
                            let uses = *(&raw const (*val).second.used_registers as *const i32).offset(idx as isize);
                            if uses == 0 {
                                break 'next2;
                            }
                            if uses > register_max || (conflict && uses == register_max) {
                                reg = idx;
                                register_max = uses;
                                conflict = if check_aliasing {
                                    LinearScanAllocator::check_conflict((*this).this_, rep, reg, to_be_live)
                                } else {
                                    *taken_registers.offset(reg as isize)
                                };
                            }
                        }
                        idx += 1;
                    }
                    if conflict {
                        reg = UNASSIGNED_REGISTER;
                    } else if !check_aliasing {
                        *taken_registers.offset(reg as isize) = true;
                    }
                    trace!(
                        c"Reset %d as live due vote %zu in %s\n".as_ptr(),
                        TopLevelLiveRange::vreg((*val).first),
                        (*val).second.count,
                        RegisterAllocator::register_name_machine_representation(
                            (*this).this_ as *const RegisterAllocator,
                            reg,
                            LiveRange::representation((*val).first as *const LiveRange)
                        )
                    );
                    SmallMapI32TopLevelLiveRange::emplace_top_level_live_range(
                        to_be_live as *mut SmallMapI32TopLevelLiveRange,
                        &raw const (*val).first,
                        &raw mut reg,
                    );
                }
            }
            SmallMapIteratorTopLevelLiveRange::inc(&raw mut begin);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocatorComputeStateFromManyPredecessorsClosure {
    pub _empty: u8,
}

impl LinearScanAllocatorComputeStateFromManyPredecessorsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, r: *mut TopLevelLiveRange) -> bool { TopLevelLiveRange::is_fixed(r) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2 {
    pub _empty: u8,
}

impl LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, r: *mut TopLevelLiveRange) -> bool { !TopLevelLiveRange::is_fixed(r) }
}

impl ConstructCopy<i32, 0, (), (), (), (), (), (), (), (), (), (), 0> for ComputeStateFromManyPredecessorsVote {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, reg: i32) { ComputeStateFromManyPredecessorsVote::construct(this, reg) }
}

impl minimize_command::Call<*mut TopLevelLiveRange, bool, 0, (), 0>
    for LinearScanAllocatorComputeStateFromManyPredecessorsClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, r: *mut TopLevelLiveRange) -> bool {
        LinearScanAllocatorComputeStateFromManyPredecessorsClosure::call(this, r)
    }
}

impl minimize_command::Call<*mut TopLevelLiveRange, bool, 0, (), 0>
    for LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, r: *mut TopLevelLiveRange) -> bool {
        LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2::call(this, r)
    }
}

impl LinearScanAllocator {
    // Helper methods for choosing state after control flow events.

    pub unsafe fn consider_block_for_control_flow(
        this: *mut Self,
        current_block: *mut InstructionBlock,
        predecessor: RpoNumber,
    ) -> bool {
        // We ignore predecessors on back edges when looking for control flow effects,
        // as those lie in the future of allocation and we have no data yet. Also,
        // deferred bocks are ignored on deferred to non-deferred boundaries, as we do
        // not want them to influence allocation of non deferred code.
        predecessor.lt(InstructionBlock::rpo_number(current_block))
            && (InstructionBlock::is_deferred(current_block)
                || !InstructionBlock::is_deferred(InstructionSequence::instruction_block_at(
                    RegisterAllocator::code(this as *const RegisterAllocator),
                    predecessor,
                )))
    }

    pub unsafe fn update_deferred_fixed_ranges(this: *mut Self, block: *mut InstructionBlock) {
        if InstructionBlock::is_deferred(block) {
            let max = LifetimePosition::instruction_from_instruction_index(Self::last_deferred_instruction_index(
                this, block,
            ));
            // Adds range back to inactive, resolving resulting conflicts.
            let add_to_inactive = LinearScanAllocatorUpdateDeferredFixedRangesClosure_3 { this_: this, max };
            if matches!(RegisterAllocator::mode(this as *const RegisterAllocator), RegisterKind::General) {
                let range = RegisterAllocationData::fixed_live_ranges_mut(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(
                    ZoneVector::<*mut TopLevelLiveRange>::begin(range),
                    ZoneVector::<*mut TopLevelLiveRange>::end(range),
                ) {
                    if !current.is_null() {
                        if TopLevelLiveRange::is_deferred_fixed(current) {
                            LinearScanAllocatorUpdateDeferredFixedRangesClosure_3::call(
                                &raw const add_to_inactive,
                                current as *mut LiveRange,
                            );
                        }
                    }
                }
            } else if matches!(RegisterAllocator::mode(this as *const RegisterAllocator), RegisterKind::Double) {
                let range = RegisterAllocationData::fixed_double_live_ranges(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(
                    ZoneVector::<*mut TopLevelLiveRange>::begin(range),
                    ZoneVector::<*mut TopLevelLiveRange>::end(range),
                ) {
                    if !current.is_null() {
                        if TopLevelLiveRange::is_deferred_fixed(current) {
                            LinearScanAllocatorUpdateDeferredFixedRangesClosure_3::call(
                                &raw const add_to_inactive,
                                current as *mut LiveRange,
                            );
                        }
                    }
                }
                if matches!(FP_ALIASING, AliasingKind::Combine)
                    && RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                {
                    let range_2 = RegisterAllocationData::fixed_float_live_ranges(RegisterAllocator::data(
                        this as *const RegisterAllocator,
                    ));
                    for current in rt::values(
                        ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
                        ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
                    ) {
                        if !current.is_null() {
                            if TopLevelLiveRange::is_deferred_fixed(current) {
                                LinearScanAllocatorUpdateDeferredFixedRangesClosure_3::call(
                                    &raw const add_to_inactive,
                                    current as *mut LiveRange,
                                );
                            }
                        }
                    }
                    let range_3 = RegisterAllocationData::fixed_simd128_live_ranges(RegisterAllocator::data(
                        this as *const RegisterAllocator,
                    ));
                    for current in rt::values(
                        ZoneVector::<*mut TopLevelLiveRange>::begin(range_3),
                        ZoneVector::<*mut TopLevelLiveRange>::end(range_3),
                    ) {
                        if !current.is_null() {
                            if TopLevelLiveRange::is_deferred_fixed(current) {
                                LinearScanAllocatorUpdateDeferredFixedRangesClosure_3::call(
                                    &raw const add_to_inactive,
                                    current as *mut LiveRange,
                                );
                            }
                        }
                    }
                }
            } else {
                let range = RegisterAllocationData::fixed_simd128_live_ranges(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(
                    ZoneVector::<*mut TopLevelLiveRange>::begin(range),
                    ZoneVector::<*mut TopLevelLiveRange>::end(range),
                ) {
                    if !current.is_null() {
                        if TopLevelLiveRange::is_deferred_fixed(current) {
                            LinearScanAllocatorUpdateDeferredFixedRangesClosure_3::call(
                                &raw const add_to_inactive,
                                current as *mut LiveRange,
                            );
                        }
                    }
                }
            }
        } else {
            // Remove all ranges.
            let mut reg: i32 = 0;
            while reg < RegisterAllocator::num_registers(this as *const RegisterAllocator) {
                let mut it = ZoneVector::<*mut LiveRange>::begin(Self::inactive_live_ranges(this, reg));
                while it != ZoneVector::<*mut LiveRange>::end(Self::inactive_live_ranges(this, reg)) {
                    if TopLevelLiveRange::is_deferred_fixed(LiveRange::top_level(*it)) {
                        it = ZoneVector::<*mut LiveRange>::erase(Self::inactive_live_ranges(this, reg), it);
                    } else {
                        it = it.add(1);
                    }
                }
                reg += 1;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocatorUpdateDeferredFixedRangesClosure_3 {
    pub this_: *mut LinearScanAllocator,
    pub max: LifetimePosition,
}

impl LinearScanAllocatorUpdateDeferredFixedRangesClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, range: *mut LiveRange) {
        LinearScanAllocator::add_to_inactive((*this).this_, range);
        // Splits other if it conflicts with range. Other is placed in unhandled
        // for later reallocation.
        let split_conflicting =
            LinearScanAllocatorUpdateDeferredFixedRangesClosure_4 { this_: (*this).this_, max: (*this).max };
        // Now check for conflicts in active and inactive ranges. We might have
        // conflicts in inactive, as we do not do this check on every block
        // boundary but only on deferred/non-deferred changes but inactive
        // live ranges might become live on any block boundary.
        let range_2 = LinearScanAllocator::active_live_ranges((*this).this_);
        for active in
            rt::values(ZoneVector::<*mut LiveRange>::begin(range_2), ZoneVector::<*mut LiveRange>::end(range_2))
        {
            {
                rt::temp!(t, function<*const __policy_storage, *mut LiveRange>);
                function::<*const __policy_storage, *mut LiveRange>::construct::<
                    LinearScanAllocatorUpdateDeferredFixedRangesClosure,
                >(t.p(), LinearScanAllocatorUpdateDeferredFixedRangesClosure { this_: (*this).this_ });
                LinearScanAllocatorUpdateDeferredFixedRangesClosure_4::call(
                    &raw const split_conflicting,
                    range,
                    active,
                    t.live(),
                );
            }
        }
        let mut reg: i32 = 0;
        while reg < RegisterAllocator::num_registers((*this).this_ as *const RegisterAllocator) {
            'next: {
                if (!matches!(FP_ALIASING, AliasingKind::Combine)
                    || !RegisterAllocator::check_fp_aliasing((*this).this_ as *const RegisterAllocator))
                    && reg != LiveRange::assigned_register(range)
                {
                    break 'next;
                }
                let range_3 = LinearScanAllocator::inactive_live_ranges((*this).this_, reg);
                for inactive in
                    rt::values(ZoneVector::<*mut LiveRange>::begin(range_3), ZoneVector::<*mut LiveRange>::end(range_3))
                {
                    if LiveRange::next_start(inactive).gt((*this).max) {
                        break;
                    }
                    {
                        rt::temp!(t, function<*const __policy_storage, *mut LiveRange>);
                        function::<*const __policy_storage, *mut LiveRange>::construct::<
                            LinearScanAllocatorUpdateDeferredFixedRangesClosure_2,
                        >(
                            t.p(), LinearScanAllocatorUpdateDeferredFixedRangesClosure_2 { this_: (*this).this_ }
                        );
                        LinearScanAllocatorUpdateDeferredFixedRangesClosure_4::call(
                            &raw const split_conflicting,
                            range,
                            inactive,
                            t.live(),
                        );
                    }
                }
            }
            reg += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocatorUpdateDeferredFixedRangesClosure_4 {
    pub this_: *mut LinearScanAllocator,
    pub max: LifetimePosition,
}

impl LinearScanAllocatorUpdateDeferredFixedRangesClosure_4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        range: *mut LiveRange,
        other: *mut LiveRange,
        update_caches: *mut function<*const __policy_storage, *mut LiveRange>,
    ) {
        if TopLevelLiveRange::is_fixed(LiveRange::top_level(other)) {
            return;
        }
        let reg = LiveRange::assigned_register(range);
        if !matches!(FP_ALIASING, AliasingKind::Combine)
            || !RegisterAllocator::check_fp_aliasing((*this).this_ as *const RegisterAllocator)
        {
            if LiveRange::assigned_register(other) != reg {
                return;
            }
        } else if !RegisterConfiguration::are_aliases(
            RegisterAllocationData::config(RegisterAllocator::data((*this).this_ as *const RegisterAllocator)),
            LiveRange::representation(range),
            reg,
            LiveRange::representation(other),
            LiveRange::assigned_register(other),
        ) {
            return;
        }
        // The inactive range might conflict, so check whether we need to
        // split and spill. We can look for the first intersection, as there
        // cannot be any intersections in the past, as those would have been a
        // conflict then.
        let next_start = LiveRange::first_intersection(range, other);
        if !next_start.is_valid() || next_start.gt((*this).max) {
            // There is no conflict or the conflict is outside of the current
            // stretch of deferred code. In either case we can ignore the
            // inactive range.
            return;
        }
        // They overlap. So we need to split active and reschedule it
        // for allocation.
        trace!(
            c"Resolving conflict of %d with deferred fixed for register %s\n".as_ptr(),
            TopLevelLiveRange::vreg(LiveRange::top_level(other)),
            RegisterAllocator::register_name_machine_representation(
                (*this).this_ as *const RegisterAllocator,
                LiveRange::assigned_register(other),
                LiveRange::representation(other)
            )
        );
        let split_off = LiveRange::split_at(
            other,
            next_start,
            RegisterAllocationData::allocation_zone(RegisterAllocator::data((*this).this_ as *const RegisterAllocator)),
        );
        // Try to get the same register after the deferred block.
        LiveRange::set_controlflow_hint(split_off, LiveRange::assigned_register(other));
        LinearScanAllocator::add_to_unhandled((*this).this_, split_off);
        function::<*const __policy_storage, *mut LiveRange>::call_3(update_caches, other);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocatorUpdateDeferredFixedRangesClosure {
    pub this_: *mut LinearScanAllocator,
}

impl LinearScanAllocatorUpdateDeferredFixedRangesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, updated: *mut LiveRange) {
        (*(*this).this_).next_active_ranges_change =
            *min::<LifetimePosition>(&LiveRange::end(updated), &raw const (*(*this).this_).next_active_ranges_change);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocatorUpdateDeferredFixedRangesClosure_2 {
    pub this_: *mut LinearScanAllocator,
}

impl LinearScanAllocatorUpdateDeferredFixedRangesClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, updated: *mut LiveRange) {
        (*(*this).this_).next_inactive_ranges_change =
            *min::<LifetimePosition>(&LiveRange::end(updated), &raw const (*(*this).this_).next_inactive_ranges_change);
    }
}

impl builtins_array_gen::Call<*mut LiveRange, ()> for LinearScanAllocatorUpdateDeferredFixedRangesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, updated: *mut LiveRange) {
        LinearScanAllocatorUpdateDeferredFixedRangesClosure::call(this, updated)
    }
}

impl builtins_array_gen::Call<*mut LiveRange, ()> for LinearScanAllocatorUpdateDeferredFixedRangesClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, updated: *mut LiveRange) {
        LinearScanAllocatorUpdateDeferredFixedRangesClosure_2::call(this, updated)
    }
}

impl LinearScanAllocator {
    pub unsafe fn has_non_deferred_predecessor(this: *mut Self, block: *mut InstructionBlock) -> bool {
        let range = InstructionBlock::predecessors(block);
        for pred in rt::values(ZoneVector::<RpoNumber>::begin(range), ZoneVector::<RpoNumber>::end(range)) {
            let pred_block = InstructionSequence::instruction_block_at(
                RegisterAllocator::code(this as *const RegisterAllocator),
                pred,
            );
            if !InstructionBlock::is_deferred(pred_block) {
                return true;
            }
        }
        false
    }

    /// Phase 4: compute register assignments.
    pub unsafe fn allocate_registers(this: *mut Self) {
        RegisterAllocator::split_and_spill_ranges_defined_by_memory_operand(this as *mut RegisterAllocator);
        RegisterAllocationData::reset_spill_state(RegisterAllocator::data(this as *const RegisterAllocator));
        if FlagValues::TRACE_TURBO_ALLOC.to_bool() {
            Self::print_range_overview(this);
        }
        let live_ranges_size = ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(
            RegisterAllocator::data(this as *const RegisterAllocator),
        ));
        let range = RegisterAllocationData::live_ranges_mut(RegisterAllocator::data(this as *const RegisterAllocator));
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range),
            ZoneVector::<*mut TopLevelLiveRange>::end(range),
        ) {
            // TODO(neis): crbug.com/831822
            let _cmp = cmp_eq_impl_usize_2(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(
                    RegisterAllocator::data(this as *const RegisterAllocator),
                )),
            );
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == data()->live_ranges().size()");
            if !RegisterAllocator::can_process_range(this as *const RegisterAllocator, range as *mut LiveRange) {
                continue;
            }
            let mut to_add = range as *mut LiveRange;
            while !to_add.is_null() {
                if !LiveRange::spilled(to_add) {
                    Self::add_to_unhandled(this, to_add);
                }
                to_add = LiveRange::next(to_add);
            }
        }
        if matches!(RegisterAllocator::mode(this as *const RegisterAllocator), RegisterKind::General) {
            let range_2 = RegisterAllocationData::fixed_live_ranges_mut(RegisterAllocator::data(
                this as *const RegisterAllocator,
            ));
            for current in rt::values(
                ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
                ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
            ) {
                if !current.is_null() {
                    if TopLevelLiveRange::is_deferred_fixed(current) {
                        continue;
                    }
                    Self::add_to_inactive(this, current as *mut LiveRange);
                }
            }
        } else if matches!(RegisterAllocator::mode(this as *const RegisterAllocator), RegisterKind::Double) {
            let range_2 = RegisterAllocationData::fixed_double_live_ranges(RegisterAllocator::data(
                this as *const RegisterAllocator,
            ));
            for current in rt::values(
                ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
                ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
            ) {
                if !current.is_null() {
                    if TopLevelLiveRange::is_deferred_fixed(current) {
                        continue;
                    }
                    Self::add_to_inactive(this, current as *mut LiveRange);
                }
            }
            if matches!(FP_ALIASING, AliasingKind::Combine)
                && RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
            {
                let range_3 = RegisterAllocationData::fixed_float_live_ranges(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(
                    ZoneVector::<*mut TopLevelLiveRange>::begin(range_3),
                    ZoneVector::<*mut TopLevelLiveRange>::end(range_3),
                ) {
                    if !current.is_null() {
                        if TopLevelLiveRange::is_deferred_fixed(current) {
                            continue;
                        }
                        Self::add_to_inactive(this, current as *mut LiveRange);
                    }
                }
                let range_4 = RegisterAllocationData::fixed_simd128_live_ranges(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(
                    ZoneVector::<*mut TopLevelLiveRange>::begin(range_4),
                    ZoneVector::<*mut TopLevelLiveRange>::end(range_4),
                ) {
                    if !current.is_null() {
                        if TopLevelLiveRange::is_deferred_fixed(current) {
                            continue;
                        }
                        Self::add_to_inactive(this, current as *mut LiveRange);
                    }
                }
            }
        } else {
            let range_2 = RegisterAllocationData::fixed_simd128_live_ranges(RegisterAllocator::data(
                this as *const RegisterAllocator,
            ));
            for current in rt::values(
                ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
                ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
            ) {
                if !current.is_null() {
                    if TopLevelLiveRange::is_deferred_fixed(current) {
                        continue;
                    }
                    Self::add_to_inactive(this, current as *mut LiveRange);
                }
            }
        }
        let mut last_block = RpoNumber::from_int(0);
        let max_blocks = RpoNumber::from_int(
            InstructionSequence::instruction_block_count(RegisterAllocator::code(this as *const RegisterAllocator))
                .wrapping_sub(1),
        );
        let mut next_block_boundary = LifetimePosition::instruction_from_instruction_index(
            InstructionBlock::last_instruction_index(InstructionSequence::instruction_block_at(
                RegisterAllocationData::code(RegisterAllocator::data(this as *const RegisterAllocator)),
                last_block,
            )),
        )
        .next_full_start();
        let mut in_deferred_block = false;
        // Process all ranges. We also need to ensure that we have seen all block
        // boundaries. Linear scan might have assigned and spilled ranges before
        // reaching the last block and hence we would ignore control flow effects for
        // those. Not only does this produce a potentially bad assignment, it also
        // breaks with the invariant that we undo spills that happen in deferred code
        // when crossing a deferred/non-deferred boundary.
        while !MultisetLiveRange::empty(Self::unhandled_live_ranges(this) as *const MultisetLiveRange)
            || last_block.lt(max_blocks)
        {
            TickCounter::tick_and_maybe_enter_safepoint(RegisterAllocationData::tick_counter(RegisterAllocator::data(
                this as *const RegisterAllocator,
            )));
            let current: *mut LiveRange =
                if MultisetLiveRange::empty(Self::unhandled_live_ranges(this) as *const MultisetLiveRange) {
                    std::ptr::null_mut::<LiveRange>()
                } else {
                    *TreeConstIteratorLiveRange::deref::<*mut LiveRange>(&MultisetLiveRange::begin(
                        Self::unhandled_live_ranges(this) as *mut MultisetLiveRange,
                    ))
                };
            let position: LifetimePosition =
                if !current.is_null() { LiveRange::start(current) } else { next_block_boundary };
            // Check whether we just moved across a block boundary. This will trigger
            // for the first range that is past the current boundary.
            if position.ge(next_block_boundary) {
                trace!(
                    c"Processing boundary at %d leaving %d\n".as_ptr(),
                    next_block_boundary.value(),
                    last_block.to_int()
                );
                // Forward state to before block boundary
                let end_of_block = next_block_boundary.prev_start().end();
                Self::forward_state_to(this, end_of_block);
                // Remember this state.
                let current_block = InstructionSequence::get_instruction_block(
                    RegisterAllocationData::code(RegisterAllocator::data(this as *const RegisterAllocator)),
                    next_block_boundary.to_instruction_index(),
                );
                // Store current spill state (as the state at end of block). For
                // simplicity, we store the active ranges, e.g., the live ranges that
                // are not spilled.
                RegisterAllocationData::remember_spill_state(
                    RegisterAllocator::data(this as *const RegisterAllocator),
                    last_block,
                    Self::active_live_ranges(this),
                );
                // Only reset the state if this was not a direct fallthrough. Otherwise
                // control flow resolution will get confused (it does not expect changes
                // across fallthrough edges.).
                let fallthrough = InstructionBlock::predecessor_count(current_block) == 1
                    && (*ZoneVector::<RpoNumber>::index(InstructionBlock::predecessors(current_block), 0))
                        .is_next(InstructionBlock::rpo_number(current_block));
                // When crossing a deferred/non-deferred boundary, we have to load or
                // remove the deferred fixed ranges from inactive.
                if in_deferred_block != InstructionBlock::is_deferred(current_block) {
                    in_deferred_block = InstructionBlock::is_deferred(current_block);
                    Self::forward_state_to(this, next_block_boundary);
                    Self::update_deferred_fixed_ranges(this, current_block);
                }
                // Allocation relies on the fact that each non-deferred block has at
                // least one non-deferred predecessor. Check this invariant here.
                if !fallthrough {
                    // We are currently at next_block_boundary - 1. Move the state to the
                    // actual block boundary position. In particular, we have to
                    // reactivate inactive ranges so that they get rescheduled for
                    // allocation if they were not live at the predecessors.
                    Self::forward_state_to(this, next_block_boundary);
                    rt::object!(
                        to_be_live = SmallZoneMapI32::construct(RegisterAllocator::allocation_zone(
                            this as *const RegisterAllocator
                        ))
                    );
                    // If we end up deciding to use the state of the immediate
                    // predecessor, it is better not to perform a change. It would lead to
                    // the same outcome anyway.
                    // This may never happen on boundaries between deferred and
                    // non-deferred code, as we rely on explicit respill to ensure we
                    // spill at definition.
                    let mut no_change_required = false;
                    let pick_state_from = LinearScanAllocatorAllocateRegistersClosure { this_: this, current_block };
                    // Multiple cases here:
                    // 1) We have a single predecessor => this is a control flow split, so
                    //     just restore the predecessor state.
                    // 2) We have two predecessors => this is a conditional, so break ties
                    //     based on what to do based on forward uses, trying to benefit
                    //     the same branch if in doubt (make one path fast).
                    // 3) We have many predecessors => this is a switch. Compute union
                    //     based on majority, break ties by looking forward.
                    if InstructionBlock::predecessor_count(current_block) == 1 {
                        trace!(
                            c"Single predecessor for B%d\n".as_ptr(),
                            InstructionBlock::rpo_number(current_block).to_int()
                        );
                        no_change_required = LinearScanAllocatorAllocateRegistersClosure::call(
                            &raw const pick_state_from,
                            *ZoneVector::<RpoNumber>::index(InstructionBlock::predecessors(current_block), 0),
                            to_be_live,
                        );
                    } else if InstructionBlock::predecessor_count(current_block) == 2 {
                        trace!(
                            c"Two predecessors for B%d\n".as_ptr(),
                            InstructionBlock::rpo_number(current_block).to_int()
                        );
                        // If one of the branches does not contribute any information,
                        // e.g. because it is deferred or a back edge, we can short cut
                        // here right away.
                        let chosen_predecessor: RpoNumber = if !Self::consider_block_for_control_flow(
                            this,
                            current_block,
                            *ZoneVector::<RpoNumber>::index(InstructionBlock::predecessors(current_block), 0),
                        ) {
                            *ZoneVector::<RpoNumber>::index(InstructionBlock::predecessors(current_block), 1)
                        } else if !Self::consider_block_for_control_flow(
                            this,
                            current_block,
                            *ZoneVector::<RpoNumber>::index(InstructionBlock::predecessors(current_block), 1),
                        ) {
                            *ZoneVector::<RpoNumber>::index(InstructionBlock::predecessors(current_block), 0)
                        } else {
                            Self::choose_one_of_two_predecessor_states(this, current_block, next_block_boundary)
                        };
                        no_change_required = LinearScanAllocatorAllocateRegistersClosure::call(
                            &raw const pick_state_from,
                            chosen_predecessor,
                            to_be_live,
                        );
                    } else {
                        // Merge at the end of, e.g., a switch.
                        Self::compute_state_from_many_predecessors(this, current_block, to_be_live);
                    }
                    if !no_change_required {
                        Self::spill_not_live_ranges(this, to_be_live, next_block_boundary);
                        Self::reload_live_ranges(this, to_be_live, next_block_boundary);
                    }
                }
                // Update block information
                last_block = InstructionBlock::rpo_number(current_block);
                next_block_boundary = LifetimePosition::instruction_from_instruction_index(
                    InstructionBlock::last_instruction_index(current_block),
                )
                .next_full_start();
                // We might have created new unhandled live ranges, so cycle around the
                // loop to make sure we pick the top most range in unhandled for
                // processing.
                continue;
            }
            trace!(
                c"Processing interval %d:%d start=%d\n".as_ptr(),
                TopLevelLiveRange::vreg(LiveRange::top_level(current)),
                LiveRange::relative_id(current),
                position.value()
            );
            // Now we can erase current, as we are sure to process it.
            MultisetLiveRange::erase(
                Self::unhandled_live_ranges(this) as *mut MultisetLiveRange,
                MultisetLiveRange::begin(Self::unhandled_live_ranges(this) as *mut MultisetLiveRange),
            );
            if LiveRange::is_top_level(current) && Self::try_reuse_spill_for_phi(this, LiveRange::top_level(current)) {
                continue;
            }
            Self::forward_state_to(this, position);
            Self::process_current_range(this, current);
        }
        if FlagValues::TRACE_TURBO_ALLOC.to_bool() {
            Self::print_range_overview(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocatorAllocateRegistersClosure {
    pub this_: *mut LinearScanAllocator,
    pub current_block: *mut InstructionBlock,
}

impl LinearScanAllocatorAllocateRegistersClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pred: RpoNumber, to_be_live: *mut SmallZoneMapI32) -> bool {
        trace!(c"Using information from B%d\n".as_ptr(), pred.to_int());
        // If this is a fall-through that is not across a deferred
        // boundary, there is nothing to do.
        let is_noop = pred.is_next(InstructionBlock::rpo_number((*this).current_block));
        if !is_noop {
            let spill_state = RegisterAllocationData::get_spill_state(
                RegisterAllocator::data((*this).this_ as *const RegisterAllocator),
                pred,
            );
            trace!(
                c"Not a fallthrough. Adding %zu elements...\n".as_ptr(),
                ZoneVector::<*mut LiveRange>::size(spill_state)
            );
            let pred_end = LifetimePosition::gap_from_instruction_index(InstructionBlock::code_end(
                InstructionSequence::instruction_block_at(
                    RegisterAllocator::code((*this).this_ as *const RegisterAllocator),
                    pred,
                ),
            ));
            for range in rt::values(
                ZoneVector::<*mut LiveRange>::begin(spill_state),
                ZoneVector::<*mut LiveRange>::end(spill_state),
            ) {
                // Filter out ranges that were split or had their register
                // stolen by backwards working spill heuristics. These have
                // been spilled after the fact, so ignore them.
                if LiveRange::end(range).lt(pred_end) || !LiveRange::has_register_assigned(range) {
                    continue;
                }
                SmallMapI32TopLevelLiveRange::emplace::<TopLevelLiveRange>(
                    to_be_live as *mut SmallMapI32TopLevelLiveRange,
                    &mut LiveRange::top_level(range),
                    &mut LiveRange::assigned_register(range),
                );
            }
        }
        is_noop
    }
}

impl LinearScanAllocator {
    pub unsafe fn set_live_range_assigned_register(this: *mut Self, range: *mut LiveRange, reg: i32) {
        RegisterAllocationData::mark_allocated(
            RegisterAllocator::data(this as *const RegisterAllocator),
            LiveRange::representation(range),
            reg,
        );
        LiveRange::set_assigned_register(range, reg);
        LiveRange::set_use_hints(range, reg);
        LiveRange::update_bundle_register(range, reg);
        if LiveRange::is_top_level(range) && TopLevelLiveRange::is_loop_phi(LiveRange::top_level(range)) {
            PhiMapValue::set_assigned_register(
                RegisterAllocationData::get_phi_map_value_for_top_level_live_range(
                    RegisterAllocator::data(this as *const RegisterAllocator),
                    LiveRange::top_level(range),
                ),
                reg,
            );
        }
    }

    /// Helper methods for updating the life range lists.
    pub unsafe fn add_to_active(this: *mut Self, range: *mut LiveRange) {
        trace!(
            c"Add live range %d:%d in %s to active\n".as_ptr(),
            TopLevelLiveRange::vreg(LiveRange::top_level(range)),
            LiveRange::relative_id(range),
            RegisterAllocator::register_name_machine_representation(
                this as *const RegisterAllocator,
                LiveRange::assigned_register(range),
                LiveRange::representation(range)
            )
        );
        ZoneVector::<*mut LiveRange>::push_back(Self::active_live_ranges(this), &raw const range);
        (*this).next_active_ranges_change = *min::<LifetimePosition>(
            &raw const (*this).next_active_ranges_change,
            &LiveRange::next_end_after(range, LiveRange::start(range)),
        );
    }

    pub unsafe fn add_to_inactive(this: *mut Self, range: *mut LiveRange) {
        trace!(
            c"Add live range %d:%d to inactive\n".as_ptr(),
            TopLevelLiveRange::vreg(LiveRange::top_level(range)),
            LiveRange::relative_id(range)
        );
        (*this).next_inactive_ranges_change = *min::<LifetimePosition>(
            &raw const (*this).next_inactive_ranges_change,
            &LiveRange::next_start_after(range, LiveRange::start(range)),
        );
        // Keep `inactive_live_ranges` sorted.
        ZoneVector::<*mut LiveRange>::insert_ptr_3(
            Self::inactive_live_ranges(this, LiveRange::assigned_register(range)),
            upper_bound_with_comp::<*mut *mut LiveRange, *mut LiveRange, InactiveLiveRangeOrdering>(
                ZoneVector::<*mut LiveRange>::begin(Self::inactive_live_ranges(
                    this,
                    LiveRange::assigned_register(range),
                )),
                ZoneVector::<*mut LiveRange>::end(Self::inactive_live_ranges(
                    this,
                    LiveRange::assigned_register(range),
                )),
                &raw const range,
                rt::zeroed!(InactiveLiveRangeOrdering),
            ),
            1,
            &raw const range,
        );
    }

    pub unsafe fn add_to_unhandled(this: *mut Self, range: *mut LiveRange) {
        if range.is_null() || LiveRange::is_empty(range) {
            return;
        }
        trace!(
            c"Add live range %d:%d to unhandled\n".as_ptr(),
            TopLevelLiveRange::vreg(LiveRange::top_level(range)),
            LiveRange::relative_id(range)
        );
        MultisetLiveRange::insert::<*const *mut LiveRange>(
            Self::unhandled_live_ranges(this) as *mut MultisetLiveRange,
            &raw const range,
        );
    }

    pub unsafe fn active_to_handled(this: *mut Self, it: *mut *mut LiveRange) -> *mut *mut LiveRange {
        trace!(
            c"Moving live range %d:%d from active to handled\n".as_ptr(),
            TopLevelLiveRange::vreg(LiveRange::top_level(*it)),
            LiveRange::relative_id(*it)
        );
        ZoneVector::<*mut LiveRange>::erase(Self::active_live_ranges(this), it)
    }

    pub unsafe fn active_to_inactive(
        this: *mut Self,
        it: *mut *mut LiveRange,
        position: LifetimePosition,
    ) -> *mut *mut LiveRange {
        let range = *it;
        trace!(
            c"Moving live range %d:%d from active to inactive\n".as_ptr(),
            TopLevelLiveRange::vreg(LiveRange::top_level(range)),
            LiveRange::relative_id(range)
        );
        let next_active = LiveRange::next_start_after(range, position);
        (*this).next_inactive_ranges_change =
            *min::<LifetimePosition>(&raw const (*this).next_inactive_ranges_change, &raw const next_active);
        // Keep `inactive_live_ranges` sorted.
        ZoneVector::<*mut LiveRange>::insert_ptr_3(
            Self::inactive_live_ranges(this, LiveRange::assigned_register(range)),
            upper_bound_with_comp::<*mut *mut LiveRange, *mut LiveRange, InactiveLiveRangeOrdering>(
                ZoneVector::<*mut LiveRange>::begin(Self::inactive_live_ranges(
                    this,
                    LiveRange::assigned_register(range),
                )),
                ZoneVector::<*mut LiveRange>::end(Self::inactive_live_ranges(
                    this,
                    LiveRange::assigned_register(range),
                )),
                &raw const range,
                rt::zeroed!(InactiveLiveRangeOrdering),
            ),
            1,
            &raw const range,
        );
        ZoneVector::<*mut LiveRange>::erase(Self::active_live_ranges(this), it)
    }

    pub unsafe fn inactive_to_handled(this: *mut Self, it: *mut *mut LiveRange) -> *mut *mut LiveRange {
        let range = *it;
        trace!(
            c"Moving live range %d:%d from inactive to handled\n".as_ptr(),
            TopLevelLiveRange::vreg(LiveRange::top_level(range)),
            LiveRange::relative_id(range)
        );
        let reg = LiveRange::assigned_register(range);
        // This must keep the order of `inactive_live_ranges` intact since one of its
        // callers `split_and_spill_intersecting` relies on it being sorted.
        ZoneVector::<*mut LiveRange>::erase(Self::inactive_live_ranges(this, reg), it)
    }

    pub unsafe fn inactive_to_active(
        this: *mut Self,
        it: *mut *mut LiveRange,
        position: LifetimePosition,
    ) -> *mut *mut LiveRange {
        let range = *it;
        ZoneVector::<*mut LiveRange>::push_back(Self::active_live_ranges(this), &raw const range);
        trace!(
            c"Moving live range %d:%d from inactive to active\n".as_ptr(),
            TopLevelLiveRange::vreg(LiveRange::top_level(range)),
            LiveRange::relative_id(range)
        );
        (*this).next_active_ranges_change = *min::<LifetimePosition>(
            &raw const (*this).next_active_ranges_change,
            &LiveRange::next_end_after(range, position),
        );
        let reg = LiveRange::assigned_register(range);
        // Remove the element without copying O(n) subsequent elements.
        // The order of `inactive_live_ranges` is established afterwards by sorting in
        // `forward_state_to`, which is the only caller.
        swap_ref::<*mut LiveRange>(it, ZoneVector::<*mut LiveRange>::back(Self::inactive_live_ranges(this, reg)));
        ZoneVector::<*mut LiveRange>::pop_back(Self::inactive_live_ranges(this, reg));
        it
    }

    pub unsafe fn forward_state_to(this: *mut Self, position: LifetimePosition) {
        if position.ge((*this).next_active_ranges_change) {
            (*this).next_active_ranges_change = LifetimePosition::max_position();
            let mut it = ZoneVector::<*mut LiveRange>::begin(Self::active_live_ranges(this));
            while it != ZoneVector::<*mut LiveRange>::end(Self::active_live_ranges(this)) {
                let cur_active = *it;
                if LiveRange::end(cur_active).le(position) {
                    it = Self::active_to_handled(this, it);
                } else if !LiveRange::covers(cur_active, position) {
                    it = Self::active_to_inactive(this, it, position);
                } else {
                    (*this).next_active_ranges_change = *min::<LifetimePosition>(
                        &raw const (*this).next_active_ranges_change,
                        &LiveRange::next_end_after(cur_active, position),
                    );
                    it = it.add(1);
                }
            }
        }
        if position.ge((*this).next_inactive_ranges_change) {
            (*this).next_inactive_ranges_change = LifetimePosition::max_position();
            let mut reg: i32 = 0;
            while reg < RegisterAllocator::num_registers(this as *const RegisterAllocator) {
                let mut it = ZoneVector::<*mut LiveRange>::begin(Self::inactive_live_ranges(this, reg));
                while it != ZoneVector::<*mut LiveRange>::end(Self::inactive_live_ranges(this, reg)) {
                    let cur_inactive = *it;
                    if LiveRange::end(cur_inactive).le(position) {
                        it = Self::inactive_to_handled(this, it);
                    } else if LiveRange::covers(cur_inactive, position) {
                        it = Self::inactive_to_active(this, it, position);
                    } else {
                        // This modifies `cur_inactive.next_start` and thus
                        // invalidates the ordering of `inactive_live_ranges(reg)`.
                        (*this).next_inactive_ranges_change = *min::<LifetimePosition>(
                            &raw const (*this).next_inactive_ranges_change,
                            &LiveRange::next_start_after(cur_inactive, position),
                        );
                        it = it.add(1);
                    }
                }
                sort_with_comp_ptr::<*mut LiveRange, InactiveLiveRangeOrdering>(
                    ZoneVector::<*mut LiveRange>::begin(Self::inactive_live_ranges(this, reg)),
                    ZoneVector::<*mut LiveRange>::end(Self::inactive_live_ranges(this, reg)),
                    rt::zeroed!(InactiveLiveRangeOrdering),
                );
                reg += 1;
            }
        }
    }

    pub unsafe fn last_deferred_instruction_index(this: *mut Self, mut start: *mut InstructionBlock) -> i32 {
        let last_block = RpoNumber::from_int(
            InstructionSequence::instruction_block_count(RegisterAllocator::code(this as *const RegisterAllocator))
                .wrapping_sub(1),
        );
        while InstructionBlock::rpo_number(start).lt(last_block) {
            let next = InstructionSequence::instruction_block_at(
                RegisterAllocator::code(this as *const RegisterAllocator),
                InstructionBlock::rpo_number(start).next(),
            );
            if !InstructionBlock::is_deferred(next) {
                break;
            }
            start = next;
        }
        InstructionBlock::last_instruction_index(start)
    }

    pub unsafe fn get_fp_register_set(
        this: *const Self,
        rep: MachineRepresentation,
        num_regs: *mut i32,
        num_codes: *mut i32,
        codes: *mut *const i32,
    ) {
        if matches!(rep, MachineRepresentation::Float32) {
            *num_regs = RegisterConfiguration::num_float_registers(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
            *num_codes = RegisterConfiguration::num_allocatable_float_registers(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
            *codes = RegisterConfiguration::allocatable_float_codes(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
        } else if matches!(rep, MachineRepresentation::Simd128) {
            *num_regs = RegisterConfiguration::num_simd128_registers(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
            *num_codes = RegisterConfiguration::num_allocatable_simd128_registers(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
            *codes = RegisterConfiguration::allocatable_simd128_codes(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
        } else if matches!(rep, MachineRepresentation::Simd256) {
            *num_regs = RegisterConfiguration::num_simd256_registers(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
            *num_codes = RegisterConfiguration::num_allocatable_simd256_registers(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
            *codes = RegisterConfiguration::allocatable_simd256_codes(RegisterAllocationData::config(
                RegisterAllocator::data(this as *const RegisterAllocator),
            ));
        } else {
            unreachable!();
        }
    }

    pub unsafe fn get_simd128_register_set(
        this: *const Self,
        num_regs: *mut i32,
        num_codes: *mut i32,
        codes: *mut *const i32,
    ) {
        *num_regs = RegisterConfiguration::num_simd128_registers(RegisterAllocationData::config(
            RegisterAllocator::data(this as *const RegisterAllocator),
        ));
        *num_codes = RegisterConfiguration::num_allocatable_simd128_registers(RegisterAllocationData::config(
            RegisterAllocator::data(this as *const RegisterAllocator),
        ));
        *codes = RegisterConfiguration::allocatable_simd128_codes(RegisterAllocationData::config(
            RegisterAllocator::data(this as *const RegisterAllocator),
        ));
    }

    /// Computes the lifetime position until which each register of range's
    /// representation is free (or `max_position` if it has no conflicts).
    /// Results are populated in `free_until_pos`.
    pub unsafe fn find_free_registers_for_range(
        this: *mut Self,
        range: *mut LiveRange,
        positions: Vector<LifetimePosition>,
    ) {
        let mut num_regs_for_rep = RegisterAllocator::num_registers(this as *const RegisterAllocator);
        let mut num_codes_unused = RegisterAllocator::num_allocatable_registers(this as *const RegisterAllocator);
        let mut codes_unused = RegisterAllocator::allocatable_register_codes(this as *const RegisterAllocator);
        let rep = LiveRange::representation(range);
        if matches!(FP_ALIASING, AliasingKind::Combine)
            && matches!(rep, MachineRepresentation::Float32 | MachineRepresentation::Simd128)
        {
            Self::get_fp_register_set(
                this,
                rep,
                &raw mut num_regs_for_rep,
                &raw mut num_codes_unused,
                &raw mut codes_unused,
            );
        } else if matches!(FP_ALIASING, AliasingKind::Independent) && matches!(rep, MachineRepresentation::Simd128) {
            Self::get_simd128_register_set(
                this,
                &raw mut num_regs_for_rep,
                &raw mut num_codes_unused,
                &raw mut codes_unused,
            );
        }
        // All registers are considered free until the end initially, and refined
        // below by checking registers already assigned to active and inactive ranges.
        let mut i: i32 = 0;
        while i < num_regs_for_rep {
            *positions.index(i as usize) = LifetimePosition::max_position();
            i += 1;
        }
        let range_2 = Self::active_live_ranges(this);
        for cur_active in
            rt::values(ZoneVector::<*mut LiveRange>::begin(range_2), ZoneVector::<*mut LiveRange>::end(range_2))
        {
            let mut cur_reg = LiveRange::assigned_register(cur_active);
            if !matches!(FP_ALIASING, AliasingKind::Combine)
                || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
            {
                *positions.index(cur_reg as usize) = LifetimePosition::gap_from_instruction_index(0);
                trace!(
                    c"Register %s is free until pos %d (1) due to %d\n".as_ptr(),
                    RegisterAllocator::register_name_machine_representation(
                        this as *const RegisterAllocator,
                        cur_reg,
                        LiveRange::representation(cur_active)
                    ),
                    LifetimePosition::gap_from_instruction_index(0).value(),
                    TopLevelLiveRange::vreg(LiveRange::top_level(cur_active))
                );
            } else {
                let mut alias_base_index: i32 = -1;
                let mut aliases = RegisterConfiguration::get_aliases(
                    RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                    LiveRange::representation(cur_active),
                    cur_reg,
                    rep,
                    &raw mut alias_base_index,
                );
                while {
                    let v = aliases;
                    aliases = v.wrapping_sub(1);
                    v
                } != 0
                {
                    let aliased_reg = alias_base_index.wrapping_add(aliases);
                    *positions.index(aliased_reg as usize) = LifetimePosition::gap_from_instruction_index(0);
                    trace!(
                        c"Register %s is free until pos %d (1) due to %d\n".as_ptr(),
                        RegisterAllocator::register_name_machine_representation(
                            this as *const RegisterAllocator,
                            aliased_reg,
                            rep
                        ),
                        LifetimePosition::gap_from_instruction_index(0).value(),
                        TopLevelLiveRange::vreg(LiveRange::top_level(cur_active))
                    );
                }
            }
        }
        let mut cur_reg: i32 = 0;
        while cur_reg < RegisterAllocator::num_registers(this as *const RegisterAllocator) {
            let range_3 = Self::inactive_live_ranges(this, cur_reg);
            for cur_inactive in
                rt::values(ZoneVector::<*mut LiveRange>::begin(range_3), ZoneVector::<*mut LiveRange>::end(range_3))
            {
                // No need to carry out intersections, when this register won't be
                // interesting to this range anyway.
                // TODO(mtrofin): extend to aliased ranges, too.
                if (!matches!(FP_ALIASING, AliasingKind::Combine)
                    || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator))
                    && ((*positions.index(cur_reg as usize)).le(LiveRange::next_start(cur_inactive))
                        || LiveRange::end(range).le(LiveRange::next_start(cur_inactive)))
                {
                    break;
                }
                let next_intersection = LiveRange::first_intersection(cur_inactive, range);
                if !next_intersection.is_valid() {
                    continue;
                }
                if !matches!(FP_ALIASING, AliasingKind::Combine)
                    || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                {
                    *positions.index(cur_reg as usize) =
                        *min::<LifetimePosition>(positions.index(cur_reg as usize), &raw const next_intersection);
                    trace!(
                        c"Register %s is free until pos %d (2)\n".as_ptr(),
                        RegisterAllocator::register_name_machine_representation(
                            this as *const RegisterAllocator,
                            cur_reg,
                            LiveRange::representation(cur_inactive)
                        ),
                        (*positions.index(cur_reg as usize)).value()
                    );
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases = RegisterConfiguration::get_aliases(
                        RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                        LiveRange::representation(cur_inactive),
                        cur_reg,
                        rep,
                        &raw mut alias_base_index,
                    );
                    while {
                        let v = aliases;
                        aliases = v.wrapping_sub(1);
                        v
                    } != 0
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        *positions.index(aliased_reg as usize) = *min::<LifetimePosition>(
                            positions.index(aliased_reg as usize),
                            &raw const next_intersection,
                        );
                        trace!(
                            c"Register %s is free until pos %d (2)\n".as_ptr(),
                            RegisterAllocator::register_name_machine_representation(
                                this as *const RegisterAllocator,
                                aliased_reg,
                                rep
                            ),
                            (*positions.index(aliased_reg as usize)).value()
                        );
                    }
                }
            }
            cur_reg += 1;
        }
    }

    /// High-level register allocation summary:
    ///
    /// We attempt to first allocate the preferred (hint) register. If that is not
    /// possible, we find a register that's free, and allocate that. If that's not
    /// possible, we search for a register to steal from a range that was allocated.
    /// The goal is to optimize for throughput by avoiding register-to-memory moves,
    /// which are expensive.
    pub unsafe fn process_current_range(this: *mut Self, current: *mut LiveRange) {
        let mut free_until_pos = array::<LifetimePosition, 32>::new_2();
        Self::find_free_registers_for_range(
            this,
            current,
            Vector::<LifetimePosition>::from_array::<32>(&raw mut free_until_pos),
        );
        if !Self::try_allocate_preferred_reg(
            this,
            current,
            ConstVector::<LifetimePosition>::from_array::<32>(&raw mut free_until_pos),
        ) {
            if !Self::try_allocate_free_reg(
                this,
                current,
                ConstVector::<LifetimePosition>::from_array::<32>(&raw mut free_until_pos),
            ) {
                Self::allocate_blocked_reg(this, current);
            }
        }
        if LiveRange::has_register_assigned(current) {
            Self::add_to_active(this, current);
        }
    }

    pub unsafe fn try_allocate_preferred_reg(
        this: *mut Self,
        current: *mut LiveRange,
        free_until_pos: ConstVector<LifetimePosition>,
    ) -> bool {
        let mut hint_register: i32 = 0;
        if LiveRange::register_from_control_flow(current, &raw mut hint_register)
            || LiveRange::register_from_first_hint(current, &raw mut hint_register)
            || LiveRange::register_from_bundle(current, &raw mut hint_register)
        {
            if FlagValues::TRACE_TURBO_ALLOC.to_bool() {
                print_f(
                    c"Found reg hint %s (free until [%d) for live range %d:%d (end %d[).\n".as_ptr(),
                    rt::va!(
                        RegisterAllocator::register_name_machine_representation(
                            this as *const RegisterAllocator,
                            hint_register,
                            LiveRange::representation(current)
                        ),
                        (*free_until_pos.index(hint_register as usize)).value(),
                        TopLevelLiveRange::vreg(LiveRange::top_level(current)),
                        LiveRange::relative_id(current),
                        LiveRange::end(current).value()
                    ),
                );
            }
            // The desired register is free until the end of the current live range.
            if (*free_until_pos.index(hint_register as usize)).ge(LiveRange::end(current)) {
                trace!(
                    c"Assigning preferred reg %s to live range %d:%d\n".as_ptr(),
                    RegisterAllocator::register_name_machine_representation(
                        this as *const RegisterAllocator,
                        hint_register,
                        LiveRange::representation(current)
                    ),
                    TopLevelLiveRange::vreg(LiveRange::top_level(current)),
                    LiveRange::relative_id(current)
                );
                Self::set_live_range_assigned_register(this, current, hint_register);
                return true;
            }
        }
        false
    }

    pub unsafe fn pick_register_that_is_available_longest(
        this: *mut Self,
        current: *mut LiveRange,
        hint_reg: i32,
        free_until_pos: ConstVector<LifetimePosition>,
    ) -> i32 {
        let mut num_regs: i32 = 0; // used only for the call to get_fp_register_set.
        let mut num_codes = RegisterAllocator::num_allocatable_registers(this as *const RegisterAllocator);
        let mut codes = RegisterAllocator::allocatable_register_codes(this as *const RegisterAllocator);
        let rep = LiveRange::representation(current);
        if matches!(FP_ALIASING, AliasingKind::Combine)
            && matches!(rep, MachineRepresentation::Float32 | MachineRepresentation::Simd128)
        {
            Self::get_fp_register_set(this, rep, &raw mut num_regs, &raw mut num_codes, &raw mut codes);
        } else if matches!(FP_ALIASING, AliasingKind::Independent) && matches!(rep, MachineRepresentation::Simd128) {
            Self::get_simd128_register_set(this, &raw mut num_regs, &raw mut num_codes, &raw mut codes);
        }
        // Find the register which stays free for the longest time. Check for
        // the hinted register first, as we might want to use that one. Only
        // count full instructions for free ranges, as an instruction's internal
        // positions do not help but might shadow a hinted register. This is
        // typically the case for function calls, where all registered are
        // cloberred after the call except for the argument registers, which are
        // set before the call. Hence, the argument registers always get ignored,
        // as their available time is shorter.
        let mut reg: i32 = if hint_reg == UNASSIGNED_REGISTER { *codes.add(0) } else { hint_reg };
        let mut current_free = (*free_until_pos.index(reg as usize)).to_instruction_index();
        let mut i: i32 = 0;
        while i < num_codes {
            let code = *codes.offset(i as isize);
            // Prefer registers that have no fixed uses to avoid blocking later hints.
            // We use the first register that has no fixed uses to ensure we use
            // byte addressable registers in ia32 first.
            let candidate_free = (*free_until_pos.index(code as usize)).to_instruction_index();
            trace!(
                c"Register %s in free until %d\n".as_ptr(),
                RegisterAllocator::register_name_machine_representation(
                    this as *const RegisterAllocator,
                    code,
                    LiveRange::representation(current)
                ),
                candidate_free
            );
            if candidate_free > current_free
                || (candidate_free == current_free
                    && reg != hint_reg
                    && (RegisterAllocationData::has_fixed_use(
                        RegisterAllocator::data(this as *const RegisterAllocator),
                        LiveRange::representation(current),
                        reg,
                    ) && !RegisterAllocationData::has_fixed_use(
                        RegisterAllocator::data(this as *const RegisterAllocator),
                        LiveRange::representation(current),
                        code,
                    )))
            {
                reg = code;
                current_free = candidate_free;
            }
            i += 1;
        }
        reg
    }

    pub unsafe fn try_allocate_free_reg(
        this: *mut Self,
        current: *mut LiveRange,
        free_until_pos: ConstVector<LifetimePosition>,
    ) -> bool {
        // Compute register hint, if such exists.
        let mut hint_reg = UNASSIGNED_REGISTER;
        if !(LiveRange::register_from_control_flow(current, &raw mut hint_reg)
            || LiveRange::register_from_first_hint(current, &raw mut hint_reg))
        {
            LiveRange::register_from_bundle(current, &raw mut hint_reg);
        }
        let reg = Self::pick_register_that_is_available_longest(this, current, hint_reg, free_until_pos);
        let pos = *free_until_pos.index(reg as usize);
        if pos.le(LiveRange::start(current)) {
            // All registers are blocked.
            return false;
        }
        if pos.lt(LiveRange::end(current)) {
            // Register reg is available at the range start but becomes blocked before
            // the range end. Split current before the position where it becomes
            // blocked. Shift the split position to the last gap position. This is to
            // ensure that if a connecting move is needed, that move coincides with the
            // start of the range that it defines. See crbug.com/1182985.
            let gap_pos: LifetimePosition = if pos.is_gap_position() { pos } else { pos.full_start().end() };
            if gap_pos.le(LiveRange::start(current)) {
                return false;
            }
            let tail = RegisterAllocator::split_range_at(this as *mut RegisterAllocator, current, gap_pos);
            Self::add_to_unhandled(this, tail);
            // Try to allocate preferred register once more.
            if Self::try_allocate_preferred_reg(this, current, free_until_pos) {
                return true;
            }
        }
        // Register reg is available at the range start and is free until the range
        // end.
        trace!(
            c"Assigning free reg %s to live range %d:%d\n".as_ptr(),
            RegisterAllocator::register_name_machine_representation(
                this as *const RegisterAllocator,
                reg,
                LiveRange::representation(current)
            ),
            TopLevelLiveRange::vreg(LiveRange::top_level(current)),
            LiveRange::relative_id(current)
        );
        Self::set_live_range_assigned_register(this, current, reg);
        true
    }

    pub unsafe fn allocate_blocked_reg(this: *mut Self, current: *mut LiveRange) {
        let register_use = LiveRange::next_register_position(current, LiveRange::start(current));
        if register_use.is_null() {
            // There is no use in the current live range that requires a register.
            // We can just spill it.
            let mut begin_spill: *mut LiveRange = std::ptr::null_mut::<LiveRange>();
            let spill_pos = RegisterAllocator::find_optimal_spilling_pos(
                this as *mut RegisterAllocator,
                current,
                LiveRange::start(current),
                &raw mut begin_spill,
            );
            Self::maybe_spill_previous_ranges(this, begin_spill, spill_pos, current);
            RegisterAllocator::spill(this as *mut RegisterAllocator, current);
            return;
        }
        let rep = LiveRange::representation(current);
        // use_pos keeps track of positions a register/alias is used at.
        // block_pos keeps track of positions where a register/alias is blocked
        // from.
        let mut use_pos = array::<LifetimePosition, 32>::new_2();
        array::<LifetimePosition, 32>::fill(&raw mut use_pos, &LifetimePosition::max_position());
        let mut block_pos = array::<LifetimePosition, 32>::new_2();
        array::<LifetimePosition, 32>::fill(&raw mut block_pos, &LifetimePosition::max_position());
        let range = Self::active_live_ranges(this);
        for range in rt::values(ZoneVector::<*mut LiveRange>::begin(range), ZoneVector::<*mut LiveRange>::end(range)) {
            let mut cur_reg = LiveRange::assigned_register(range);
            let is_fixed_or_cant_spill = TopLevelLiveRange::is_fixed(LiveRange::top_level(range))
                || !LiveRange::can_be_spilled(range, LiveRange::start(current));
            if !matches!(FP_ALIASING, AliasingKind::Combine)
                || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
            {
                if is_fixed_or_cant_spill {
                    let from = LifetimePosition::gap_from_instruction_index(0);
                    let to = array::<LifetimePosition, 32>::index(&raw mut use_pos, cur_reg as usize);
                    *to = from;
                    let from_2 = to as *const LifetimePosition;
                    let to_2 = array::<LifetimePosition, 32>::index(&raw mut block_pos, cur_reg as usize);
                    *to_2 = *from_2;
                } else {
                    *array::<LifetimePosition, 32>::index(&raw mut use_pos, cur_reg as usize) =
                        LiveRange::next_lifetime_position_register_is_beneficial(range, &LiveRange::start(current));
                }
            } else {
                let mut alias_base_index: i32 = -1;
                let mut aliases = RegisterConfiguration::get_aliases(
                    RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                    LiveRange::representation(range),
                    cur_reg,
                    rep,
                    &raw mut alias_base_index,
                );
                while {
                    let v = aliases;
                    aliases = v.wrapping_sub(1);
                    v
                } != 0
                {
                    let aliased_reg = alias_base_index.wrapping_add(aliases);
                    if is_fixed_or_cant_spill {
                        let from = LifetimePosition::gap_from_instruction_index(0);
                        let to = array::<LifetimePosition, 32>::index(&raw mut use_pos, aliased_reg as usize);
                        *to = from;
                        let from_2 = to as *const LifetimePosition;
                        let to_2 = array::<LifetimePosition, 32>::index(&raw mut block_pos, aliased_reg as usize);
                        *to_2 = *from_2;
                    } else {
                        {
                            let mut t = rt::room!(LifetimePosition);
                            let mut t_2 = rt::room!(LifetimePosition);
                            let from = min::<LifetimePosition>(
                                array::<LifetimePosition, 32>::index(&raw mut block_pos, aliased_reg as usize),
                                {
                                    t = LiveRange::start(current);
                                    t_2 = LiveRange::next_lifetime_position_register_is_beneficial(range, &raw const t);
                                    &raw const t_2
                                },
                            );
                            let to = array::<LifetimePosition, 32>::index(&raw mut use_pos, aliased_reg as usize);
                            *to = *from;
                        }
                    }
                }
            }
        }
        let mut cur_reg: i32 = 0;
        while cur_reg < RegisterAllocator::num_registers(this as *const RegisterAllocator) {
            let range_2 = Self::inactive_live_ranges(this, cur_reg);
            for range in
                rt::values(ZoneVector::<*mut LiveRange>::begin(range_2), ZoneVector::<*mut LiveRange>::end(range_2))
            {
                let is_fixed = TopLevelLiveRange::is_fixed(LiveRange::top_level(range));
                // Don't perform costly intersections if they are guaranteed to not update
                // block_pos or use_pos.
                // TODO(mtrofin): extend to aliased ranges, too.
                if !matches!(FP_ALIASING, AliasingKind::Combine)
                    || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                {
                    if (*array::<LifetimePosition, 32>::index(&raw mut block_pos, cur_reg as usize))
                        .le(LiveRange::next_start(range))
                    {
                        break;
                    }
                    if !is_fixed
                        && (*array::<LifetimePosition, 32>::index(&raw mut use_pos, cur_reg as usize))
                            .le(LiveRange::next_start(range))
                    {
                        continue;
                    }
                }
                let next_intersection = LiveRange::first_intersection(range, current);
                if !next_intersection.is_valid() {
                    continue;
                }
                if !matches!(FP_ALIASING, AliasingKind::Combine)
                    || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                {
                    if is_fixed {
                        *array::<LifetimePosition, 32>::index(&raw mut block_pos, cur_reg as usize) =
                            *min::<LifetimePosition>(
                                array::<LifetimePosition, 32>::index(&raw mut block_pos, cur_reg as usize),
                                &raw const next_intersection,
                            );
                        *array::<LifetimePosition, 32>::index(&raw mut use_pos, cur_reg as usize) =
                            *min::<LifetimePosition>(
                                array::<LifetimePosition, 32>::index(&raw mut block_pos, cur_reg as usize),
                                array::<LifetimePosition, 32>::index(&raw mut use_pos, cur_reg as usize),
                            );
                    } else {
                        *array::<LifetimePosition, 32>::index(&raw mut use_pos, cur_reg as usize) =
                            *min::<LifetimePosition>(
                                array::<LifetimePosition, 32>::index(&raw mut use_pos, cur_reg as usize),
                                &raw const next_intersection,
                            );
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases = RegisterConfiguration::get_aliases(
                        RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                        LiveRange::representation(range),
                        cur_reg,
                        rep,
                        &raw mut alias_base_index,
                    );
                    while {
                        let v = aliases;
                        aliases = v.wrapping_sub(1);
                        v
                    } != 0
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        if is_fixed {
                            *array::<LifetimePosition, 32>::index(&raw mut block_pos, aliased_reg as usize) =
                                *min::<LifetimePosition>(
                                    array::<LifetimePosition, 32>::index(&raw mut block_pos, aliased_reg as usize),
                                    &raw const next_intersection,
                                );
                            *array::<LifetimePosition, 32>::index(&raw mut use_pos, aliased_reg as usize) =
                                *min::<LifetimePosition>(
                                    array::<LifetimePosition, 32>::index(&raw mut block_pos, aliased_reg as usize),
                                    array::<LifetimePosition, 32>::index(&raw mut use_pos, aliased_reg as usize),
                                );
                        } else {
                            *array::<LifetimePosition, 32>::index(&raw mut use_pos, aliased_reg as usize) =
                                *min::<LifetimePosition>(
                                    array::<LifetimePosition, 32>::index(&raw mut use_pos, aliased_reg as usize),
                                    &raw const next_intersection,
                                );
                        }
                    }
                }
            }
            cur_reg += 1;
        }
        // Compute register hint if it exists.
        let mut hint_reg = UNASSIGNED_REGISTER;
        if !(LiveRange::register_from_control_flow(current, &raw mut hint_reg)
            || UsePosition::hint_register(register_use, &raw mut hint_reg))
        {
            LiveRange::register_from_bundle(current, &raw mut hint_reg);
        }
        let reg = Self::pick_register_that_is_available_longest(
            this,
            current,
            hint_reg,
            ConstVector::<LifetimePosition>::from_array::<32>(&raw mut use_pos),
        );
        if (*array::<LifetimePosition, 32>::index(&raw mut use_pos, reg as usize)).lt(UsePosition::pos(register_use)) {
            // If there is a gap position before the next register use, we can
            // spill until there. The gap position will then fit the fill move.
            if LifetimePosition::exists_gap_position_between(LiveRange::start(current), UsePosition::pos(register_use))
            {
                Self::spill_between(this, current, LiveRange::start(current), UsePosition::pos(register_use));
                return;
            }
        }
        // When in a deferred block avoid stealing registers beyond the current
        // deferred region. This is required as we otherwise might spill an inactive
        // range with a start outside of deferred code and that would not be reloaded.
        let mut new_end = LiveRange::end(current);
        let block = InstructionSequence::get_instruction_block(
            RegisterAllocator::code(this as *const RegisterAllocator),
            LiveRange::start(current).to_instruction_index(),
        );
        if InstructionBlock::is_deferred(block) {
            new_end = *min::<LifetimePosition>(
                &raw const new_end,
                &LifetimePosition::instruction_from_instruction_index(Self::last_deferred_instruction_index(
                    this, block,
                ))
                .next_full_start(),
            );
        }
        // We couldn't spill until the next register use. Split before the register
        // is blocked, if applicable.
        if (*array::<LifetimePosition, 32>::index(&raw mut block_pos, reg as usize)).lt(new_end) {
            // Register becomes blocked before the current range end. Split before that
            // position.
            new_end = (*array::<LifetimePosition, 32>::index(&raw mut block_pos, reg as usize)).start();
        }
        // If there is no register available at all, we can only spill this range.
        // Happens for instance on entry to deferred code where registers might
        // become blocked yet we aim to reload ranges.
        if new_end.eq(LiveRange::start(current)) {
            Self::spill_between(this, current, new_end, UsePosition::pos(register_use));
            return;
        }
        // Split at the new end if we found one.
        if new_end.ne(LiveRange::end(current)) {
            let tail = RegisterAllocator::split_between(
                this as *mut RegisterAllocator,
                current,
                LiveRange::start(current),
                new_end,
            );
            Self::add_to_unhandled(this, tail);
        }
        // Register reg is not blocked for the whole range.
        trace!(
            c"Assigning blocked reg %s to live range %d:%d\n".as_ptr(),
            RegisterAllocator::register_name_machine_representation(
                this as *const RegisterAllocator,
                reg,
                LiveRange::representation(current)
            ),
            TopLevelLiveRange::vreg(LiveRange::top_level(current)),
            LiveRange::relative_id(current)
        );
        Self::set_live_range_assigned_register(this, current, reg);
        // This register was not free. Thus we need to find and spill
        // parts of active and inactive live regions that use the same register
        // at the same lifetime positions as current.
        Self::split_and_spill_intersecting(this, current);
    }

    pub unsafe fn split_and_spill_intersecting(this: *mut Self, current: *mut LiveRange) {
        let reg = LiveRange::assigned_register(current);
        let split_pos = LiveRange::start(current);
        let mut it = ZoneVector::<*mut LiveRange>::begin(Self::active_live_ranges(this));
        while it != ZoneVector::<*mut LiveRange>::end(Self::active_live_ranges(this)) {
            let range = *it;
            if !matches!(FP_ALIASING, AliasingKind::Combine)
                || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
            {
                if LiveRange::assigned_register(range) != reg {
                    it = it.add(1);
                    continue;
                }
            } else if !RegisterConfiguration::are_aliases(
                RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                LiveRange::representation(current),
                reg,
                LiveRange::representation(range),
                LiveRange::assigned_register(range),
            ) {
                it = it.add(1);
                continue;
            }
            let next_pos = LiveRange::next_register_position(range, LiveRange::start(current));
            let mut begin_spill: *mut LiveRange = std::ptr::null_mut::<LiveRange>();
            let spill_pos = RegisterAllocator::find_optimal_spilling_pos(
                this as *mut RegisterAllocator,
                range,
                split_pos,
                &raw mut begin_spill,
            );
            Self::maybe_spill_previous_ranges(this, begin_spill, spill_pos, range);
            if next_pos.is_null() {
                Self::spill_after(this, range, spill_pos);
            } else {
                // When spilling between spill_pos and next_pos ensure that the range
                // remains spilled at least until the start of the current live range.
                // This guarantees that we will not introduce new unhandled ranges that
                // start before the current range as this violates allocation invariants
                // and will lead to an inconsistent state of active and inactive
                // live-ranges: ranges are allocated in order of their start positions,
                // ranges are retired from active/inactive when the start of the
                // current live-range is larger than their end.
                Self::spill_between_until(
                    this,
                    range,
                    spill_pos,
                    LiveRange::start(current),
                    UsePosition::pos(next_pos),
                );
            }
            it = Self::active_to_handled(this, it);
        }
        let mut cur_reg: i32 = 0;
        while cur_reg < RegisterAllocator::num_registers(this as *const RegisterAllocator) {
            'next: {
                if !matches!(FP_ALIASING, AliasingKind::Combine)
                    || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                {
                    if cur_reg != reg {
                        break 'next;
                    }
                }
                let mut it = ZoneVector::<*mut LiveRange>::begin(Self::inactive_live_ranges(this, cur_reg));
                while it != ZoneVector::<*mut LiveRange>::end(Self::inactive_live_ranges(this, cur_reg)) {
                    let range = *it;
                    if matches!(FP_ALIASING, AliasingKind::Combine)
                        && RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                        && !RegisterConfiguration::are_aliases(
                            RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                            LiveRange::representation(current),
                            reg,
                            LiveRange::representation(range),
                            cur_reg,
                        )
                    {
                        it = it.add(1);
                        continue;
                    }
                    if TopLevelLiveRange::is_fixed(LiveRange::top_level(range)) {
                        it = it.add(1);
                        continue;
                    }
                    let mut next_intersection = LiveRange::first_intersection(range, current);
                    if next_intersection.is_valid() {
                        let next_pos = LiveRange::next_register_position(range, LiveRange::start(current));
                        if next_pos.is_null() {
                            Self::spill_after(this, range, split_pos);
                        } else {
                            next_intersection =
                                *min::<LifetimePosition>(&raw const next_intersection, &UsePosition::pos(next_pos));
                            Self::spill_between(this, range, split_pos, next_intersection);
                        }
                        it = Self::inactive_to_handled(this, it);
                    } else {
                        it = it.add(1);
                    }
                }
            }
            cur_reg += 1;
        }
    }

    // Helper methods for allocating registers.

    /// Spilling a phi at range start can be beneficial when the phi input is
    /// already spilled and shares the same spill slot. This function tries to
    /// guess if spilling the phi is beneficial based on live range bundles and
    /// spilled phi inputs.
    pub unsafe fn try_reuse_spill_for_phi(this: *mut Self, range: *mut TopLevelLiveRange) -> bool {
        if !TopLevelLiveRange::is_phi(range) {
            return false;
        }
        // Check how many operands belong to the same bundle as the output.
        let out_bundle = TopLevelLiveRange::get_bundle(range);
        let phi_map_value = RegisterAllocationData::get_phi_map_value_for_top_level_live_range(
            RegisterAllocator::data(this as *const RegisterAllocator),
            range,
        );
        let phi = PhiMapValue::phi(phi_map_value);
        let block = PhiMapValue::block(phi_map_value);
        // Count the number of spilled operands.
        let mut spilled_count: usize = 0;
        let mut i: usize = 0;
        while i < ZoneVector::<i32>::size(PhiInstruction::operands(phi)) {
            'next: {
                let op = *ZoneVector::<i32>::index_const(PhiInstruction::operands(phi), i);
                let op_range = RegisterAllocationData::get_live_range_for(
                    RegisterAllocator::data(this as *const RegisterAllocator),
                    op,
                );
                if !TopLevelLiveRange::has_spill_range(op_range)
                    || TopLevelLiveRange::get_bundle(op_range) != out_bundle
                {
                    break 'next;
                }
                let pred = InstructionSequence::instruction_block_at(
                    RegisterAllocator::code(this as *const RegisterAllocator),
                    *ZoneVector::<RpoNumber>::index_const(InstructionBlock::predecessors_const(block), i),
                ) as *const InstructionBlock;
                let pred_end = LifetimePosition::instruction_from_instruction_index(
                    InstructionBlock::last_instruction_index(pred),
                );
                let op_range_child = TopLevelLiveRange::get_child_covers(op_range, pred_end);
                if !op_range_child.is_null() && LiveRange::spilled(op_range_child) {
                    spilled_count = spilled_count.wrapping_add(1);
                }
            }
            i += 1;
        }
        // Only continue if more than half of the operands are spilled to the same
        // slot (because part of same bundle).
        if spilled_count.wrapping_mul(2) <= ZoneVector::<i32>::size(PhiInstruction::operands(phi)) {
            return false;
        }
        // If the range does not need register soon, spill it to the merged
        // spill range.
        let mut next_pos = LiveRange::start(range as *const LiveRange);
        if next_pos.is_gap_position() {
            next_pos = next_pos.next_start();
        }
        let pos = LiveRange::next_use_position_register_is_beneficial(range as *const LiveRange, next_pos);
        if pos.is_null() {
            RegisterAllocator::spill(this as *mut RegisterAllocator, range as *mut LiveRange);
            return true;
        } else if UsePosition::pos(pos).gt(LiveRange::start(range as *const LiveRange).next_start()) {
            Self::spill_between(
                this,
                range as *mut LiveRange,
                LiveRange::start(range as *const LiveRange),
                UsePosition::pos(pos),
            );
            return true;
        }
        false
    }

    /// Spill the given life range after position pos.
    pub unsafe fn spill_after(this: *mut Self, range: *mut LiveRange, pos: LifetimePosition) {
        let second_part = RegisterAllocator::split_range_at(this as *mut RegisterAllocator, range, pos);
        RegisterAllocator::spill(this as *mut RegisterAllocator, second_part);
    }

    /// Spill the given life range after position [start] and up to position [end].
    pub unsafe fn spill_between(
        this: *mut Self,
        range: *mut LiveRange,
        start: LifetimePosition,
        end: LifetimePosition,
    ) {
        Self::spill_between_until(this, range, start, start, end);
    }

    /// Spill the given life range after position [start] and up to position [end].
    /// Range is guaranteed to be spilled at least until position [until].
    pub unsafe fn spill_between_until(
        this: *mut Self,
        range: *mut LiveRange,
        start: LifetimePosition,
        until: LifetimePosition,
        end: LifetimePosition,
    ) {
        check!(start.lt(end), c"start < end");
        let second_part = RegisterAllocator::split_range_at(this as *mut RegisterAllocator, range, start);
        if LiveRange::start(second_part).lt(end) {
            // The split result intersects with [start, end[.
            // Split it at position between ]start+1, end[, spill the middle part
            // and put the rest to unhandled.

            // Make sure that the third part always starts after the start of the
            // second part, as that likely is the current position of the register
            // allocator and we cannot add ranges to unhandled that start before
            // the current position.
            let split_start = *max::<LifetimePosition>(&LiveRange::start(second_part).end(), &raw const until);
            // If end is an actual use (which it typically is) we have to split
            // so that there is a gap before so that we have space for moving the
            // value into its position.
            // However, if we have no choice, split right where asked.
            let mut third_part_end = *max::<LifetimePosition>(&raw const split_start, &end.prev_start().end());
            // Instead of spliting right after or even before the block boundary,
            // split on the boumndary to avoid extra moves.
            if RegisterAllocationData::is_block_boundary(
                RegisterAllocator::data(this as *const RegisterAllocator),
                end.start(),
            ) {
                third_part_end = *max::<LifetimePosition>(&raw const split_start, &end.start());
            }
            let third_part = RegisterAllocator::split_between(
                this as *mut RegisterAllocator,
                second_part,
                split_start,
                third_part_end,
            );
            if InstructionBlock::is_deferred(get_instruction_block(
                RegisterAllocationData::code(RegisterAllocator::data(this as *const RegisterAllocator)),
                LiveRange::start(second_part),
            )) {
                // Try to use the same register as before.
                trace!(
                    c"Setting control flow hint for %d:%d to %s\n".as_ptr(),
                    TopLevelLiveRange::vreg(LiveRange::top_level(third_part)),
                    LiveRange::relative_id(third_part),
                    RegisterAllocator::register_name_machine_representation(
                        this as *const RegisterAllocator,
                        LiveRange::controlflow_hint(range),
                        LiveRange::representation(range)
                    )
                );
                LiveRange::set_controlflow_hint(third_part, LiveRange::controlflow_hint(range));
            }
            Self::add_to_unhandled(this, third_part);
            // This can happen, even if we checked for start < end above, as we fiddle
            // with the end location. However, we are guaranteed to be after or at
            // until, so this is fine.
            if third_part != second_part {
                RegisterAllocator::spill(this as *mut RegisterAllocator, second_part);
            }
        } else {
            // The split result does not intersect with [start, end[.
            // Nothing to spill. Just put it to unhandled as whole.
            Self::add_to_unhandled(this, second_part);
        }
    }
}

impl OperandAssigner {
    pub unsafe fn construct(this: *mut Self, data: *mut RegisterAllocationData) { (*this).data = data; }

    /// Phase 5: assign spill slots.
    pub unsafe fn assign_spill_slots(this: *mut Self) {
        let mut spill_ranges =
            ZoneVector::<*mut SpillRange>::new(RegisterAllocationData::allocation_zone(Self::data(this)));
        let range = RegisterAllocationData::live_ranges_mut(Self::data(this));
        for at_1 in rt::each(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range),
            ZoneVector::<*mut TopLevelLiveRange>::end(range),
        ) {
            let range = *at_1 as *const TopLevelLiveRange;
            if TopLevelLiveRange::has_spill_range(range) {
                ZoneVector::<*mut SpillRange>::push_back_move(
                    &raw mut spill_ranges,
                    &mut TopLevelLiveRange::get_spill_range(range),
                );
            }
        }
        // At this point, the `SpillRange`s for all `TopLevelLiveRange`s should be
        // unique, since none have been merged yet.
        // Merge all `SpillRange`s that belong to the same `LiveRangeBundle`.
        let range_2 = RegisterAllocationData::live_ranges_mut(Self::data(this));
        for at_2 in rt::each(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
        ) {
            let range = *at_2 as *const TopLevelLiveRange;
            TickCounter::tick_and_maybe_enter_safepoint(RegisterAllocationData::tick_counter(Self::data(this)));
            if !TopLevelLiveRange::get_bundle(range).is_null() {
                LiveRangeBundle::merge_spill_ranges_and_clear(TopLevelLiveRange::get_bundle(range));
            }
        }
        // Now merge *all* disjoint, non-empty `SpillRange`s.
        // Formerly, this merging was O(n^2) in the number of `SpillRange`s, which
        // then dominated compile time (>40%) for some pathological cases,
        // e.g., https://crbug.com/v8/14133.
        // Now, we allow only `kMaxRetries` unsuccessful merges with directly
        // following `SpillRange`s. After each `kMaxRetries`, we exponentially
        // increase the stride, which limits the inner loop to O(log n) and thus
        // the overall merging to O(n * log n).

        // The merging above may have left some `SpillRange`s empty, remove them.
        let mut end_nonempty = remove_if_spill_range(
            ZoneVector::<*mut SpillRange>::begin(&raw mut spill_ranges),
            ZoneVector::<*mut SpillRange>::end(&raw mut spill_ranges),
            AssignSpillSlotsClosure { _empty: 0 },
        );
        let mut range_it = ZoneVector::<*mut SpillRange>::begin(&raw mut spill_ranges);
        while range_it < end_nonempty {
            TickCounter::tick_and_maybe_enter_safepoint(RegisterAllocationData::tick_counter(Self::data(this)));
            let range = *range_it;
            let max_retries: usize = 1000;
            let mut retries = max_retries;
            let mut stride: usize = 1;
            let mut other_it = range_it.add(1);
            while other_it < end_nonempty {
                let other = *other_it;
                if SpillRange::try_merge(range, other) {
                    end_nonempty = end_nonempty.sub(1);
                    iter_swap::<*mut SpillRange>(other_it, end_nonempty);
                } else {
                    retries = retries.wrapping_sub(1);
                    if retries == 0 {
                        retries = max_retries;
                        stride = stride.wrapping_mul(2);
                    }
                }
                other_it = other_it.add(stride);
            }
            range_it = range_it.add(1);
        }
        ZoneVector::<*mut SpillRange>::erase_with_last(
            &raw mut spill_ranges,
            end_nonempty,
            ZoneVector::<*mut SpillRange>::end(&raw mut spill_ranges),
        );
        // Allocate slots for the merged spill ranges.
        for range in rt::values(
            ZoneVector::<*mut SpillRange>::begin(&raw mut spill_ranges),
            ZoneVector::<*mut SpillRange>::end(&raw mut spill_ranges),
        ) {
            TickCounter::tick_and_maybe_enter_safepoint(RegisterAllocationData::tick_counter(Self::data(this)));
            if !SpillRange::has_slot(range) {
                // Allocate a new operand referring to the spill slot, aligned to the
                // operand size.
                let width = SpillRange::byte_width(range);
                let index =
                    Frame::allocate_spill_slot(RegisterAllocationData::frame(Self::data(this)), width, width, false);
                SpillRange::set_assigned_slot(range, index);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignSpillSlotsClosure {
    pub _empty: u8,
}

impl AssignSpillSlotsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, range: *const SpillRange) -> bool { SpillRange::is_empty(range) }
}

impl builder::Call<SpillRange> for AssignSpillSlotsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, range: *const SpillRange) -> bool { AssignSpillSlotsClosure::call(this, range) }
}

impl OperandAssigner {
    /// Phase 6: commit assignment.
    pub unsafe fn commit_assignment(this: *mut Self) {
        let live_ranges_size =
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this)));
        let mut range = RegisterAllocationData::live_ranges_mut(Self::data(this));
        for top_range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range),
            ZoneVector::<*mut TopLevelLiveRange>::end(range),
        ) {
            TickCounter::tick_and_maybe_enter_safepoint(RegisterAllocationData::tick_counter(Self::data(this)));
            // TODO(neis): crbug.com/831822
            let _cmp = cmp_eq_impl_usize_2(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this))),
            );
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == data()->live_ranges().size()");
            if LiveRange::is_empty(top_range as *const LiveRange) {
                continue;
            }
            let mut spill_operand = InstructionOperand::new();
            if TopLevelLiveRange::has_spill_operand(top_range) {
                let it = MapAllocatedOperandPtr::find(
                    RegisterAllocationData::slot_for_const_range(Self::data(this)) as *mut MapAllocatedOperandPtr,
                    &raw const top_range,
                );
                if map::ne::<*mut TopLevelLiveRange, *mut AllocatedOperand, TreeNodeAllocatedOperandPtr>(
                    it,
                    MapAllocatedOperandPtr::end(
                        RegisterAllocationData::slot_for_const_range(Self::data(this)) as *mut MapAllocatedOperandPtr
                    ),
                ) {
                    spill_operand =
                        (*(*__map_iterator::<TreeIteratorAllocatedOperandPtr>::arrow(&raw const it)).second).base.base;
                } else {
                    spill_operand = *TopLevelLiveRange::get_spill_operand(top_range);
                }
            } else if TopLevelLiveRange::has_spill_range(top_range) {
                spill_operand = TopLevelLiveRange::get_spill_range_operand(top_range).base.base;
            }
            if TopLevelLiveRange::is_phi(top_range) {
                PhiMapValue::commit_assignment(
                    RegisterAllocationData::get_phi_map_value_for_top_level_live_range(Self::data(this), top_range),
                    &LiveRange::get_assigned_operand(top_range as *const LiveRange),
                );
            }
            let mut range = top_range as *mut LiveRange;
            while !range.is_null() {
                let assigned = LiveRange::get_assigned_operand(range);
                LiveRange::convert_uses_to_operand(range, &raw const assigned, &raw const spill_operand);
                range = LiveRange::next(range);
            }
        }
    }
}

impl ReferenceMapPopulator {
    pub unsafe fn construct(this: *mut Self, data: *mut RegisterAllocationData) { (*this).data = data; }

    pub unsafe fn safe_points_are_in_order(this: *const Self) -> bool {
        let mut safe_point: i32 = 0;
        let range = InstructionSequence::reference_maps(RegisterAllocationData::code(Self::data(this)));
        for map in rt::values(
            ZoneVector::<*mut ReferenceMap>::begin_const(range),
            ZoneVector::<*mut ReferenceMap>::end_const(range),
        ) {
            if safe_point > ReferenceMap::instruction_position(map) {
                return false;
            }
            safe_point = ReferenceMap::instruction_position(map);
        }
        true
    }

    /// Phase 9: compute values for pointer maps.
    pub unsafe fn populate_reference_maps(this: *mut Self) {
        // Map all delayed references.
        let range = RegisterAllocationData::delayed_references(Self::data(this));
        for delayed_reference in
            rt::each(ZoneVector::<DelayedReference>::begin(range), ZoneVector::<DelayedReference>::end(range))
        {
            ReferenceMap::record_reference(
                (*delayed_reference).map,
                &AllocatedOperand::cast_instruction_operand((*delayed_reference).operand),
            );
        }
        // Iterate over all safe point positions and record a pointer
        // for all spilled live ranges at this point.
        let mut last_range_start: i32 = 0;
        let reference_maps = InstructionSequence::reference_maps(RegisterAllocationData::code(Self::data(this)));
        let mut first_it = ZoneVector::<*mut ReferenceMap>::begin_const(reference_maps);
        let live_ranges_size =
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this)));
        // Select subset of `TopLevelLiveRange`s to process, sort them by their start.
        let mut candidate_ranges =
            ZoneVector::<*mut TopLevelLiveRange>::new(RegisterAllocationData::allocation_zone(Self::data(this)));
        ZoneVector::<*mut TopLevelLiveRange>::reserve(
            &raw mut candidate_ranges,
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this))),
        );
        let range_2 = RegisterAllocationData::live_ranges_mut(Self::data(this));
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
        ) {
            // TODO(neis): crbug.com/831822
            let _cmp = cmp_eq_impl_usize_2(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this))),
            );
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == data()->live_ranges().size()");
            // Skip non-reference values.
            if !InstructionSequence::is_reference(
                RegisterAllocationData::code(Self::data(this)),
                TopLevelLiveRange::vreg(range),
            ) {
                continue;
            }
            // Skip empty live ranges.
            if LiveRange::is_empty(range as *const LiveRange) {
                continue;
            }
            if TopLevelLiveRange::has_preassigned_slot(range) {
                continue;
            }
            ZoneVector::<*mut TopLevelLiveRange>::push_back(&raw mut candidate_ranges, &raw const range);
        }
        sort_with_comp_ptr::<*mut TopLevelLiveRange, LiveRangeOrdering>(
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut candidate_ranges),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut candidate_ranges),
            rt::zeroed!(LiveRangeOrdering),
        );
        for range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(&raw mut candidate_ranges),
            ZoneVector::<*mut TopLevelLiveRange>::end(&raw mut candidate_ranges),
        ) {
            // Find the extent of the range and its children.
            let start = LiveRange::start(range as *const LiveRange).to_instruction_index();
            let end = LiveRange::end(*ZoneVector::<*mut LiveRange>::back_const(TopLevelLiveRange::children(range)))
                .to_instruction_index();
            // Ranges should be sorted, so that the first reference map in the current
            // live range has to be after {first_it}.
            last_range_start = start;
            // Step across all the safe points that are before the start of this range,
            // recording how far we step in order to save doing this for the next range.
            while first_it != ZoneVector::<*mut ReferenceMap>::end_const(reference_maps) {
                let map = *first_it;
                if ReferenceMap::instruction_position(map) >= start {
                    break;
                }
                first_it = first_it.add(1);
            }
            let mut spill_operand = InstructionOperand::new();
            if TopLevelLiveRange::has_spill_operand(range)
                && !(*TopLevelLiveRange::get_spill_operand(range)).is_constant()
            {
                spill_operand = *TopLevelLiveRange::get_spill_operand(range);
            } else if TopLevelLiveRange::has_spill_range(range) {
                spill_operand = TopLevelLiveRange::get_spill_range_operand(range).base.base;
            }
            if !spill_operand.is_invalid() {}
            let mut cur: *mut LiveRange = std::ptr::null_mut::<LiveRange>();
            // Step through the safe points to see whether they are in the range.
            let mut it = first_it;
            'outer: while it != ZoneVector::<*mut ReferenceMap>::end_const(reference_maps) {
                'next: {
                    let map = *it;
                    let safe_point = ReferenceMap::instruction_position(map);
                    // The safe points are sorted so we can stop searching here.
                    if safe_point.wrapping_sub(1) > end {
                        break 'outer;
                    }
                    // Advance to the next active range that covers the current
                    // safe point position.
                    let safe_point_pos = LifetimePosition::instruction_from_instruction_index(safe_point);
                    // Search for the child range (cur) that covers safe_point_pos. If we
                    // don't find it before the children pass safe_point_pos, keep cur at
                    // the last child, because the next safe_point_pos may be covered by cur.
                    // This may happen if cur has more than one interval, and the current
                    // safe_point_pos is in between intervals.
                    // For that reason, cur may be at most the last child.
                    // Use binary search for the first iteration, then linear search after.
                    let mut found = false;
                    if cur.is_null() {
                        cur = TopLevelLiveRange::get_child_covers(range, safe_point_pos);
                        found = !cur.is_null();
                    } else {
                        while !found {
                            if LiveRange::covers(cur, safe_point_pos) {
                                found = true;
                            } else {
                                let next = LiveRange::next(cur);
                                if next.is_null() || LiveRange::start(next).gt(safe_point_pos) {
                                    break;
                                }
                                cur = next;
                            }
                        }
                    }
                    if !found {
                        break 'next;
                    }
                    // Check if the live range is spilled and the safe point is after
                    // the spill position.
                    let spill_index = TopLevelLiveRange::spill_start_index(range);
                    if !spill_operand.is_invalid() && safe_point >= spill_index {
                        trace!(
                            c"Pointer for range %d (spilled at %d) at safe point %d\n".as_ptr(),
                            TopLevelLiveRange::vreg(range),
                            spill_index,
                            safe_point
                        );
                        ReferenceMap::record_reference(
                            map,
                            &AllocatedOperand::cast_instruction_operand(&raw const spill_operand),
                        );
                    }
                    if !LiveRange::spilled(cur) {
                        if FlagValues::TRACE_TURBO_ALLOC.to_bool() {
                            print_f(
                                c"Pointer in register for range %d:%d (start at %d) at safe point %d\n".as_ptr(),
                                rt::va!(
                                    TopLevelLiveRange::vreg(range),
                                    LiveRange::relative_id(cur),
                                    LiveRange::start(cur).value(),
                                    safe_point
                                ),
                            );
                        }
                        let operand = LiveRange::get_assigned_operand(cur);
                        ReferenceMap::record_reference(
                            map,
                            &AllocatedOperand::cast_instruction_operand(&raw const operand),
                        );
                    }
                }
                it = it.add(1);
            }
        }
    }
}

impl LiveRangeConnector {
    pub unsafe fn construct(this: *mut Self, data: *mut RegisterAllocationData) { (*this).data = data; }

    pub unsafe fn can_eagerly_resolve_control_flow(this: *const Self, block: *const InstructionBlock) -> bool {
        if InstructionBlock::predecessor_count(block) != 1 {
            return false;
        }
        (*ZoneVector::<RpoNumber>::index_const(InstructionBlock::predecessors_const(block), 0))
            .is_next(InstructionBlock::rpo_number(block))
    }

    /// Phase 8: insert moves to connect ranges across basic blocks, when the
    /// control flow between them cannot be trivially resolved, such as joining
    /// branches. Also determines whether to spill at the definition or later, and
    /// adds spill moves to the gaps in the schedule.
    pub unsafe fn resolve_control_flow(this: *mut Self, local_zone: *mut Zone) {
        let live_in_sets = RegisterAllocationData::live_in_sets(Self::data(this));
        let range = InstructionSequence::instruction_blocks(Self::code(this));
        for at_1 in rt::each(
            ZoneVector::<*mut InstructionBlock>::begin_const(range),
            ZoneVector::<*mut InstructionBlock>::end_const(range),
        ) {
            let block = *at_1 as *const InstructionBlock;
            if Self::can_eagerly_resolve_control_flow(this, block) {
                continue;
            }
            let live = *ZoneVector::<*mut SparseBitVector>::index(
                live_in_sets,
                InstructionBlock::rpo_number(block).to_int() as usize,
            );
            let mut begin = SparseBitVector::begin(live);
            let end = SparseBitVector::end(live);
            while begin.ne(end) {
                'next: {
                    let vreg = begin.deref();
                    TickCounter::tick_and_maybe_enter_safepoint(RegisterAllocationData::tick_counter(Self::data(this)));
                    let live_range = *ZoneVector::<*mut TopLevelLiveRange>::index(
                        RegisterAllocationData::live_ranges_mut(Self::data(this)),
                        vreg as usize,
                    );
                    let cur_start =
                        LifetimePosition::gap_from_instruction_index(InstructionBlock::first_instruction_index(block));
                    let cur_range = TopLevelLiveRange::get_child_covers(live_range, cur_start);
                    if LiveRange::spilled(cur_range) {
                        break 'next;
                    }
                    let range_2 = InstructionBlock::predecessors_const(block);
                    for pred in rt::each(
                        ZoneVector::<RpoNumber>::begin_const(range_2),
                        ZoneVector::<RpoNumber>::end_const(range_2),
                    ) {
                        // Find ranges that may need to be connected.
                        let pred_block = InstructionSequence::instruction_block_at(Self::code(this), *pred)
                            as *const InstructionBlock;
                        let pred_end = LifetimePosition::instruction_from_instruction_index(
                            InstructionBlock::last_instruction_index(pred_block),
                        );
                        // We don't need to perform the O(log n) search if we already know it
                        // will be the same range.
                        if LiveRange::can_cover(cur_range, pred_end) {
                            continue;
                        }
                        let pred_range = TopLevelLiveRange::get_child_covers(live_range, pred_end);
                        // This search should always succeed because the `vreg` associated to
                        // this `live_range` must be live out in all predecessor blocks.
                        // Since the `cur_range` did not cover `pred_end` earlier, the found
                        // `pred_range` must be different.
                        let pred_op = LiveRange::get_assigned_operand(pred_range);
                        let cur_op = LiveRange::get_assigned_operand(cur_range);
                        if InstructionOperand::equals(&raw const pred_op, &raw const cur_op) {
                            continue;
                        }
                        if !InstructionOperand::is_any_register(&raw const pred_op)
                            && InstructionOperand::is_any_register(&raw const cur_op)
                        {
                            // We're doing a reload.
                            // We don't need to, if:
                            // 1) there's no register use in this block, and
                            // 2) the range ends before the block does, and
                            // 3) we don't have a successor, or the successor is spilled.
                            let block_start =
                                LifetimePosition::gap_from_instruction_index(InstructionBlock::code_start(block));
                            let block_end =
                                LifetimePosition::gap_from_instruction_index(InstructionBlock::code_end(block));
                            // Note that this is not the successor if we have control flow!
                            // However, in the following condition, we only refer to it if it
                            // begins in the current block, in which case we can safely declare it
                            // to be the successor.
                            let successor = LiveRange::next(cur_range) as *const LiveRange;
                            if LiveRange::end(cur_range).lt(block_end)
                                && (successor.is_null() || LiveRange::spilled(successor))
                            {
                                // verify point 1: no register use. We can go to the end of the
                                // range, since it's all within the block.

                                let mut uses_reg = false;
                                let mut use_pos_it = LiveRange::next_use_position(cur_range, block_start);
                                while use_pos_it != LiveRange::positions(cur_range).end() as *const *mut UsePosition {
                                    if InstructionOperand::is_any_register(UsePosition::operand(*use_pos_it)) {
                                        uses_reg = true;
                                        break;
                                    }
                                    use_pos_it = use_pos_it.add(1);
                                }
                                if !uses_reg {
                                    continue;
                                }
                            }
                        }
                        Self::resolve_control_flow_instruction_block(
                            this,
                            block,
                            &raw const cur_op,
                            pred_block,
                            &raw const pred_op,
                        );
                    }
                }
                SparseBitVectorIterator::inc(&raw mut begin);
            }
        }
        let live_ranges_size =
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this)));
        rt::object!(spill_placer = SpillPlacer::construct(Self::data(this), local_zone));
        let range_2 = RegisterAllocationData::live_ranges_mut(Self::data(this));
        for top in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range_2),
            ZoneVector::<*mut TopLevelLiveRange>::end(range_2),
        ) {
            // TODO(neis): crbug.com/831822
            let _cmp = cmp_eq_impl_usize_2(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this))),
            );
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == data()->live_ranges().size()");
            if LiveRange::is_empty(top as *const LiveRange) {
                continue;
            }
            if TopLevelLiveRange::has_spill_range(top) {
                SpillPlacer::add(spill_placer, top);
            }
        }
    }

    pub unsafe fn resolve_control_flow_instruction_block(
        this: *mut Self,
        block: *const InstructionBlock,
        cur_op: *const InstructionOperand,
        pred: *const InstructionBlock,
        pred_op: *const InstructionOperand,
    ) {
        let mut position = GapPosition::START;
        let gap_index: i32;
        if InstructionBlock::predecessor_count(block) == 1 {
            gap_index = InstructionBlock::first_instruction_index(block);
            position = GapPosition::START;
        } else {
            let last =
                InstructionSequence::instruction_at(Self::code(this), InstructionBlock::last_instruction_index(pred));
            // The connecting move might invalidate uses of the destination operand in
            // the deoptimization call. See crbug.com/v8/12218. Omitting the move is
            // safe since the deopt call exits the current code.
            if Instruction::is_deoptimize_call(last) {
                return;
            }
            // In every other case the last instruction should not participate in
            // register allocation, or it could interfere with the connecting move.
            gap_index = InstructionBlock::last_instruction_index(pred);
            position = GapPosition::END;
        }
        RegisterAllocationData::add_gap_move(Self::data(this), gap_index, position, pred_op, cur_op);
    }

    /// Phase 7: reconnect split ranges with moves, when the control flow
    /// between the ranges is trivial (no branches).
    pub unsafe fn connect_ranges(this: *mut Self, local_zone: *mut Zone) {
        rt::object!(delayed_insertion_map = ZoneMapInstructionOperand::construct(local_zone));
        let live_ranges_size =
            ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this)));
        let range = RegisterAllocationData::live_ranges_mut(Self::data(this));
        for top_range in rt::values(
            ZoneVector::<*mut TopLevelLiveRange>::begin(range),
            ZoneVector::<*mut TopLevelLiveRange>::end(range),
        ) {
            // TODO(neis): crbug.com/831822
            let _cmp = cmp_eq_impl_usize_2(
                live_ranges_size,
                ZoneVector::<*mut TopLevelLiveRange>::size(RegisterAllocationData::live_ranges_mut(Self::data(this))),
            );
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == data()->live_ranges().size()");
            let mut first_range = top_range as *mut LiveRange;
            let mut second_range = LiveRange::next(first_range);
            while !second_range.is_null() {
                'next: {
                    let pos = LiveRange::start(second_range);
                    // Add gap move if the two live ranges touch and there is no block
                    // boundary.
                    if LiveRange::spilled(second_range) {
                        break 'next;
                    }
                    if LiveRange::end(first_range).ne(pos) {
                        break 'next;
                    }
                    if RegisterAllocationData::is_block_boundary(Self::data(this), pos)
                        && !Self::can_eagerly_resolve_control_flow(this, get_instruction_block(Self::code(this), pos))
                    {
                        break 'next;
                    }
                    let prev_operand = LiveRange::get_assigned_operand(first_range);
                    let cur_operand = LiveRange::get_assigned_operand(second_range);
                    if InstructionOperand::equals(&raw const prev_operand, &raw const cur_operand) {
                        break 'next;
                    }
                    let mut delay_insertion = false;
                    let mut gap_pos = GapPosition::START;
                    let mut gap_index = pos.to_instruction_index();
                    if pos.is_gap_position() {
                        gap_pos = if pos.is_start() { GapPosition::START } else { GapPosition::END };
                    } else {
                        if pos.is_start() {
                            delay_insertion = true;
                        } else {
                            gap_index = gap_index.wrapping_add(1);
                        }
                        gap_pos = if delay_insertion { GapPosition::END } else { GapPosition::START };
                    }
                    let move_ = Instruction::get_or_create_parallel_move(
                        InstructionSequence::instruction_at(Self::code(this), gap_index),
                        gap_pos,
                        Self::code_zone(this),
                    );
                    if !delay_insertion {
                        ParallelMove::add_move(move_, &raw const prev_operand, &raw const cur_operand);
                    } else {
                        MapInstructionOperand::insert::<PairParallelMovePtrPairConst, (), ()>(
                            delayed_insertion_map as *mut MapInstructionOperand,
                            &mut make_pair::<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>(
                                make_pair::<*mut ParallelMove, InstructionOperand>(move_, prev_operand),
                                cur_operand,
                            ),
                        );
                    }
                }
                first_range = second_range;
                second_range = LiveRange::next(second_range);
            }
        }
        if MapInstructionOperand::empty(delayed_insertion_map as *const MapInstructionOperand) {
            return;
        }
        // Insert all the moves which should occur after the stored move.
        let mut to_insert = ZoneVector::<*mut MoveOperands>::new(local_zone);
        let mut to_eliminate = ZoneVector::<*mut MoveOperands>::new(local_zone);
        ZoneVector::<*mut MoveOperands>::reserve(&raw mut to_insert, 4);
        ZoneVector::<*mut MoveOperands>::reserve(&raw mut to_eliminate, 4);
        let mut moves = (*__map_iterator::<TreeIteratorInstructionOperand>::arrow(&MapInstructionOperand::begin(
            delayed_insertion_map as *mut MapInstructionOperand,
        )))
        .first
        .first;
        let mut it = MapInstructionOperand::begin(delayed_insertion_map as *mut MapInstructionOperand);
        loop {
            let done =
                map::eq::<
                    pair<*mut ParallelMove, InstructionOperand>,
                    InstructionOperand,
                    __tree_node<ValueTypeInstructionOperand, PairParallelMovePtrPairConst>,
                >(it, MapInstructionOperand::end(delayed_insertion_map as *mut MapInstructionOperand));
            if done || (*__map_iterator::<TreeIteratorInstructionOperand>::arrow(&raw const it)).first.first != moves {
                // Commit the MoveOperands for current ParallelMove.
                for move_ in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(&raw mut to_eliminate),
                    ZoneVector::<*mut MoveOperands>::end(&raw mut to_eliminate),
                ) {
                    MoveOperands::eliminate(move_);
                }
                for move_ in rt::values(
                    ZoneVector::<*mut MoveOperands>::begin(&raw mut to_insert),
                    ZoneVector::<*mut MoveOperands>::end(&raw mut to_insert),
                ) {
                    ZoneVector::<*mut MoveOperands>::push_back(
                        moves as *mut ZoneVector<*mut MoveOperands>,
                        &raw const move_,
                    );
                }
                if done {
                    break;
                }
                // Reset state.
                ZoneVector::<*mut MoveOperands>::clear(&raw mut to_eliminate);
                ZoneVector::<*mut MoveOperands>::clear(&raw mut to_insert);
                moves = (*__map_iterator::<TreeIteratorInstructionOperand>::arrow(&raw const it)).first.first;
            }
            // Gather all MoveOperands for a single ParallelMove.
            let move_ = Zone::make::<MoveOperands>(
                Self::code_zone(this),
                MoveOperands::new(
                    (*__map_iterator::<TreeIteratorInstructionOperand>::arrow(&raw const it)).first.second,
                    (*__map_iterator::<TreeIteratorInstructionOperand>::arrow(&raw const it)).second,
                ),
            );
            ParallelMove::prepare_insert_after(moves, move_, &raw mut to_eliminate);
            ZoneVector::<*mut MoveOperands>::push_back(&raw mut to_insert, &raw const move_);
            __map_iterator::<TreeIteratorInstructionOperand>::inc(&raw mut it);
        }
    }
}
