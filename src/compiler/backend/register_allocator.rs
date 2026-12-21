// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocator.cc, src/compiler/backend/register-allocator.h

use crate::include::v8_maybe::New;
use crate::lib::map;
use crate::lib::algorithm::{
    copy, copy_backward, find, find_if_ptr_ptr, find_if_use_position, iter_swap, lower_bound, lower_bound_with_comp,
    lower_bound_with_comp_2, max, min, none_of_ptr, remove_if_ptr, reverse, sort_with_comp_ptr, sort_with_comp_ptr_2,
    upper_bound, upper_bound_2,
};
use crate::lib::array::array;
use crate::lib::functional::{function_2, less};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::iterator::{distance, ne, prev};
use crate::lib::map::MapInstructionOperand;
use crate::lib::optional::{OptionalMoveBaseUseInterval, optional};
use crate::lib::ostream::{ostream, print_i8, print_str, shl_3};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::tree::{
    TreeNodeChooseOneOfTwoPredecessorStatesDummy, TreeNodeComputeStateFromManyPredecessorsVote,
    TreeNodeI32TopLevelLiveRange, __tree_const_iterator, __tree_iterator,
};
use crate::lib::utility::{get, make_pair, make_pair_3, pair, swap_mut};
use crate::opaque::__value_type;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_14, BIT_FIELD_SHIFT_22, BIT_FIELD_SHIFT_23,
    BIT_FIELD_SHIFT_25, BIT_FIELD_SHIFT_26, BIT_FIELD_SHIFT_27, BIT_FIELD_SHIFT_28, BIT_FIELD_SHIFT_5,
    BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_8, BitField, FlagsModeField,
};
use crate::src::base::logging::{check, check_eq, check_ge, unreachable, v8_fatal};
use crate::src::base::small_map::{SmallMapChooseOneOfTwoPredecessorStatesDummy, SmallMapI32TopLevelLiveRange};
use crate::src::base::vector::{Vector, vector_of, vector_of_with_size, vector_of_zone_vector};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, is_floating_point, is_simd128};
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::x64::register_x64::{
    FP_ALIASING, RETURN_REGISTER0, YMMRegister, register_name, register_name_xmm_register, register_name_ymm_register,
};
use crate::src::common::globals::{AliasingKind, MAX_INT};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, ExtendedPolicy, GapPosition, Instruction, InstructionBlock, InstructionOperand,
    InstructionOperandKind, InstructionSequence, LocationKind, LocationOperand, MoveOperands, ParallelMove,
    PhiInstruction, ReferenceMap, RpoNumber, UnallocatedOperand, print_instruction_operand,
};
use crate::src::compiler::backend::instruction_codes::FlagsMode;
use crate::src::compiler::backend::register_allocation::{
    RegisterKind, byte_width_for_stack_slot, get_allocatable_register_codes, get_allocatable_register_count,
    get_register_count, register_kind_for,
};
use crate::src::compiler::backend::spill_placer::SpillPlacer;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::operator::OpShl;
use crate::src::copies::base::iterator::reversed_instruction_blocks;
use crate::src::copies::base::logging::{cmp_gt_impl, cmp_lt_impl};
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::copies::lib::algorithm::remove_if_inactive_live_range;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::sparse_bit_vector::SparseBitVector;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    DelayedInsertionMap, InstructionBlocks, NewWithKind, RangeRegisterSmallMap, SmallZoneMap,
    SmallZoneMapTopLevelLiveRange, SmallZoneVector, ZoneMap, ZoneVector,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::eq;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::tie_with_2_args;
#[cfg(feature = "dchecks")]
use crate::{src::codegen::machine_type::can_be_tagged_or_compressed_pointer};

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LifetimePosition {
    pub value: i32,
}
const _: () = assert!(
    LifetimePosition::HALF_STEP > 0 && (LifetimePosition::HALF_STEP & (LifetimePosition::HALF_STEP - 1)) == 0,
    "Code relies on kStep and kHalfStep being a power of two"
);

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
            swap_mut(pos1.p(), pos2.p());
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
    // DCHECK(is_valid());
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
    // DCHECK(is_valid());
    pub unsafe fn start(self) -> Self { Self::with_value(self.value & !(Self::HALF_STEP - 1)) }

    /// Returns the lifetime position for the current gap START.
    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn full_start(self) -> Self { Self::with_value(self.value & !(Self::STEP - 1)) }

    /// Returns the lifetime position for the current END.
    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn end(self) -> Self { Self::with_value(self.start().value.wrapping_add(Self::HALF_STEP / 2)) }

    /// Returns the lifetime position for the beginning of the next START.
    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn next_start(self) -> Self { Self::with_value(self.start().value.wrapping_add(Self::HALF_STEP)) }

    /// Returns the lifetime position for the beginning of the next gap START.
    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn next_full_start(self) -> Self { Self::with_value(self.full_start().value.wrapping_add(Self::STEP)) }

    /// Returns the lifetime position for the beginning of the previous START.
    #[inline]
    // DCHECK(is_valid());
    // DCHECK_LE(HALF_STEP, value);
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

rt::forward!(LifetimePosition as New: new() -> Self = Self::new);

#[inline]
pub unsafe fn print_lifetime_position(os: Ptr<ostream>, pos: LifetimePosition) -> Ptr<ostream> {
    print_i8(os, b'@' as i8).shl_i32(pos.to_instruction_index());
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

rt::forward!(Ptr<ostream> as OpShl<LifetimePosition>: op_shl(os: Self, pos: LifetimePosition) -> Self = print_lifetime_position);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocationData {
    pub allocation_zone: Ptr<Zone>,
    pub frame: Ptr<Frame>,
    pub code: Ptr<InstructionSequence>,
    pub debug_name: Ptr<i8>,
    pub config: Ptr<RegisterConfiguration>,
    pub phi_map: ZoneMap<i32, Ptr<PhiMapValue>>,
    pub live_in_sets: ZoneVector<Ptr<SparseBitVector>>,
    pub live_out_sets: ZoneVector<Ptr<SparseBitVector>>,
    pub live_ranges: ZoneVector<Ptr<TopLevelLiveRange>>,
    pub fixed_live_ranges: ZoneVector<Ptr<TopLevelLiveRange>>,
    pub fixed_float_live_ranges: ZoneVector<Ptr<TopLevelLiveRange>>,
    pub fixed_double_live_ranges: ZoneVector<Ptr<TopLevelLiveRange>>,
    pub fixed_simd128_live_ranges: ZoneVector<Ptr<TopLevelLiveRange>>,
    pub delayed_references: ZoneVector<DelayedReference>,
    pub assigned_registers: Ptr<BitVector>,
    pub assigned_double_registers: Ptr<BitVector>,
    pub fixed_register_use: Ptr<BitVector>,
    pub fixed_fp_register_use: Ptr<BitVector>,
    pub fixed_simd128_register_use: Ptr<BitVector>,
    pub preassigned_slot_ranges: ZoneVector<pair<Ptr<TopLevelLiveRange>, i32>>,
    pub spill_state: ZoneVector<ZoneVector<Ptr<LiveRange>>>,
    pub tick_counter: Ptr<TickCounter>,
    pub slot_for_const_range: ZoneMap<Ptr<TopLevelLiveRange>, Ptr<AllocatedOperand>, less<Ptr<TopLevelLiveRange>>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiMapValue {
    pub phi: Ptr<PhiInstruction>,
    pub block: Ptr<InstructionBlock>,
    pub incoming_operands: ZoneVector<Ptr<InstructionOperand>>,
    pub assigned_register: i32,
}

impl PhiMapValue {
    #[inline]
    pub unsafe fn phi(&self) -> Ptr<PhiInstruction> { self.phi }

    #[inline]
    pub unsafe fn block(&self) -> Ptr<InstructionBlock> { self.block }

    /// For hinting.
    #[inline]
    pub unsafe fn assigned_register(&self) -> i32 { self.assigned_register }

    #[inline]
    pub unsafe fn set_assigned_register(&self, register_code: i32) {
        rt::dcheck!(self.assigned_register == UNASSIGNED_REGISTER);
        self.m().assigned_register = register_code;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DelayedReference {
    pub map: Ptr<ReferenceMap>,
    pub operand: Ptr<InstructionOperand>,
}

impl RegisterAllocationData {
    pub const NUMBER_OF_FIXED_RANGES_PER_REGISTER: i32 = 2;

    #[inline]
    pub unsafe fn live_ranges(&self) -> Ptr<ZoneVector<Ptr<TopLevelLiveRange>>> { self.live_ranges.p() }

    #[inline]
    pub unsafe fn live_ranges_mut(&self) -> Ptr<ZoneVector<Ptr<TopLevelLiveRange>>> { self.live_ranges.p() }

    #[inline]
    pub unsafe fn fixed_live_ranges(&self) -> Ptr<ZoneVector<Ptr<TopLevelLiveRange>>> { self.fixed_live_ranges.p() }

    #[inline]
    pub unsafe fn fixed_live_ranges_mut(&self) -> Ptr<ZoneVector<Ptr<TopLevelLiveRange>>> { self.fixed_live_ranges.p() }

    #[inline]
    pub unsafe fn fixed_float_live_ranges(&self) -> Ptr<ZoneVector<Ptr<TopLevelLiveRange>>> {
        self.fixed_float_live_ranges.p()
    }

    #[inline]
    pub unsafe fn fixed_double_live_ranges_mut(&self) -> Ptr<ZoneVector<Ptr<TopLevelLiveRange>>> {
        self.fixed_double_live_ranges.p()
    }

    #[inline]
    pub unsafe fn fixed_double_live_ranges(&self) -> Ptr<ZoneVector<Ptr<TopLevelLiveRange>>> {
        self.fixed_double_live_ranges.p()
    }

    #[inline]
    pub unsafe fn fixed_simd128_live_ranges(&self) -> Ptr<ZoneVector<Ptr<TopLevelLiveRange>>> {
        self.fixed_simd128_live_ranges.p()
    }

    #[inline]
    pub unsafe fn live_in_sets(&self) -> Ptr<ZoneVector<Ptr<SparseBitVector>>> { self.live_in_sets.p() }

    #[inline]
    pub unsafe fn live_out_sets(&self) -> Ptr<ZoneVector<Ptr<SparseBitVector>>> { self.live_out_sets.p() }

    #[inline]
    pub unsafe fn delayed_references(&self) -> Ptr<ZoneVector<DelayedReference>> { self.delayed_references.p() }

    #[inline]
    pub unsafe fn code(&self) -> Ptr<InstructionSequence> { self.code }

    /// This zone is for data structures only needed during register allocation
    /// phases.
    #[inline]
    pub unsafe fn allocation_zone(&self) -> Ptr<Zone> { self.allocation_zone }

    /// This zone is for InstructionOperands and moves that live beyond register
    /// allocation.
    #[inline]
    pub unsafe fn code_zone(&self) -> Ptr<Zone> { self.code().zone() }

    #[inline]
    pub unsafe fn frame(&self) -> Ptr<Frame> { self.frame }

    #[inline]
    pub unsafe fn debug_name(&self) -> Ptr<i8> { self.debug_name }

    #[inline]
    pub unsafe fn config(&self) -> Ptr<RegisterConfiguration> { self.config }

    #[inline]
    pub unsafe fn preassigned_slot_ranges(&self) -> Ptr<ZoneVector<pair<Ptr<TopLevelLiveRange>, i32>>> {
        self.preassigned_slot_ranges.p()
    }

    #[inline]
    pub unsafe fn get_spill_state(&self, block: RpoNumber) -> Ptr<ZoneVector<Ptr<LiveRange>>> {
        let result = self.spill_state.index_mut(block.to_size());
        result
    }

    #[inline]
    pub unsafe fn reset_spill_state(&self) {
        for state in rt::each(self.spill_state.begin_mut(), self.spill_state.end_mut()) {
            state.clear();
        }
    }

    #[inline]
    pub unsafe fn tick_counter(&self) -> Ptr<TickCounter> { self.tick_counter }

    #[inline]
    pub unsafe fn slot_for_const_range(
        &self,
    ) -> Ptr<ZoneMap<Ptr<TopLevelLiveRange>, Ptr<AllocatedOperand>, less<Ptr<TopLevelLiveRange>>>> {
        self.slot_for_const_range.p()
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
    // DCHECK_LT(start, end);
    pub unsafe fn new(start: LifetimePosition, end: LifetimePosition) -> Self { Self { start, end } }

    #[inline]
    pub unsafe fn start(self) -> LifetimePosition { self.start }

    #[inline]
    pub unsafe fn set_start(&self, start: LifetimePosition) {
        rt::dcheck!(start.lt(self.end));
        self.m().start = start;
    }

    #[inline]
    pub unsafe fn end(self) -> LifetimePosition { self.end }

    #[inline]
    pub unsafe fn set_end(&self, end: LifetimePosition) {
        rt::dcheck!(self.start.lt(end));
        self.m().end = end;
    }

    /// Split this interval at the given position without effecting the
    /// live range that owns it. The interval must contain the position.
    #[inline]
    pub unsafe fn split_at(&self, pos: LifetimePosition) -> Self {
        rt::dcheck!(self.contains(pos) && pos.ne(self.start()));
        let after = Self::new(pos, self.end);
        self.m().end = pos;
        after
    }

    /// If this interval intersects with other return smallest position
    /// that belongs to both of them.
    #[inline]
    pub unsafe fn intersect(&self, other: Ptr<Self>) -> LifetimePosition {
        let intersection_start = *max(self.start.p(), other.start.p());
        let intersection_end = *min(self.end.p(), other.end.p());
        if intersection_start.lt(intersection_end) {
            return intersection_start;
        }
        LifetimePosition::invalid()
    }

    #[inline]
    pub unsafe fn contains(&self, point: LifetimePosition) -> bool { self.start.le(point) && point.lt(self.end) }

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
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        eq(
            Ptr::to(&mut tie_with_2_args(self.start.p(), self.end.p())),
            Ptr::to(&mut tie_with_2_args(other.start.p(), other.end.p())),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.start.lt(other.start) }

    #[inline]
    pub unsafe fn pretty_print(&self, os: Ptr<ostream>) {
        print_i8(
            print_lifetime_position(
                print_str(print_lifetime_position(print_i8(os, b'[' as i8), self.start()), c", ".p()),
                self.end(),
            ),
            b')' as i8,
        );
    }
}

rt::forward!(UseInterval as NewWithKind<LifetimePosition, LifetimePosition>: new(start: LifetimePosition, end: LifetimePosition) -> Self = Self::new);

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
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::RequiresSlot as u8 {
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
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Unresolved as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Representation of a use position.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsePosition {
    pub operand: Ptr<InstructionOperand>,
    pub hint: Ptr<rt::c_void>,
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
    pub unsafe fn call(self, left: Ptr<UsePosition>, right: Ptr<UsePosition>) -> bool { left.pos().lt(right.pos()) }
}

impl UsePosition {
    #[inline]
    pub unsafe fn operand(&self) -> Ptr<InstructionOperand> { self.operand }

    #[inline]
    pub unsafe fn has_operand(&self) -> bool { !self.operand.is_null() }

    #[inline]
    pub unsafe fn register_is_beneficial(&self) -> bool {
        <BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn spill_detrimental(&self) -> bool {
        <BitField<bool, 12, 1>>::decode::<{ <BitField<bool, 12, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn type_(&self) -> UsePositionType { <BitField<UsePositionType, 0, 2>>::decode(self.flags) }

    #[inline]
    pub unsafe fn set_register_beneficial(&self, type_: UsePositionType) {
        rt::dcheck!(!matches!(type_, UsePositionType::RequiresSlot));
        // DCHECK_EQ(UNASSIGNED_REGISTER, AssignedRegisterField::decode(flags));
        self.m().flags = <BitField<UsePositionType, 0, 2>>::update::<
            { <BitField<UsePositionType, 0, 2>>::MASK_USE_POSITION_TYPE },
            0,
            0,
        >(
            <BitField<bool, 5, 1>>::update::<{ <BitField<bool, 5, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_5 }>(
                self.flags, true,
            ),
            type_,
        );
    }

    #[inline]
    pub unsafe fn pos(&self) -> LifetimePosition { self.pos }

    /// For hinting only.
    #[inline]
    pub unsafe fn set_assigned_register(&self, register_code: i32) {
        self.m().flags = <BitField<i32, 6, 6>>::update::<
            { <BitField<i32, 6, 6>>::MASK_I32 },
            { <BitField<i32, 6, 6>>::MAX },
            { BIT_FIELD_SHIFT_6 },
        >(self.flags, register_code);
    }

    #[inline]
    pub unsafe fn set_spill_detrimental(&self) {
        self.m().flags =
            <BitField<bool, 12, 1>>::update::<{ <BitField<bool, 12, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_12 }>(
                self.flags, true,
            );
    }

    #[inline]
    pub unsafe fn hint_type(&self) -> UsePositionHintType { <BitField<UsePositionHintType, 2, 3>>::decode(self.flags) }
}

impl GrowthDirection {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::FrontOrBack as u32 {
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
    pub storage_begin: Ptr<T>,
    pub data_begin: Ptr<T>,
    pub data_end: Ptr<T>,
    pub storage_end: Ptr<T>,
}

pub type UseIntervalVector = DoubleEndedSplitVector<UseInterval>;

pub type UsePositionVector = DoubleEndedSplitVector<Ptr<UsePosition>>;

impl<T: Copy> DoubleEndedSplitVector<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { storage_begin: Ptr::null(), data_begin: Ptr::null(), data_end: Ptr::null(), storage_end: Ptr::null() }
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { rt::ptr_diff(self.data_end, self.data_begin) as usize }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { rt::ptr_diff(self.storage_end, self.storage_begin) as usize }

    #[inline]
    pub unsafe fn begin_mut(&self) -> Ptr<T> { self.data_begin }

    #[inline]
    pub unsafe fn end_mut(&self) -> Ptr<T> { self.data_end }

    #[inline]
    // DCHECK(!empty());
    pub unsafe fn front_mut(&self) -> Ptr<T> { self.begin_mut() }

    #[inline]
    // DCHECK(!empty());
    pub unsafe fn back(&self) -> Ptr<T> { prev(self.end_mut()) }

    #[inline]
    pub unsafe fn push_front(&self, zone: Ptr<Zone>, value: Ptr<T>) {
        if self.space_at_front() == 0 {
            self.grow_and_push_front(zone, value);
            return;
        }
        self.push_front_unchecked(value);
    }

    #[inline]
    pub unsafe fn pop_front(&self) {
        // DCHECK(!empty());
        self.m().data_begin = self.data_begin.add(1);
    }

    /// This can be configured to arrange the data in the middle of the backing
    /// store (`FrontOrBack`, default), or at the end of the backing store, if
    /// subsequent inserts are mostly at the front (`Front`).
    #[inline]
    pub unsafe fn insert<const DIRECTION: u32>(&self, zone: Ptr<Zone>, position: Ptr<T>, value: Ptr<T>) -> Ptr<T>
    where
        Self: EnsureOneMoreCapacityAt<DIRECTION>,
    {
        // DCHECK_LE(begin(), position);
        // DCHECK_LE(position, end());
        let insert_index = rt::ptr_diff(position, self.data_begin) as usize;
        <Self as EnsureOneMoreCapacityAt<DIRECTION>>::ensure_one_more_capacity_at(self, zone);
        // Make space for the insertion.
        // Copy towards the end with more remaining space, such that over time
        // the data is roughly centered, which is beneficial in case of splitting.
        if DIRECTION == GrowthDirection::Front as u32 || self.space_at_front() >= self.space_at_back() {
            // Copy to the left.
            // DCHECK_GT(space_at_front(), 0);
            let copy_src_begin = self.data_begin;
            let copy_src_end = self.data_begin.add(insert_index);
            self.m().data_begin = self.data_begin.sub(1);
            copy::<_, _, T>(copy_src_begin, copy_src_end, self.data_begin);
        } else {
            // Copy to the right.
            // DCHECK_GT(space_at_back(), 0);
            let copy_src_begin = self.data_begin.add(insert_index);
            let copy_src_end = self.data_end;
            self.m().data_end = self.data_end.add(1);
            copy_backward(copy_src_begin, copy_src_end, self.data_end);
        }
        let insert_position = self.data_begin.add(insert_index);
        *insert_position.m() = *value;
        // DCHECK_LE(begin(), insert_position);
        // DCHECK_LT(insert_position, end());
        // DCHECK_EQ(size(), old_size + 1);
        insert_position
    }

    /// Returns a split-off vector from `split_begin` to `end()`.
    /// Afterwards, `this` ends just before `split_begin`.
    /// This does not allocate; it instead splits the backing store in two halves.
    #[inline]
    pub unsafe fn split_at(&self, split_begin_const: Ptr<T>) -> Self {
        let split_begin = split_begin_const;
        // DCHECK_LE(data_begin, split_begin);
        // DCHECK_LE(split_begin, data_end);
        // NOTE: The splitted allocation might no longer fulfill alignment
        // requirements by the Zone allocator, so do not delete it!
        let mut split_off = Self::new();
        split_off.storage_begin = split_begin;
        split_off.data_begin = split_begin;
        split_off.data_end = self.data_end;
        split_off.storage_end = self.storage_end;
        self.m().data_end = split_begin;
        self.m().storage_end = split_begin;
        // DCHECK_EQ(size() + split_off.size(), old_size);
        split_off
    }

    /// Appends the elements from `other` after the end of `this`.
    /// In particular if `other` is directly adjacent to `this`, it does not
    /// allocate or copy.
    #[inline]
    pub unsafe fn append(&self, zone: Ptr<Zone>, other: Self) {
        if self.data_end == other.data_begin {
            // The `other`s elements are directly adjacent to ours, so just extend
            // our storage to encompass them.
            // This could happen if `other` comes from an earlier `this->split_at()`.
            // For the usage here in the register allocator, this is always the case.
            // DCHECK_EQ(other.storage_begin, other.data_begin);
            // DCHECK_EQ(data_end, storage_end);
            self.m().data_end = other.data_end;
            self.m().storage_end = other.storage_end;
            return;
        }
        // General case: Copy into newly allocated vector.
        // TODO(dlehmann): One could check if `this` or `other` has enough capacity
        // such that one can avoid the allocation, but currently we never reach
        // this path anyway.
        let mut result = Self::new();
        let merged_size = self.size().wrapping_add(other.size());
        result.grow_at::<{ GrowthDirection::Front as u32 }>(zone, merged_size);
        result.data_begin = result.data_begin.offset((merged_size as isize).wrapping_neg());
        copy::<_, _, T>(self.begin_mut(), self.end_mut(), result.data_begin);
        copy::<_, _, T>(other.begin_mut(), other.end_mut(), result.data_begin.add(self.size()));
        // DCHECK_EQ(result.data_begin + merged_size, result.data_end);
        *self.m() = result;
        // DCHECK_EQ(size(), merged_size);
    }

    #[inline]
    pub unsafe fn space_at_front(&self) -> usize { rt::ptr_diff(self.data_begin, self.storage_begin) as usize }

    #[inline]
    pub unsafe fn space_at_back(&self) -> usize { rt::ptr_diff(self.storage_end, self.data_end) as usize }

    #[inline(always)]
    pub unsafe fn push_front_unchecked(&self, value: Ptr<T>) {
        self.m().data_begin = self.data_begin.sub(1);
        *self.data_begin.m() = *value;
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_front(&self, zone: Ptr<Zone>, value: Ptr<T>) {
        self.grow_at::<{ GrowthDirection::Front as u32 }>(zone, self.capacity().wrapping_mul(2));
        self.push_front_unchecked(value);
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity_at(&self, zone: Ptr<Zone>) {
        if self.space_at_front() > 0 {
            return;
        }
        self.grow_at::<{ GrowthDirection::Front as u32 }>(zone, self.capacity().wrapping_mul(2));
        // DCHECK_GT(space_at_front(), 0);
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity_at_front_or_back(&self, zone: Ptr<Zone>) {
        if self.space_at_front() > 0 || self.space_at_back() > 0 {
            return;
        }
        self.grow_at::<{ GrowthDirection::FrontOrBack as u32 }>(zone, self.capacity().wrapping_mul(2));
        // DCHECK(space_at_front() > 0 || space_at_back() > 0);
    }

    #[inline(never)]
    pub unsafe fn grow_at<const DIRECTION: u32>(&self, zone: Ptr<Zone>, new_minimum_capacity: usize) {
        let old = *self;
        let new_capacity = MIN_CAPACITY.max(new_minimum_capacity);
        self.m().storage_begin = zone.allocate_array::<T>(new_capacity);
        self.m().storage_end = self.storage_begin.add(new_capacity);
        let remaining_capacity = new_capacity.wrapping_sub(old.size());
        let remaining_capacity_front: usize =
            if DIRECTION == GrowthDirection::Front as u32 { remaining_capacity } else { remaining_capacity / 2 };
        self.m().data_begin = self.storage_begin.add(remaining_capacity_front);
        self.m().data_end = self.data_begin.add(old.size());
        copy::<_, _, T>(old.begin_mut(), old.end_mut(), self.data_begin);
        // DCHECK_EQ(size(), old.size());
    }
}

impl UseIntervalVector {
    /// Takes {elements} as its storage, which is full then.
    #[inline]
    pub unsafe fn with_elements(elements: Vector<UseInterval>) -> Self {
        Self {
            storage_begin: elements.begin(),
            data_begin: elements.begin(),
            data_end: elements.end(),
            storage_end: elements.end(),
        }
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size() == 0 }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<UseInterval> { self.data_begin }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<UseInterval> { self.data_begin }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<UseInterval> { self.data_end }

    #[inline]
    // DCHECK(!empty());
    pub unsafe fn front(&self) -> Ptr<UseInterval> { self.begin() }
}

impl UsePositionVector {
    #[inline]
    pub unsafe fn data_mut(&self) -> Ptr<Ptr<UsePosition>> { self.data_begin }
}

pub const MIN_CAPACITY: usize = 2;

pub trait EnsureOneMoreCapacityAt<const DIRECTION: u32>: Sized {
    unsafe fn ensure_one_more_capacity_at(&self, zone: Ptr<Zone>);
}

impl<T: Copy> EnsureOneMoreCapacityAt<{ GrowthDirection::Front as u32 }> for DoubleEndedSplitVector<T> {
    #[inline(always)]
    unsafe fn ensure_one_more_capacity_at(&self, zone: Ptr<Zone>) {
        DoubleEndedSplitVector::<T>::ensure_one_more_capacity_at(self, zone)
    }
}

impl<T: Copy> EnsureOneMoreCapacityAt<{ GrowthDirection::FrontOrBack as u32 }> for DoubleEndedSplitVector<T> {
    #[inline(always)]
    unsafe fn ensure_one_more_capacity_at(&self, zone: Ptr<Zone>) {
        DoubleEndedSplitVector::<T>::ensure_one_more_capacity_at_front_or_back(self, zone)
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
    pub intervals: UseIntervalVector,
    /// This is a view into the `positions` owned by the `TopLevelLiveRange`.
    /// This allows cheap splitting and merging of `LiveRange`s.
    pub positions_span: Vector<Ptr<UsePosition>>,
    pub top_level: Ptr<TopLevelLiveRange>,
    /// TODO(dlehmann): Remove linked list fully and instead use only the
    /// `TopLevelLiveRange::children` vector. This requires API changes to
    /// `split_at` and `attach_to_next`, as they need access to a vector iterator.
    pub next: Ptr<LiveRange>,
    /// The next in a list of `UnhandledLiveRanges`.
    pub next_unhandled: Ptr<LiveRange>,
    /// This is used as a cache in `first_search_interval_for_position`.
    pub current_interval: Ptr<UseInterval>,
    /// This is used as a cache in `register_from_first_hint` during register
    /// allocation.
    pub current_hint_position_index: usize,
    /// Just a cache for `Start()` and `End()` that improves locality
    /// (i.e., one less pointer indirection).
    pub start: LifetimePosition,
    pub end: LifetimePosition,
}
// RepresentationField starts at bit 0 (Byte 0) and AssignedRegisterField
// starts at bit 8 (Byte 1). This allows zero-shift hardware byte-loads
// for representation and assigned register lookups.
const _: () = assert!(BIT_FIELD_SHIFT_0 == 0);
const _: () = assert!(BIT_FIELD_SHIFT_8 == 8);

impl LiveRange {
    #[inline]
    pub unsafe fn intervals(&self) -> Ptr<UseIntervalVector> { self.intervals.p() }

    #[inline]
    pub unsafe fn positions(&self) -> Vector<Ptr<UsePosition>> { self.positions_span }

    #[inline]
    pub unsafe fn top_level_mut(&self) -> Ptr<TopLevelLiveRange> { self.top_level }

    #[inline]
    pub unsafe fn top_level(&self) -> Ptr<TopLevelLiveRange> { self.top_level }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Self> { self.next }

    #[inline]
    pub unsafe fn relative_id(&self) -> i32 { self.relative_id }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.intervals.empty() }

    #[inline]
    pub unsafe fn representation(&self) -> MachineRepresentation {
        <BitField<MachineRepresentation, 0, 5>>::decode(self.bits)
    }

    #[inline]
    pub unsafe fn assigned_register(&self) -> i32 {
        <BitField<i32, 8, 6>>::decode::<{ <BitField<i32, 8, 6>>::MASK_I32 }, { BIT_FIELD_SHIFT_8 }>(self.bits)
    }

    #[inline]
    pub unsafe fn has_register_assigned(&self) -> bool { self.assigned_register() != UNASSIGNED_REGISTER }

    #[inline]
    pub unsafe fn should_recombine(&self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(self.bits)
    }

    #[inline]
    pub unsafe fn set_recombine(&self) {
        self.m().bits = <BitField<bool, 6, 1>>::update::<{ <BitField<bool, 6, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_6 }>(
            self.bits, true,
        );
    }

    #[inline]
    pub unsafe fn set_controlflow_hint(&self, reg: i32) {
        self.m().bits = <BitField<u8, 14, 6>>::update::<
            { <BitField<u8, 14, 6>>::MASK_U8 },
            { <BitField<u8, 14, 6>>::MAX },
            { BIT_FIELD_SHIFT_14 },
        >(self.bits, reg as u8);
    }

    #[inline]
    pub unsafe fn controlflow_hint(&self) -> i32 {
        <BitField<u8, 14, 6>>::decode::<{ <BitField<u8, 14, 6>>::MASK_U8 }, { BIT_FIELD_SHIFT_14 }>(self.bits) as i32
    }

    #[inline]
    pub unsafe fn register_from_control_flow(&self, reg: Ptr<i32>) -> bool {
        let hint = self.controlflow_hint();
        if hint != UNASSIGNED_REGISTER {
            *reg.m() = hint;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn spilled(&self) -> bool {
        <BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(self.bits)
    }

    #[inline]
    // DCHECK(!is_empty());
    // DCHECK_EQ(start, intervals.front().start());
    pub unsafe fn start(&self) -> LifetimePosition { self.start }

    #[inline]
    // DCHECK(!is_empty());
    // DCHECK_EQ(end, intervals.back().end());
    pub unsafe fn end(&self) -> LifetimePosition { self.end }

    #[inline]
    pub unsafe fn set_spilled(&self, value: bool) {
        self.m().bits = <BitField<bool, 5, 1>>::update::<{ <BitField<bool, 5, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_5 }>(
            self.bits, value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeOrdering {
    pub _empty: u8,
}

impl LiveRangeOrdering {
    #[inline]
    pub unsafe fn call(self, left: Ptr<LiveRange>, right: Ptr<LiveRange>) -> bool { left.start().lt(right.start()) }
}

/// Bundle live ranges that are connected by phis and do not overlap. This tries
/// to restore some pre-SSA information and is used as a hint to allocate the
/// same spill slot or reuse the same register for connected live ranges.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeBundle {
    /// A flat set, sorted by `LiveRangeOrdering`.
    pub ranges: ZoneVector<Ptr<TopLevelLiveRange>>,
    /// A flat set, sorted by their `start()` position.
    pub intervals: ZoneVector<UseInterval>,
    pub id: i32,
    pub reg: i32,
}

impl LiveRangeBundle {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, id: i32) -> Self {
        Self { ranges: ZoneVector::new(zone), intervals: ZoneVector::new(zone), id, reg: UNASSIGNED_REGISTER }
    }

    #[inline]
    pub unsafe fn id(&self) -> i32 { self.id }

    #[inline]
    pub unsafe fn reg(&self) -> i32 { self.reg }

    #[inline]
    pub unsafe fn set_reg(&self, reg: i32) {
        rt::dcheck!(self.reg == UNASSIGNED_REGISTER);
        self.m().reg = reg;
    }
}

/// Register allocation splits LiveRanges so it can make more fine-grained
/// allocation and spilling decisions. The LiveRanges that belong to the same
/// virtual register form a linked-list, and the head of this list is a
/// TopLevelLiveRange.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopLevelLiveRange {
    pub base: LiveRange,
    pub vreg: i32,
    pub last_child_id: i32,
    pub spill_start_index: i32,
    /// Correct value determined by spill_type()
    pub spill_operand: Ptr<InstructionOperand>,
    pub spill_move_insertion_locations: Ptr<SpillMoveInsertionList>,
    pub bundle: Ptr<LiveRangeBundle>,
    pub positions: UsePositionVector,
    /// This is a cache for the binary search in `get_child_covers`.
    /// The `LiveRange`s are sorted by their `Start()` position.
    pub children: ZoneVector<Ptr<LiveRange>>,
}

impl TopLevelLiveRange {
    #[inline(always)]
    pub unsafe fn spill_range(&self) -> Ptr<Ptr<SpillRange>> {
        Ptr::new(&raw const self.spill_operand as *mut Ptr<SpillRange>)
    }
}

rt::derives!(TopLevelLiveRange, base: LiveRange);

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
    pub unsafe fn spill_start_index(&self) -> i32 { self.spill_start_index }

    #[inline]
    pub unsafe fn is_fixed(&self) -> bool { self.vreg < 0 }

    #[inline]
    pub unsafe fn is_deferred_fixed(&self) -> bool {
        <BitField<bool, 26, 1>>::decode::<{ <BitField<bool, 26, 1>>::MASK_BOOL }>(self.bits)
    }

    #[inline]
    pub unsafe fn set_deferred_fixed(&self) {
        self.m().bits =
            <BitField<bool, 26, 1>>::update::<{ <BitField<bool, 26, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_26 }>(
                self.bits, true,
            );
    }

    #[inline]
    pub unsafe fn is_phi(&self) -> bool {
        <BitField<bool, 22, 1>>::decode::<{ <BitField<bool, 22, 1>>::MASK_BOOL }>(self.bits)
    }

    #[inline]
    pub unsafe fn set_is_phi(&self, value: bool) {
        self.m().bits =
            <BitField<bool, 22, 1>>::update::<{ <BitField<bool, 22, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_22 }>(
                self.bits, value,
            );
    }

    #[inline]
    pub unsafe fn is_loop_phi(&self) -> bool {
        <BitField<bool, 23, 1>>::decode::<{ <BitField<bool, 23, 1>>::MASK_BOOL }>(self.bits)
    }

    #[inline]
    pub unsafe fn set_is_loop_phi(&self, value: bool) {
        rt::dcheck!(!value || self.is_phi());
        self.m().bits =
            <BitField<bool, 23, 1>>::update::<{ <BitField<bool, 23, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_23 }>(
                self.bits, value,
            );
    }

    #[inline]
    pub unsafe fn spill_at_loop_header_not_beneficial(&self) -> bool {
        <BitField<bool, 27, 1>>::decode::<{ <BitField<bool, 27, 1>>::MASK_BOOL }>(self.bits)
    }

    #[inline]
    pub unsafe fn set_spilling_at_loop_header_not_beneficial(&self) {
        self.m().bits =
            <BitField<bool, 27, 1>>::update::<{ <BitField<bool, 27, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_27 }>(
                self.bits, true,
            );
    }
}

impl SlotUseKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::GeneralSlotUse as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl TopLevelLiveRange {
    #[inline]
    pub unsafe fn has_slot_use(&self) -> bool { self.slot_use_kind() as i32 > SlotUseKind::NoSlotUse as i32 }

    #[inline]
    pub unsafe fn has_non_deferred_slot_use(&self) -> bool {
        matches!(self.slot_use_kind(), SlotUseKind::GeneralSlotUse)
    }

    #[inline]
    pub unsafe fn register_slot_use(&self, value: SlotUseKind) {
        self.m().bits = <BitField<SlotUseKind, 20, 2>>::update::<
            { <BitField<SlotUseKind, 20, 2>>::MASK_SLOT_USE_KIND },
            0,
            0,
        >(self.bits, *max(Ptr::to(&mut self.slot_use_kind()), value.p()));
    }
}

impl SpillType {
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::SpillRange as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl TopLevelLiveRange {
    #[inline]
    pub unsafe fn spill_type(&self) -> SpillType { <BitField<SpillType, 24, 2>>::decode(self.bits) }

    #[inline]
    // DCHECK_EQ(SpillType::SpillOperand, spill_type());
    pub unsafe fn get_spill_operand(&self) -> Ptr<InstructionOperand> { self.spill_operand }

    #[inline]
    // DCHECK_EQ(spill_type(), SpillType::SpillRange);
    pub unsafe fn get_spill_range(&self) -> Ptr<SpillRange> { *self.spill_range() }

    #[inline]
    pub unsafe fn has_no_spill_type(&self) -> bool { matches!(self.spill_type(), SpillType::NoSpillType) }

    #[inline]
    pub unsafe fn has_spill_operand(&self) -> bool { matches!(self.spill_type(), SpillType::SpillOperand) }

    #[inline]
    pub unsafe fn has_spill_range(&self) -> bool { matches!(self.spill_type(), SpillType::SpillRange) }

    #[inline]
    pub unsafe fn set_spill_start_index(&self, start: i32) {
        self.m().spill_start_index = start.min(self.spill_start_index);
    }

    #[inline]
    pub unsafe fn vreg(&self) -> i32 { self.vreg }

    #[inline]
    pub unsafe fn children(&self) -> Ptr<ZoneVector<Ptr<LiveRange>>> { self.children.p() }

    #[inline]
    pub unsafe fn get_next_child_id(&self) -> i32 {
        self.m().last_child_id = self.last_child_id.wrapping_add(1);
        self.last_child_id
    }

    #[inline]
    pub unsafe fn has_spill_move_insertion_locations(&self) -> bool { !self.spill_move_insertion_locations.is_null() }

    #[inline]
    pub unsafe fn mark_has_preassigned_slot(&self) {
        self.m().bits =
            <BitField<bool, 28, 1>>::update::<{ <BitField<bool, 28, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_28 }>(
                self.bits, true,
            );
    }

    #[inline]
    pub unsafe fn has_preassigned_slot(&self) -> bool {
        <BitField<bool, 28, 1>>::decode::<{ <BitField<bool, 28, 1>>::MASK_BOOL }>(self.bits)
    }

    #[inline]
    pub unsafe fn get_bundle(&self) -> Ptr<LiveRangeBundle> { self.bundle }

    #[inline]
    pub unsafe fn set_bundle(&self, bundle: Ptr<LiveRangeBundle>) { self.m().bundle = bundle; }

    #[inline]
    pub unsafe fn slot_use_kind(&self) -> SlotUseKind { <BitField<SlotUseKind, 20, 2>>::decode(self.bits) }

    #[inline]
    pub unsafe fn set_spill_type(&self, value: SpillType) {
        self.m().bits = <BitField<SpillType, 24, 2>>::update::<{ <BitField<SpillType, 24, 2>>::MASK_SPILL_TYPE }, 0, 0>(
            self.bits, value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintableLiveRange {
    pub register_configuration: Ptr<RegisterConfiguration>,
    pub range: Ptr<LiveRange>,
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
    pub ranges: ZoneVector<Ptr<TopLevelLiveRange>>,
    /// A flat set, sorted by their `start()` position.
    pub intervals: ZoneVector<UseInterval>,
    pub assigned_slot: i32,
    pub byte_width: i32,
}

impl SpillRange {
    pub const UNASSIGNED_SLOT: i32 = -1;

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.ranges.empty() }

    #[inline]
    pub unsafe fn has_slot(&self) -> bool { self.assigned_slot != Self::UNASSIGNED_SLOT }

    #[inline]
    pub unsafe fn set_assigned_slot(&self, index: i32) {
        rt::dcheck!(Self::UNASSIGNED_SLOT == self.assigned_slot);
        self.m().assigned_slot = index;
    }

    #[inline]
    // DCHECK_NE(UNASSIGNED_SLOT, assigned_slot);
    pub unsafe fn assigned_slot(&self) -> i32 { self.assigned_slot }

    /// Spill slots can be 4, 8, or 16 bytes wide.
    #[inline]
    pub unsafe fn byte_width(&self) -> i32 { self.byte_width }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstraintBuilder {
    pub data: Ptr<RegisterAllocationData>,
}

impl ConstraintBuilder {
    #[inline]
    pub unsafe fn data(&self) -> Ptr<RegisterAllocationData> { self.data }

    #[inline]
    pub unsafe fn code(&self) -> Ptr<InstructionSequence> { self.data().code() }

    #[inline]
    pub unsafe fn allocation_zone(&self) -> Ptr<Zone> { self.data().allocation_zone() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeBuilder {
    pub data: Ptr<RegisterAllocationData>,
    pub phi_hints: ZoneMap<Ptr<InstructionOperand>, Ptr<UsePosition>, less<Ptr<InstructionOperand>>>,
    /// The intervals of all calls in normal and in deferred blocks.
    pub clobbers: [ZoneVector<UseInterval>; 2],
}

impl LiveRangeBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { self.phi_hints.destroy(); }

    pub const NUMBER_OF_FIXED_RANGES_PER_REGISTER: i32 = RegisterAllocationData::NUMBER_OF_FIXED_RANGES_PER_REGISTER;

    #[inline]
    pub unsafe fn data(&self) -> Ptr<RegisterAllocationData> { self.data }

    #[inline]
    pub unsafe fn code(&self) -> Ptr<InstructionSequence> { self.data().code() }

    #[inline]
    pub unsafe fn allocation_zone(&self) -> Ptr<Zone> { self.data().allocation_zone() }

    #[inline]
    pub unsafe fn config(&self) -> Ptr<RegisterConfiguration> { self.data().config() }

    #[inline]
    pub unsafe fn live_in_sets(&self) -> Ptr<ZoneVector<Ptr<SparseBitVector>>> { self.data().live_in_sets() }

    #[inline]
    pub unsafe fn fixed_live_range_id(index: i32) -> i32 { index.wrapping_neg().wrapping_sub(1) }

    #[inline]
    pub unsafe fn new_use_position(&self, pos: LifetimePosition) -> Ptr<UsePosition> {
        self.new_use_position_with_operand(pos, Ptr::null(), Ptr::null(), UsePositionHintType::None)
    }

    #[inline]
    pub unsafe fn define(
        &self,
        position: LifetimePosition,
        operand: Ptr<InstructionOperand>,
        in_deferred: bool,
        is_live: bool,
    ) {
        self.define_void(position, operand, Ptr::null(), UsePositionHintType::None, in_deferred, is_live);
    }

    #[inline]
    pub unsafe fn use_(
        &self,
        block_start: LifetimePosition,
        position: LifetimePosition,
        operand: Ptr<InstructionOperand>,
        in_deferred: bool,
        is_live: bool,
    ) {
        self.use_void(block_start, position, operand, Ptr::null(), UsePositionHintType::None, in_deferred, is_live);
    }
}

impl rt::Destroy for LiveRangeBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut LiveRangeBuilder) { LiveRangeBuilder::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BundleBuilder {
    pub data: Ptr<RegisterAllocationData>,
    pub next_bundle_id: i32,
}

impl BundleBuilder {
    #[inline]
    pub unsafe fn new(data: Ptr<RegisterAllocationData>) -> Self { Self { data, next_bundle_id: 0 } }

    #[inline]
    pub unsafe fn data(self) -> Ptr<RegisterAllocationData> { self.data }

    #[inline]
    pub unsafe fn code(self) -> Ptr<InstructionSequence> { self.data.code() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocator {
    pub data: Ptr<RegisterAllocationData>,
    pub mode: RegisterKind,
    pub num_registers: i32,
    pub num_allocatable_registers: i32,
    pub allocatable_register_codes: Ptr<i32>,
    pub check_fp_aliasing: bool,
}

impl RegisterAllocator {
    #[inline]
    pub unsafe fn data(&self) -> Ptr<RegisterAllocationData> { self.data }

    #[inline]
    pub unsafe fn code(&self) -> Ptr<InstructionSequence> { self.data().code() }

    #[inline]
    pub unsafe fn mode(&self) -> RegisterKind { self.mode }

    #[inline]
    pub unsafe fn num_registers(&self) -> i32 { self.num_registers }

    #[inline]
    pub unsafe fn num_allocatable_registers(&self) -> i32 { self.num_allocatable_registers }

    #[inline]
    pub unsafe fn allocatable_register_codes(&self) -> Ptr<i32> { self.allocatable_register_codes }

    /// Returns true iff. we must check float register aliasing.
    #[inline]
    pub unsafe fn check_fp_aliasing(&self) -> bool { self.check_fp_aliasing }

    #[inline]
    pub unsafe fn allocation_zone(&self) -> Ptr<Zone> { self.data().allocation_zone() }

    #[inline]
    pub unsafe fn can_process_range(&self, range: Ptr<LiveRange>) -> bool {
        !range.is_null() && !range.is_empty() && range.kind() == self.mode()
    }
}

/// The live ranges that wait for a register, in the order in which they get one
/// (`LiveRange::should_be_allocated_before`).
///
/// Linear scan goes once through the code, and no range is added behind it. So
/// this is not a search tree but one list for each instruction, of the ranges
/// that start there: adding a range takes constant time, and so does finding the
/// next one. A list is sorted when it is its turn.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnhandledLiveRanges {
    /// The ranges that start at each instruction after `current_instruction`.
    pub lists: ZoneVector<Ptr<LiveRange>>,
    /// Those that start at `current_instruction`, the next one at the end.
    pub current: ZoneVector<Ptr<LiveRange>>,
    pub current_instruction: i32,
    pub size: usize,
}

impl UnhandledLiveRanges {
    #[inline]
    pub unsafe fn new(instruction_count: usize, zone: Ptr<Zone>) -> Self {
        Self {
            lists: ZoneVector::<Ptr<LiveRange>>::with_size_and_def(
                instruction_count.wrapping_add(1),
                Ptr::null(),
                zone,
            ),
            current: ZoneVector::new(zone),
            current_instruction: -1,
            size: 0,
        }
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size == 0 }

    /// Returns the next range if it starts before the block boundary {limit}, else
    /// nullptr. All ranges that are added after that have to start at {limit} or
    /// later.
    #[inline(always)]
    pub unsafe fn next_before(&self, limit: LifetimePosition) -> Ptr<LiveRange> {
        if self.current.empty() && !self.advance(limit) {
            return Ptr::null();
        }
        *self.current.back_mut()
    }

    #[inline]
    pub unsafe fn remove_next(&self) {
        self.current.pop_back();
        self.m().size = self.size.wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearScanAllocator {
    pub base: RegisterAllocator,
    pub unhandled_live_ranges: UnhandledLiveRanges,
    pub active_live_ranges: ZoneVector<ActiveLiveRange>,
    pub inactive_live_ranges: ZoneVector<ZoneVector<InactiveLiveRange>>,
    /// The registers with a fixed use, unless registers alias.
    pub fixed_uses: u32,
    /// Approximate at what position the set of ranges will change next.
    /// Used to avoid scanning for updates even if none are present.
    pub next_active_ranges_change: LifetimePosition,
    pub next_inactive_ranges_change: LifetimePosition,
}

rt::derives!(LinearScanAllocator, base: RegisterAllocator);

/// Active and inactive ranges are kept with what most questions about them
/// need, so that few of them have to be read.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveLiveRange {
    pub range: Ptr<LiveRange>,
    pub assigned_register: i32,
    /// The end of the interval that covers the current position.
    pub next_end: LifetimePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InactiveLiveRange {
    pub range: Ptr<LiveRange>,
    /// The start of the first interval after the current position.
    pub next_start: LifetimePosition,
}

impl InactiveLiveRange {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().range = other.range;
        self.m().next_start = other.next_start;
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().range = other.range;
        self.m().next_start = other.next_start;
        self.p()
    }
}

impl LinearScanAllocator {
    #[inline]
    pub unsafe fn unhandled_live_ranges(&self) -> Ptr<UnhandledLiveRanges> { self.unhandled_live_ranges.p() }

    #[inline]
    pub unsafe fn active_live_ranges(&self) -> Ptr<ZoneVector<ActiveLiveRange>> { self.active_live_ranges.p() }

    #[inline]
    pub unsafe fn inactive_live_ranges(&self, reg: i32) -> Ptr<ZoneVector<InactiveLiveRange>> {
        self.inactive_live_ranges.index_mut(reg as usize)
    }

    /// Whether registers of different sizes overlap in more than one way, as S, D
    /// and Q registers on arm do.
    #[inline]
    pub unsafe fn registers_alias(&self) -> bool {
        matches!(FP_ALIASING, AliasingKind::Combine) && self.check_fp_aliasing()
    }

    /// For a range that starts at the current position.
    #[inline]
    pub unsafe fn add_to_active(&self, range: Ptr<LiveRange>) {
        self.add_to_active_with_next_end(range, range.intervals().front().end());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandAssigner {
    pub data: Ptr<RegisterAllocationData>,
}

impl OperandAssigner {
    #[inline]
    pub unsafe fn data(&self) -> Ptr<RegisterAllocationData> { self.data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReferenceMapPopulator {
    pub data: Ptr<RegisterAllocationData>,
}

impl ReferenceMapPopulator {
    #[inline]
    pub unsafe fn data(&self) -> Ptr<RegisterAllocationData> { self.data }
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
    pub data: Ptr<RegisterAllocationData>,
}

/// A block whose predecessors have to be connected with it, and its start.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStart {
    pub position: LifetimePosition,
    pub block: Ptr<InstructionBlock>,
}

impl LiveRangeConnector {
    #[inline]
    pub unsafe fn data(&self) -> Ptr<RegisterAllocationData> { self.data }

    #[inline]
    pub unsafe fn code(&self) -> Ptr<InstructionSequence> { self.data().code() }

    #[inline]
    pub unsafe fn code_zone(&self) -> Ptr<Zone> { self.code().zone() }
}

macro_rules! trace {
    ($a:expr, $a_2:expr, $a_3:expr, $a_4:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_TURBO_ALLOC.to_value() {
            crate::src::utils::utils::printf($a, rt::va!($a_2, $a_3, $a_4));
        }
    };
    ($a:expr, $a_2:expr, $a_3:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_TURBO_ALLOC.to_value() {
            crate::src::utils::utils::printf($a, rt::va!($a_2, $a_3));
        }
    };
    ($a:expr, $a_2:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_TURBO_ALLOC.to_value() {
            crate::src::utils::utils::printf($a, rt::va!($a_2));
        }
    };
    ($a:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_TURBO_ALLOC.to_value() {
            crate::src::utils::utils::printf($a, rt::va!());
        }
    };
}
pub(crate) use trace;

pub const FLOAT32_BIT: i32 = 1 << MachineRepresentation::Float32 as i32;

pub const SIMD128_BIT: i32 = 1 << MachineRepresentation::Simd128 as i32;

pub unsafe fn get_containing_loop(
    sequence: Ptr<InstructionSequence>,
    block: Ptr<InstructionBlock>,
) -> Ptr<InstructionBlock> {
    let index = block.loop_header();
    if !index.is_valid() {
        return Ptr::null();
    }
    sequence.instruction_block_at(index)
}

pub unsafe fn get_instruction_block(code: Ptr<InstructionSequence>, pos: LifetimePosition) -> Ptr<InstructionBlock> {
    code.get_instruction_block(pos.to_instruction_index())
}

pub unsafe fn get_last_instruction(code: Ptr<InstructionSequence>, block: Ptr<InstructionBlock>) -> Ptr<Instruction> {
    code.instruction_at(block.last_instruction_index())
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
        a: pair<Ptr<ParallelMove>, InstructionOperand>,
        b: pair<Ptr<ParallelMove>, InstructionOperand>,
    ) -> bool {
        if a.first == b.first {
            return a.second.compare(b.second);
        }
        a.first < b.first
    }
}

impl UsePosition {
    pub unsafe fn construct(
        &self,
        pos: LifetimePosition,
        operand: Ptr<InstructionOperand>,
        hint: Ptr<rt::c_void>,
        hint_type: UsePositionHintType,
    ) {
        self.m().operand = operand;
        self.m().hint = hint;
        self.m().pos = pos;
        self.m().flags = 0;
        rt::dcheck!(!hint.is_null() || matches!(hint_type, UsePositionHintType::None));
        let mut register_beneficial = true;
        let mut type_ = UsePositionType::RegisterOrSlot;
        if !self.operand.is_null() && self.operand.is_unallocated() {
            let unalloc = UnallocatedOperand::cast_mut(self.operand);
            if unalloc.has_register_policy() {
                type_ = UsePositionType::RequiresRegister;
            } else if unalloc.has_slot_policy() {
                type_ = UsePositionType::RequiresSlot;
                register_beneficial = false;
            } else if unalloc.has_register_or_slot_or_constant_policy() {
                type_ = UsePositionType::RegisterOrSlotOrConstant;
                register_beneficial = false;
            } else {
                register_beneficial = !unalloc.has_register_or_slot_policy();
            }
        }
        self.m().flags = <BitField<UsePositionType, 0, 2>>::encode(type_)
            | <BitField<UsePositionHintType, 2, 3>>::encode(hint_type)
            | <BitField<bool, 5, 1>>::encode::<{ BIT_FIELD_SHIFT_5 }>(register_beneficial)
            | <BitField<i32, 6, 6>>::encode::<{ <BitField<i32, 6, 6>>::MAX }, { BIT_FIELD_SHIFT_6 }>(
                UNASSIGNED_REGISTER,
            );
        rt::dcheck!(self.pos.is_valid());
    }

    pub unsafe fn has_hint(&self) -> bool {
        let mut hint_register: i32 = 0;
        self.hint_register(hint_register.p())
    }

    pub unsafe fn hint_register(&self, register_code: Ptr<i32>) -> bool {
        if self.hint.is_null() {
            return false;
        }
        match <BitField<UsePositionHintType, 2, 3>>::decode(self.flags) {
            UsePositionHintType::None | UsePositionHintType::Unresolved => false,
            UsePositionHintType::UsePos => {
                let use_pos = self.hint.cast::<Self>();
                let assigned_register = <BitField<i32, 6, 6>>::decode::<
                    { <BitField<i32, 6, 6>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_6 },
                >(use_pos.flags);
                if assigned_register == UNASSIGNED_REGISTER {
                    return false;
                }
                *register_code.m() = assigned_register;
                true
            }
            UsePositionHintType::Operand => {
                let operand = self.hint.cast::<InstructionOperand>();
                *register_code.m() = LocationOperand::cast_mut(operand).register_code();
                true
            }
            UsePositionHintType::Phi => {
                let phi = self.hint.cast::<PhiMapValue>();
                let assigned_register = phi.assigned_register();
                if assigned_register == UNASSIGNED_REGISTER {
                    return false;
                }
                *register_code.m() = assigned_register;
                true
            }
        }
    }

    pub unsafe fn hint_type_for_operand(op: Ptr<InstructionOperand>) -> UsePositionHintType {
        match op.kind() {
            InstructionOperandKind::CONSTANT | InstructionOperandKind::IMMEDIATE => return UsePositionHintType::None,
            InstructionOperandKind::UNALLOCATED => return UsePositionHintType::Unresolved,
            InstructionOperandKind::ALLOCATED => {
                if op.is_register() || op.is_fp_register() {
                    return UsePositionHintType::Operand;
                } else {
                    rt::dcheck!(op.is_stack_slot() || op.is_fp_stack_slot());
                    return UsePositionHintType::None;
                }
            }
            InstructionOperandKind::PENDING | InstructionOperandKind::INVALID => {}
        }
        unreachable!()
    }

    pub unsafe fn resolve_hint(&self, use_pos: Ptr<Self>) {
        rt::dcheck!(!use_pos.is_null());
        if !matches!(<BitField<UsePositionHintType, 2, 3>>::decode(self.flags), UsePositionHintType::Unresolved) {
            return;
        }
        self.m().hint = use_pos.cast();
        self.m().flags = <BitField<UsePositionHintType, 2, 3>>::update::<
            { <BitField<UsePositionHintType, 2, 3>>::MASK_USE_POSITION_HINT_TYPE },
            0,
            0,
        >(self.flags, UsePositionHintType::UsePos);
    }
}

impl LifetimePosition {
    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn print(&self) {
        rt::object!(t = StdoutStream::construct());
        shl_3(t, *self).cast::<ostream>().shl(Some(endl_plain));
    }
}

impl LiveRange {
    pub unsafe fn construct(&self, relative_id: i32, rep: MachineRepresentation, top_level: Ptr<TopLevelLiveRange>) {
        self.m().relative_id = relative_id;
        self.m().bits = 0;
        self.m().intervals = UseIntervalVector::new();
        self.m().positions_span = Vector::<Ptr<UsePosition>>::new();
        self.m().top_level = top_level;
        self.m().next = Ptr::null();
        self.m().next_unhandled = Ptr::null();
        self.m().current_interval = self.intervals.begin_mut();
        self.m().current_hint_position_index = 0;
        self.m().start = LifetimePosition::new();
        self.m().end = LifetimePosition::new();
        // DCHECK(AllocatedOperand::IsSupportedRepresentation(rep));
        self.m().bits =
            <BitField<i32, 8, 6>>::encode::<{ <BitField<i32, 8, 6>>::MAX }, { BIT_FIELD_SHIFT_8 }>(UNASSIGNED_REGISTER)
                | <BitField<MachineRepresentation, 0, 5>>::encode(rep)
                | <BitField<u8, 14, 6>>::encode::<{ <BitField<u8, 14, 6>>::MAX }, { BIT_FIELD_SHIFT_14 }>(
                    UNASSIGNED_REGISTER as u8,
                );
    }

    pub unsafe fn set_assigned_register(&self, reg: i32) {
        rt::dcheck!(!self.has_register_assigned() && !self.spilled());
        self.m().bits = <BitField<i32, 8, 6>>::update::<
            { <BitField<i32, 8, 6>>::MASK_I32 },
            { <BitField<i32, 8, 6>>::MAX },
            { BIT_FIELD_SHIFT_8 },
        >(self.bits, reg);
    }

    pub unsafe fn attach_to_next(&self, zone: Ptr<Zone>) {
        rt::dcheck!(!self.next.is_null());
        // Update cache for `TopLevelLiveRange::get_child_covers()`.
        let children = self.top_level_mut().children.p();
        children.erase(lower_bound_with_comp::<_, _, LiveRangeOrdering>(
            children.begin_mut(),
            children.end_mut(),
            self.next.p(),
            rt::zeroed!(LiveRangeOrdering),
        ));
        // Merge use intervals.
        self.intervals.append(zone, self.next.intervals);
        // `start` doesn't change.
        self.m().end = self.next.end;
        // Merge use positions.
        check_eq!(
            self.positions_span.end(),
            self.next.positions_span.begin(),
            c"positions_span_.end() == next_->positions_span_.begin()"
        );
        self.m().positions_span = vector_of_with_size(
            self.positions_span.begin(),
            self.positions_span.size().wrapping_add(self.next.positions_span.size()),
        );
        // Join linked lists of live ranges.
        let old_next = self.next;
        self.m().next = self.next.next;
        old_next.m().next = Ptr::null();
    }

    pub unsafe fn unspill(&self) {
        rt::dcheck!(self.spilled());
        self.set_spilled(false);
        self.m().bits = <BitField<i32, 8, 6>>::update::<
            { <BitField<i32, 8, 6>>::MASK_I32 },
            { <BitField<i32, 8, 6>>::MAX },
            { BIT_FIELD_SHIFT_8 },
        >(self.bits, UNASSIGNED_REGISTER);
    }

    pub unsafe fn spill(&self) {
        rt::dcheck!(!self.spilled());
        rt::dcheck!(!self.top_level_mut().has_no_spill_type());
        self.set_spilled(true);
        self.m().bits = <BitField<i32, 8, 6>>::update::<
            { <BitField<i32, 8, 6>>::MASK_I32 },
            { <BitField<i32, 8, 6>>::MAX },
            { BIT_FIELD_SHIFT_8 },
        >(self.bits, UNASSIGNED_REGISTER);
    }

    pub unsafe fn kind(&self) -> RegisterKind {
        if matches!(FP_ALIASING, AliasingKind::Independent) && is_simd128(self.representation()) {
            RegisterKind::Simd128
        } else if is_floating_point(self.representation()) {
            RegisterKind::Double
        } else {
            RegisterKind::General
        }
    }

    /// Returns false when no register is hinted, otherwise sets register_index.
    /// Uses {current_hint_position_index} as a cache, and tries to update it.
    pub unsafe fn register_from_first_hint(&self, register_index: Ptr<i32>) -> bool {
        // DCHECK_LE(current_hint_position_index, positions_span.size());
        if self.current_hint_position_index == self.positions_span.size() {
            return false;
        }
        // DCHECK_GE(positions_span[current_hint_position_index]->pos(), positions_span.front()->pos());
        // DCHECK_LE(positions_span[current_hint_position_index]->pos(), End());
        let mut needs_revisit = false;
        let mut pos_it = self.positions_span.begin().add(self.current_hint_position_index);
        while pos_it != self.positions_span.end() {
            if (*pos_it).hint_register(register_index) {
                break;
            }
            // Phi and use position hints can be assigned during allocation which
            // would invalidate the cached hint position. Make sure we revisit them.
            needs_revisit = needs_revisit
                || matches!((*pos_it).hint_type(), UsePositionHintType::Phi)
                || matches!((*pos_it).hint_type(), UsePositionHintType::UsePos);
            pos_it = pos_it.add(1);
        }
        if !needs_revisit {
            self.m().current_hint_position_index = distance(self.positions_span.begin(), pos_it) as usize;
        }
        pos_it != self.positions_span.end()
    }

    /// Returns use position in this live range that follows both start
    /// and last processed use position.
    pub unsafe fn next_use_position(&self, start: LifetimePosition) -> Ptr<Ptr<UsePosition>> {
        lower_bound_with_comp_2(
            self.positions_span.cbegin(),
            self.positions_span.cend(),
            start.p(),
            |use_: Ptr<UsePosition>, start: LifetimePosition| use_.pos().lt(start),
        )
    }

    /// Returns use position for which register is beneficial in this live
    /// range and which follows both start and last processed use position
    pub unsafe fn next_use_position_register_is_beneficial(&self, start: LifetimePosition) -> Ptr<UsePosition> {
        let use_pos_it =
            find_if_use_position(self.next_use_position(start), self.positions_span.cend(), |pos: Ptr<UsePosition>| {
                pos.register_is_beneficial()
            });
        if use_pos_it == self.positions_span.cend() { Ptr::null() } else { *use_pos_it }
    }

    /// Returns lifetime position for which register is beneficial in this live
    /// range and which follows both start and last processed use position.
    pub unsafe fn next_lifetime_position_register_is_beneficial(
        &self,
        start: Ptr<LifetimePosition>,
    ) -> LifetimePosition {
        let next_use = self.next_use_position_register_is_beneficial(*start);
        if next_use.is_null() {
            return self.end();
        }
        next_use.pos()
    }

    /// Returns use position for which spilling is detrimental in this live
    /// range and which follows both start and last processed use position
    pub unsafe fn next_use_position_spill_detrimental(&self, start: LifetimePosition) -> Ptr<UsePosition> {
        let use_pos_it =
            find_if_use_position(self.next_use_position(start), self.positions_span.cend(), |pos: Ptr<UsePosition>| {
                matches!(pos.type_(), UsePositionType::RequiresRegister) || pos.spill_detrimental()
            });
        if use_pos_it == self.positions_span.cend() { Ptr::null() } else { *use_pos_it }
    }

    /// Returns use position for which register is required in this live
    /// range and which follows both start and last processed use position
    pub unsafe fn next_register_position(&self, start: LifetimePosition) -> Ptr<UsePosition> {
        let use_pos_it =
            find_if_use_position(self.next_use_position(start), self.positions_span.cend(), |pos: Ptr<UsePosition>| {
                matches!(pos.type_(), UsePositionType::RequiresRegister)
            });
        if use_pos_it == self.positions_span.cend() { Ptr::null() } else { *use_pos_it }
    }

    /// Can this live range be spilled at this position.
    pub unsafe fn can_be_spilled(&self, pos: LifetimePosition) -> bool {
        // We cannot spill a live range that has a use requiring a register
        // at the current or the immediate next position.
        let use_pos = self.next_register_position(pos);
        if use_pos.is_null() {
            return true;
        }
        use_pos.pos().gt(pos.next_start().end())
    }

    pub unsafe fn is_top_level(&self) -> bool { self.top_level.cast() == self.p() }

    pub unsafe fn get_assigned_operand(&self) -> InstructionOperand {
        rt::dcheck!(!self.is_empty());
        if self.has_register_assigned() {
            rt::dcheck!(!self.spilled());
            return AllocatedOperand::new(LocationKind::REGISTER, self.representation(), self.assigned_register())
                .base
                .base;
        }
        rt::dcheck!(self.spilled());
        rt::dcheck!(!self.has_register_assigned());
        if self.top_level().has_spill_operand() {
            let op = self.top_level().get_spill_operand();
            rt::dcheck!(!op.is_unallocated());
            return *op;
        }
        self.top_level().get_spill_range_operand().base.base
    }

    pub unsafe fn first_search_interval_for_position(&self, position: LifetimePosition) -> Ptr<UseInterval> {
        // DCHECK_NE(current_interval, intervals.end());
        if self.current_interval.start().gt(position) {
            self.m().current_interval = lower_bound_with_comp_2(
                self.intervals.begin_mut(),
                self.intervals.end_mut(),
                position.p(),
                |interval: UseInterval, position: LifetimePosition| interval.end().lt(position),
            );
        }
        self.current_interval
    }

    pub unsafe fn advance_last_processed_marker(&self, to_start_of: Ptr<UseInterval>, but_not_past: LifetimePosition) {
        // DCHECK_LE(intervals.begin(), to_start_of);
        // DCHECK_LT(to_start_of, intervals.end());
        // DCHECK_NE(current_interval, intervals.end());
        if to_start_of.start().gt(but_not_past) {
            return;
        }
        if to_start_of.start().gt(self.current_interval.start()) {
            self.m().current_interval = to_start_of;
        }
    }

    /// Splits this live range and links the resulting ranges together.
    /// Returns the child, which starts at position.
    /// All uses following the given position will be moved from this
    /// live range to the result live range.
    /// The current range will terminate at position, while result will start from
    /// position.
    pub unsafe fn split_at(&self, position: LifetimePosition, zone: Ptr<Zone>) -> Ptr<Self> {
        let _cmp = cmp_lt_impl(self.start(), position);
        rt::check!(_cmp, v8_fatal, c"Start() < position");
        let _cmp = cmp_gt_impl(self.end(), position);
        rt::check!(_cmp, v8_fatal, c"End() > position");
        let new_id = self.top_level_mut().get_next_child_id();
        let result = zone.make_live_range(new_id, self.representation(), self.top_level_mut());
        // Partition original use intervals to the two live ranges.

        // Find the first interval that ends after the position. (This either needs
        // to be split or completely belongs to the split-off LiveRange.)
        let mut split_interval = upper_bound(
            self.intervals.begin_mut(),
            self.intervals.end_mut(),
            position.p(),
            |position: LifetimePosition, interval: UseInterval| position.lt(interval.end()),
        );
        // DCHECK_NE(split_interval, intervals.end());
        let mut split_at_start = false;
        if split_interval.start().eq(position) {
            split_at_start = true;
        } else if split_interval.contains(position) {
            let new_interval = split_interval.split_at(position);
            split_interval = self.intervals.insert::<{ GrowthDirection::FrontOrBack as u32 }>(
                zone,
                split_interval.add(1),
                new_interval.p(),
            );
        }
        result.m().intervals = self.intervals.split_at(split_interval);
        rt::dcheck!(!self.intervals.empty());
        rt::dcheck!(!result.intervals.empty());
        result.m().start = result.intervals.front_mut().start();
        result.m().end = self.end;
        self.m().end = self.intervals.back().end();
        // Partition use positions.
        let split_position_it: Ptr<Ptr<UsePosition>> = if split_at_start {
            // The split position coincides with the beginning of a use interval
            // (the end of a lifetime hole). Use at this position should be attributed
            // to the split child because split child owns use interval covering it.
            lower_bound_with_comp_2(
                self.positions_span.begin(),
                self.positions_span.end(),
                position.p(),
                |use_pos: Ptr<UsePosition>, pos: LifetimePosition| use_pos.pos().lt(pos),
            )
        } else {
            lower_bound_with_comp_2(
                self.positions_span.begin(),
                self.positions_span.end(),
                position.p(),
                |use_pos: Ptr<UsePosition>, pos: LifetimePosition| use_pos.pos().le(pos),
            )
        };
        let result_size = distance(split_position_it, self.positions_span.end()) as usize;
        result.m().positions_span = vector_of_with_size(split_position_it, result_size);
        self.positions_span.truncate(self.positions_span.size().wrapping_sub(result_size));
        // Update or discard cached iteration state to make sure it does not point
        // to use positions and intervals that no longer belong to this live range.
        if self.current_hint_position_index >= self.positions_span.size() {
            result.m().current_hint_position_index =
                self.current_hint_position_index.wrapping_sub(self.positions_span.size());
            self.m().current_hint_position_index = 0;
        }
        self.m().current_interval = self.intervals.begin_mut();
        result.m().current_interval = result.intervals.begin_mut();
        result.m().top_level = self.top_level_mut();
        result.m().next = self.next;
        self.m().next = result;
        // Update cache for `TopLevelLiveRange::get_child_covers()`.
        let children = self.top_level_mut().children.p();
        children.insert_ptr(
            upper_bound_2::<_, _, LiveRangeOrdering>(
                children.begin_mut(),
                children.end_mut(),
                result.p(),
                rt::zeroed!(LiveRangeOrdering),
            ),
            1,
            result.p(),
        );
        result
    }

    pub unsafe fn convert_uses_to_operand(&self, op: Ptr<InstructionOperand>, spill_op: Ptr<InstructionOperand>) {
        for pos in rt::values(self.positions_span.begin(), self.positions_span.end()) {
            rt::dcheck!(self.start().le(pos.pos()) && pos.pos().le(self.end()));
            if !pos.has_operand() {
                continue;
            }
            match pos.type_() {
                UsePositionType::RequiresSlot => {
                    rt::dcheck!(spill_op.is_stack_slot() || spill_op.is_fp_stack_slot());
                    InstructionOperand::replace_with(pos.operand(), spill_op);
                }
                UsePositionType::RequiresRegister
                | UsePositionType::RegisterOrSlot
                | UsePositionType::RegisterOrSlotOrConstant => {
                    InstructionOperand::replace_with(pos.operand(), op);
                }
            }
        }
    }

    /// This implements an ordering on live ranges so that they are ordered by their
    /// start positions.  This is needed for the correctness of the register
    /// allocation algorithm.  If two live ranges start at the same offset then there
    /// is a tie breaker based on where the value is first used.  This part of the
    /// ordering is merely a heuristic.
    pub unsafe fn should_be_allocated_before(&self, other: Ptr<Self>) -> bool {
        let start = self.start();
        let other_start = other.start();
        if start.eq(other_start) {
            // Prefer register that has a controlflow hint to make sure it gets
            // allocated first. This allows the control flow aware alloction to
            // just put ranges back into the queue without other ranges interfering.
            if self.controlflow_hint() < other.controlflow_hint() {
                return true;
            }
            // The other has a smaller hint.
            if self.controlflow_hint() > other.controlflow_hint() {
                return false;
            }
            // Both have the same hint or no hint at all. Use first use position.
            // To make the order total, handle the case where both positions are null.
            if self.positions_span.empty() && other.positions_span.empty() {
                return self.top_level().vreg() < other.top_level().vreg();
            }
            if self.positions_span.empty() {
                return false;
            }
            if other.positions_span.empty() {
                return true;
            }
            let pos = *self.positions_span.front();
            let other_pos = *other.positions_span.front();
            // To make the order total, handle the case where both positions are equal.
            if pos.pos().eq(other_pos.pos()) {
                return self.top_level().vreg() < other.top_level().vreg();
            }
            return pos.pos().lt(other_pos.pos());
        }
        start.lt(other_start)
    }

    pub unsafe fn set_use_hints(&self, register_index: i32) {
        for pos in rt::values(self.positions_span.begin(), self.positions_span.end()) {
            if !pos.has_operand() {
                continue;
            }
            match pos.type_() {
                UsePositionType::RequiresSlot => {}
                UsePositionType::RequiresRegister
                | UsePositionType::RegisterOrSlot
                | UsePositionType::RegisterOrSlotOrConstant => {
                    pos.set_assigned_register(register_index);
                }
            }
        }
    }

    pub unsafe fn can_cover(&self, position: LifetimePosition) -> bool {
        if self.is_empty() {
            return false;
        }
        self.start().le(position) && position.lt(self.end())
    }

    pub unsafe fn covers(&self, position: LifetimePosition) -> bool {
        if !self.can_cover(position) {
            return false;
        }
        let mut covers = false;
        let mut interval = self.first_search_interval_for_position(position);
        while interval != self.intervals().end() && interval.start().le(position) {
            // The list of `UseInterval`s shall be sorted.
            rt::dcheck!(interval.add(1) == self.intervals().end() || interval.add(1).start().ge(interval.start()));
            if interval.contains(position) {
                covers = true;
                break;
            }
            interval = interval.add(1);
        }
        if !covers && interval > self.intervals.begin_mut() {
            // To ensure that we advance {current_interval} below, move back to the
            // last interval starting before position.
            interval = interval.sub(1);
            rt::dcheck!(interval.start().le(position));
        }
        self.advance_last_processed_marker(interval, position);
        covers
    }

    /// Like `covers`, for a position before the end of this range. Also returns
    /// when that changes next: where the interval around {position} ends, or where
    /// the next interval starts.
    pub unsafe fn covers_with_next_change(
        &self,
        position: LifetimePosition,
        next_change: Ptr<LifetimePosition>,
    ) -> bool {
        rt::dcheck!(position.lt(self.end()));
        // NOTE: A binary search was measured to be slower, e.g., on the binary from
        // https://crbug.com/v8/9529.
        let mut interval = self.first_search_interval_for_position(position);
        while interval.end().le(position) {
            interval = interval.add(1);
        }
        // DCHECK_LT(interval, intervals.end());
        if interval.start().le(position) {
            self.advance_last_processed_marker(interval, position);
            *next_change.m() = interval.end();
            return true;
        }
        *next_change.m() = interval.start();
        // The marker stays at the last interval that starts before {position}.
        if interval > self.intervals.begin_mut() {
            self.advance_last_processed_marker(interval.sub(1), position);
        }
        false
    }

    pub unsafe fn first_intersection(&self, other: Ptr<Self>) -> LifetimePosition {
        if self.is_empty() || other.is_empty() || other.start().gt(self.end()) || self.start().gt(other.end()) {
            return LifetimePosition::invalid();
        }
        let min_end = *min(Ptr::to(&mut self.end()), Ptr::to(&mut other.end()));
        let mut b = other.intervals.begin_mut();
        let advance_last_processed_up_to = b.start();
        let mut a = self.first_search_interval_for_position(b.start());
        while a != self.intervals().end() && b != other.intervals().end() {
            if a.start().gt(min_end) || b.start().gt(min_end) {
                break;
            }
            let cur_intersection = a.intersect(b);
            if cur_intersection.is_valid() {
                return cur_intersection;
            }
            if a.start().lt(b.start()) {
                a = a.add(1);
                if a == self.intervals().end() || a.start().gt(other.end()) {
                    break;
                }
                self.advance_last_processed_marker(a, advance_last_processed_up_to);
            } else {
                b = b.add(1);
            }
        }
        LifetimePosition::invalid()
    }

    pub unsafe fn print_register_configuration(&self, config: Ptr<RegisterConfiguration>, with_children: bool) {
        rt::object!(os = StdoutStream::construct());
        let mut wrapper = rt::room!(PrintableLiveRange);
        wrapper.register_configuration = config;
        let mut i = self.p();
        while !i.is_null() {
            wrapper.range = i;
            print_printable_live_range(os.cast(), wrapper.p()).shl(Some(endl_plain));
            if !with_children {
                break;
            }
            i = i.next();
        }
    }

    pub unsafe fn print(&self, with_children: bool) {
        self.print_register_configuration(RegisterConfiguration::default(), with_children);
    }

    pub unsafe fn register_from_bundle(&self, hint: Ptr<i32>) -> bool {
        let bundle = self.top_level().get_bundle();
        if bundle.is_null() || bundle.reg() == UNASSIGNED_REGISTER {
            return false;
        }
        *hint.m() = bundle.reg();
        true
    }

    pub unsafe fn update_bundle_register(&self, reg: i32) {
        let bundle = self.top_level().get_bundle();
        if bundle.is_null() || bundle.reg() != UNASSIGNED_REGISTER {
            return;
        }
        bundle.set_reg(reg);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpillMoveInsertionList {
    pub gap_index: i32,
    pub operand: Ptr<InstructionOperand>,
    pub next: Ptr<SpillMoveInsertionList>,
}

impl SpillMoveInsertionList {
    #[inline]
    pub unsafe fn new(gap_index: i32, operand: Ptr<InstructionOperand>, next: Ptr<Self>) -> Self {
        Self { gap_index, operand, next }
    }
}

impl TopLevelLiveRange {
    pub unsafe fn construct(&self, vreg: i32, rep: MachineRepresentation, zone: Ptr<Zone>) {
        LiveRange::construct(self, 0, rep, self.p());
        self.m().vreg = vreg;
        self.m().last_child_id = 0;
        self.m().spill_start_index = MAX_INT;
        self.m().spill_operand = Ptr::null();
        self.m().spill_move_insertion_locations = Ptr::null();
        self.m().bundle = Ptr::null();
        self.m().positions = UsePositionVector::new();
        self.m().children = ZoneVector::with_list(initializer_list::of(&[self.p().cast()]), zone);
        self.m().bits |= <BitField<SpillType, 24, 2>>::encode(SpillType::NoSpillType);
    }

    pub unsafe fn record_spill_location(&self, zone: Ptr<Zone>, gap_index: i32, operand: Ptr<InstructionOperand>) {
        rt::dcheck!(self.has_no_spill_type());
        self.m().spill_move_insertion_locations =
            zone.make(SpillMoveInsertionList::new(gap_index, operand, self.spill_move_insertion_locations));
    }

    /// Writes all moves from spill_move_insertion_locations to the schedule.
    pub unsafe fn commit_spill_moves(&self, data: Ptr<RegisterAllocationData>) {
        rt::dcheck!(self.has_spill_range());
        let sequence = data.code();
        let zone = sequence.zone();
        let op = self.get_spill_range_operand();
        let mut to_spill = self.spill_move_insertion_locations;
        while !to_spill.is_null() {
            let instr = sequence.instruction_at(to_spill.gap_index);
            let move_ = instr.get_or_create_parallel_move(GapPosition::START, zone);
            move_.add_move(to_spill.operand, op.base.base.p());
            instr.block().mark_needs_frame();
            to_spill = to_spill.next;
        }
    }

    /// Omits any moves from spill_move_insertion_locations that can be skipped.
    pub unsafe fn filter_spill_moves(&self, data: Ptr<RegisterAllocationData>) {
        rt::dcheck!(self.has_spill_range());
        let might_be_duplicated = self.has_slot_use() || self.spilled();
        let sequence = data.code();
        let op = self.get_spill_range_operand();
        let mut previous: Ptr<SpillMoveInsertionList> = Ptr::null();
        let mut to_spill = self.spill_move_insertion_locations;
        while !to_spill.is_null() {
            let instr = sequence.instruction_at(to_spill.gap_index);
            let move_ = instr.get_parallel_move_mut(GapPosition::START);
            // Skip insertion if it's possible that the move exists already as a
            // constraint move from a fixed output register to a slot.
            let mut found = false;
            if !move_.is_null() && (might_be_duplicated || self.has_preassigned_slot()) {
                for move_op in rt::values(move_.begin_mut(), move_.end_mut()) {
                    if move_op.is_eliminated() {
                        continue;
                    }
                    if move_op.source_mut().equals(to_spill.operand)
                        && move_op.destination_mut().equals(op.base.base.p())
                    {
                        found = true;
                        if self.has_preassigned_slot() {
                            move_op.eliminate();
                        }
                        break;
                    }
                }
            }
            if found || self.has_preassigned_slot() {
                // Remove the item from the list.
                if previous.is_null() {
                    self.m().spill_move_insertion_locations = to_spill.next;
                } else {
                    previous.m().next = to_spill.next;
                }
                // Even though this location doesn't need a spill instruction, the
                // block does require a frame.
                instr.block().mark_needs_frame();
            }
            previous = to_spill;
            to_spill = to_spill.next;
        }
    }

    pub unsafe fn set_spill_operand(&self, operand: Ptr<InstructionOperand>) {
        rt::dcheck!(self.has_no_spill_type());
        rt::dcheck!(!operand.is_unallocated() && !operand.is_immediate());
        self.set_spill_type(SpillType::SpillOperand);
        self.m().spill_operand = operand;
    }

    /// Spill range management.
    pub unsafe fn set_spill_range(&self, spill_range: Ptr<SpillRange>) {
        rt::dcheck!(!self.has_spill_operand());
        rt::dcheck!(!spill_range.is_null());
        self.set_spill_type(SpillType::SpillRange);
        *self.spill_range().m() = spill_range;
    }

    pub unsafe fn get_spill_range_operand(&self) -> AllocatedOperand {
        let spill_range = self.get_spill_range();
        let index = spill_range.assigned_slot();
        AllocatedOperand::new(LocationKind::STACK_SLOT, self.representation(), index)
    }

    /// Returns the child `LiveRange` covering the given position, or `nullptr`
    /// if no such range exists. Uses a binary search.
    pub unsafe fn get_child_covers(&self, pos: LifetimePosition) -> Ptr<LiveRange> {
        // DCHECK(!children.empty());
        // DCHECK_EQ(children.front(), this);
        // DCHECK_NULL(children.back()->next());
        let child_it = lower_bound_with_comp_2(
            self.children.begin_mut(),
            self.children.end_mut(),
            pos.p(),
            |range: Ptr<LiveRange>, pos: LifetimePosition| range.end().le(pos),
        );
        if child_it == self.children.end_mut() || !(*child_it).covers(pos) { Ptr::null() } else { *child_it }
    }

    /// Shorten the most recently added interval by setting a new start.
    pub unsafe fn shorten_to(&self, start: LifetimePosition) {
        rt::dcheck!(!LiveRange::is_empty(self));
        // DCHECK_LE(intervals.front().start(), start);
        self.set_start(start);
    }

    /// Set a new start for the most recently added interval, earlier or later.
    pub unsafe fn set_start(&self, start: LifetimePosition) {
        trace!(c"Set start of live range %d to [%d\n".p(), self.vreg(), start.value());
        rt::dcheck!(!LiveRange::is_empty(self));
        self.intervals.front_mut().set_start(start);
        self.m().start = start;
    }

    /// Add a new interval or a new use position to this live range.
    pub unsafe fn ensure_interval(&self, start: LifetimePosition, end: LifetimePosition, zone: Ptr<Zone>) {
        trace!(c"Ensure live range %d in interval [%d %d[\n".p(), self.vreg(), start.value(), end.value());
        rt::dcheck!(!LiveRange::is_empty(self));
        // Drop front intervals until intervals.front().start() > end.
        let mut new_end = end;
        while !self.intervals.empty() && self.intervals.front_mut().start().le(end) {
            if self.intervals.front_mut().end().gt(end) {
                new_end = self.intervals.front_mut().end();
            }
            self.intervals.pop_front();
        }
        self.intervals.push_front(zone, Ptr::to(&mut UseInterval::new(start, new_end)));
        self.m().current_interval = self.intervals.begin_mut();
        if self.end.lt(new_end) {
            self.m().end = new_end;
        }
        if self.start.gt(start) {
            self.m().start = start;
        }
    }

    pub unsafe fn add_use_interval(&self, start: LifetimePosition, end: LifetimePosition, zone: Ptr<Zone>) {
        trace!(c"Add to live range %d interval [%d %d[\n".p(), self.vreg(), start.value(), end.value());
        if self.intervals.empty() {
            self.intervals.push_front(zone, Ptr::to(&mut UseInterval::new(start, end)));
            self.m().start = start;
            self.m().end = end;
        } else {
            let first_interval = self.intervals.front_mut();
            if end.eq(first_interval.start()) {
                // Coalesce directly adjacent intervals.
                first_interval.set_start(start);
                self.m().start = start;
            } else if end.lt(first_interval.start()) {
                self.intervals.push_front(zone, Ptr::to(&mut UseInterval::new(start, end)));
                self.m().start = start;
            } else {
                // Order of instruction's processing (see process_instructions) guarantees
                // that each new use interval either precedes, intersects with or touches
                // the last added interval.
                // DCHECK(intervals.size() == 1 || end <= intervals.begin()[1].start());
                first_interval.set_start(*min(start.p(), Ptr::to(&mut first_interval.start())));
                first_interval.set_end(*max(end.p(), Ptr::to(&mut first_interval.end())));
                if self.start.gt(start) {
                    self.m().start = start;
                }
                if self.end.lt(end) {
                    self.m().end = end;
                }
            }
        }
        self.m().current_interval = self.intervals.begin_mut();
    }

    /// Adds many intervals at once, which are sorted and don't touch each other.
    /// For fixed ranges, which may keep {added} as their storage.
    pub unsafe fn add_use_intervals(&self, added: Vector<UseInterval>, zone: Ptr<Zone>) {
        if self.intervals.empty() {
            // Fixed live ranges never change, so all of them can have the same storage.
            rt::dcheck!(self.is_fixed());
            self.m().intervals = UseIntervalVector::with_elements(added);
        } else {
            // Merge both, and join intervals that intersect or touch.
            let result = Vector::with_data(
                zone.allocate_array::<UseInterval>(self.intervals.size().wrapping_add(added.size())),
                self.intervals.size().wrapping_add(added.size()),
            );
            let mut last: Ptr<UseInterval> = Ptr::null();
            let mut own = self.intervals.begin_mut();
            let mut other = added.begin();
            while own != self.intervals.end_mut() || other != added.end() {
                let next: Ptr<UseInterval> =
                    if other == added.end() || (own != self.intervals.end_mut() && own.start().le(other.start())) {
                        let v = own;
                        own = v.add(1);
                        v
                    } else {
                        let v = other;
                        other = v.add(1);
                        v
                    };
                if !last.is_null() && next.start().le(last.end()) {
                    last.set_end(*max(Ptr::to(&mut last.end()), Ptr::to(&mut next.end())));
                } else {
                    last = if last.is_null() { result.begin() } else { last.add(1) };
                    *last.m() = *next;
                }
            }
            self.m().intervals = UseIntervalVector::with_elements(vector_of_with_size(
                result.begin(),
                rt::ptr_diff(last.add(1), result.begin()) as usize,
            ));
        }
        self.m().start = self.intervals.front_mut().start();
        self.m().end = self.intervals.back().end();
        self.m().current_interval = self.intervals.begin_mut();
    }

    pub unsafe fn add_use_position(&self, use_pos: Ptr<UsePosition>, zone: Ptr<Zone>) {
        trace!(c"Add to live range %d use position %d\n".p(), self.vreg(), use_pos.pos().value());
        // Since we `process_instructions` in reverse, the `use_pos` is almost always
        // inserted at the front of `positions`, hence (i) use linear instead of
        // binary search and (ii) grow towards the `Front` exclusively on `insert`.
        let insert_it =
            find_if_ptr_ptr(self.positions.begin_mut(), self.positions.end_mut(), move |pos: Ptr<UsePosition>| {
                rt::zeroed!(UsePositionOrdering).call(use_pos, pos)
            });
        self.positions.insert::<{ GrowthDirection::Front as u32 }>(zone, insert_it, use_pos.p());
        self.m().positions_span = vector_of(self.positions.p());
        // We must not have child `LiveRange`s yet (e.g. from splitting), otherwise we
        // would have to adjust their `positions_span` as well.
        rt::dcheck!(self.next.is_null());
    }
}

pub unsafe fn print_printable_live_range(os: Ptr<ostream>, printable_range: Ptr<PrintableLiveRange>) -> Ptr<ostream> {
    let range = printable_range.range;
    print_str(
        print_str(print_str(os, c"Range: ".p()).shl_i32(range.top_level().vreg()), c":".p())
            .shl_i32(range.relative_id()),
        c" ".p(),
    );
    if range.top_level().is_phi() {
        print_str(os, c"phi ".p());
    }
    if range.top_level().is_loop_phi() {
        print_str(os, c"lphi ".p());
    }
    print_str(os, c"{".p()).shl(Some(endl_plain));
    let range_2 = range.positions();
    for use_pos in rt::values(range_2.begin(), range_2.end()) {
        if use_pos.has_operand() {
            print_str(
                print_lifetime_position(print_instruction_operand(os, use_pos.operand()), use_pos.pos()),
                c" ".p(),
            );
        }
    }
    os.shl(Some(endl_plain));
    let range_3 = range.intervals();
    for interval in rt::each(range_3.begin(), range_3.end()) {
        interval.pretty_print(os);
        os.shl(Some(endl_plain));
    }
    print_str(os, c"}".p());
    os
}

pub unsafe fn print_block_row(os: Ptr<ostream>, blocks: Ptr<InstructionBlocks>) {
    print_str(os, c"     ".p());
    for block in rt::values(blocks.begin(), blocks.end()) {
        let start_pos = LifetimePosition::gap_from_instruction_index(block.first_instruction_index());
        let end_pos = LifetimePosition::gap_from_instruction_index(block.last_instruction_index()).next_full_start();
        let length = end_pos.value().wrapping_sub(start_pos.value());
        let max_prefix_length: i32 = 32;
        rt::local!(buffer, [i8; 32]);
        let rpo_number = block.rpo_number().to_int();
        let deferred_marker: Ptr<i8> =
            if block.is_deferred() { c"(deferred)".p() } else { Ptr::new(rt::EMPTY.as_ptr()) };
        let max_prefix_length_2 = length.min(max_prefix_length);
        let prefix: i32 = rt::snprintf(
            buffer.cast::<i8>(),
            max_prefix_length_2 as usize,
            c"[-B%d-%s".p(),
            rt::va!(rpo_number, deferred_marker),
        );
        print_str(os, buffer.cast());
        let remaining = length.wrapping_sub(prefix.min(max_prefix_length_2)).wrapping_sub(1);
        for _ in 0..remaining {
            print_i8(os, b'-' as i8);
        }
        print_i8(os, b']' as i8);
    }
    print_i8(os, b'\n' as i8);
}

impl LinearScanAllocator {
    pub unsafe fn print_range_row(&self, os: Ptr<ostream>, toplevel: Ptr<TopLevelLiveRange>) {
        let mut position: i32 = 0;
        print_str(print___iom_t6(os, setw(3)).shl_i32(toplevel.vreg()), c": ".p());
        let kind_string: Ptr<i8> = match toplevel.spill_type() {
            SpillType::SpillRange => c"ss".p(),
            SpillType::SpillOperand => c"so".p(),
            SpillType::NoSpillType => c"s?".p(),
        };
        let mut range = toplevel.cast::<LiveRange>();
        while !range.is_null() {
            let range_2 = range.intervals();
            for interval in rt::each(range_2.begin(), range_2.end()) {
                let start = interval.start();
                let end = interval.end();
                check_ge!(start.value(), position, c"start.value() >= position");
                while start.value() > position {
                    print_i8(os, b' ' as i8);
                    position += 1;
                }
                let length = end.value().wrapping_sub(start.value());
                let max_prefix_length: i32 = 32;
                rt::local!(buffer, [i8; 32]);
                let max_prefix_length_2 = length.wrapping_add(1).min(max_prefix_length);
                let prefix: i32 = if range.spilled() {
                    rt::snprintf(buffer.cast::<i8>(), max_prefix_length_2 as usize, c"|%s".p(), rt::va!(kind_string))
                } else {
                    rt::snprintf(
                        buffer.cast::<i8>(),
                        max_prefix_length_2 as usize,
                        c"|%s".p(),
                        rt::va!(
                            self.register_name_machine_representation(
                                range.assigned_register(),
                                range.representation()
                            )
                        ),
                    )
                };
                print_str(os, buffer.cast());
                position = position.wrapping_add(prefix.min(max_prefix_length_2.wrapping_sub(1)));
                check_ge!(end.value(), position, c"end.value() >= position");
                let line_style: i8 = if range.spilled() { b'-' as i8 } else { b'=' as i8 };
                while end.value() > position {
                    print_i8(os, line_style);
                    position += 1;
                }
            }
            range = range.next();
        }
        print_i8(os, b'\n' as i8);
    }

    pub unsafe fn print_range_overview(&self) {
        rt::object!(os = ostringstream::construct());
        print_block_row(os.cast(), self.code().instruction_blocks());
        let range = self.data().fixed_live_ranges_mut();
        for toplevel in rt::values(range.begin_mut(), range.end_mut()) {
            if toplevel.is_null() {
                continue;
            }
            self.print_range_row(os.cast(), toplevel);
        }
        let mut rowcount: i32 = 0;
        let range_2 = self.data().live_ranges_mut();
        for toplevel in rt::values(range_2.begin_mut(), range_2.end_mut()) {
            if !self.can_process_range(toplevel.cast()) {
                continue;
            }
            let is = rowcount % 10 == 0;
            rowcount = rowcount.wrapping_add(1);
            if is {
                print_block_row(os.cast(), self.code().instruction_blocks());
            }
            self.print_range_row(os.cast(), toplevel);
        }
        rt::object!(string, t = os.str());
        printf(c"%s\n".p(), rt::va!(t.c_str()));
    }
}

impl SpillRange {
    pub unsafe fn construct(&self, parent: Ptr<TopLevelLiveRange>, zone: Ptr<Zone>) {
        self.m().ranges = ZoneVector::<Ptr<TopLevelLiveRange>>::new(zone);
        self.m().intervals = ZoneVector::<UseInterval>::new(zone);
        self.m().assigned_slot = Self::UNASSIGNED_SLOT;
        self.m().byte_width = byte_width_for_stack_slot(parent.representation());
        rt::dcheck!(!LiveRange::is_empty(&*parent));
        // Spill ranges are created for top level. This is so that, when merging
        // decisions are made, we consider the full extent of the virtual register,
        // and avoid clobbering it.
        let mut last_end = LifetimePosition::max_position();
        let mut range = parent.cast::<LiveRange>();
        while !range.is_null() {
            // Deep copy the `UseInterval`s, since the `LiveRange`s are subsequently
            // modified, so just storing those has correctness issues.
            let range_2 = range.intervals();
            for interval in rt::values(range_2.begin(), range_2.end()) {
                rt::dcheck!(LifetimePosition::max_position().ne(interval.start()));
                let can_coalesce = last_end.eq(interval.start());
                if can_coalesce {
                    self.intervals.back_mut().set_end(interval.end());
                } else {
                    self.intervals.push_back_copy(interval.p());
                }
                last_end = interval.end();
            }
            range = range.next();
        }
        self.ranges.push_back_copy(parent.p());
        parent.set_spill_range(self.p());
    }
}

/// Checks if the `UseInterval`s in `a` intersect with those in `b`.
/// Returns the two intervals that intersected, or `std::nullopt` if none did.
pub unsafe fn are_use_intervals_intersecting_vector(
    mut a: Vector<UseInterval>,
    mut b: Vector<UseInterval>,
) -> optional<pair<UseInterval, UseInterval>, OptionalMoveBaseUseInterval> {
    if a.empty() || b.empty() || a.back().end().le(b.front().start()) || b.back().end().le(a.front().start()) {
        return optional::new();
    }
    // `a` shall have less intervals then `b`.
    if a.size() > b.size() {
        swap_mut(a.p(), b.p());
    }
    let mut a_it = a.begin();
    // Advance `b` already to the interval that ends at or after `a_start`.
    let a_start = a.front().start();
    let mut b_it = lower_bound_with_comp_2(
        b.begin(),
        b.end(),
        a_start.p(),
        |interval: UseInterval, position: LifetimePosition| interval.end().lt(position),
    );
    while a_it != a.end() && b_it != b.end() {
        if a_it.end().le(b_it.start()) {
            a_it = a_it.add(1);
        } else if b_it.end().le(a_it.start()) {
            b_it = b_it.add(1);
        } else {
            return optional::<pair<UseInterval, UseInterval>, OptionalMoveBaseUseInterval>::from_value(make_pair_3(
                *a_it, *b_it,
            ));
        }
    }
    optional::new()
}

/// Used by `LiveRangeBundle`s and `SpillRange`s, hence allow passing different
/// containers of `UseInterval`s, as long as they can be converted to a
/// `base::Vector` (which is essentially just a memory span).
pub unsafe fn are_use_intervals_intersecting_use_interval(
    a: Ptr<ZoneVector<UseInterval>>,
    b: Ptr<ZoneVector<UseInterval>>,
) -> optional<pair<UseInterval, UseInterval>, OptionalMoveBaseUseInterval> {
    are_use_intervals_intersecting_vector(vector_of_zone_vector(a), vector_of_zone_vector(b))
}

pub unsafe fn are_use_intervals_intersecting_use_interval_vector(
    a: Ptr<ZoneVector<UseInterval>>,
    b: Ptr<UseIntervalVector>,
) -> optional<pair<UseInterval, UseInterval>, OptionalMoveBaseUseInterval> {
    are_use_intervals_intersecting_vector(vector_of_zone_vector(a), vector_of(b))
}

impl SpillRange {
    pub unsafe fn try_merge(&self, other: Ptr<Self>) -> bool {
        if self.has_slot() || other.has_slot() {
            return false;
        }
        if self.byte_width() != other.byte_width() {
            return false;
        }
        if are_use_intervals_intersecting_use_interval(self.intervals.p(), other.intervals.p()).to_bool() {
            return false;
        }
        // Merge vectors of `UseInterval`s.
        self.intervals.reserve(self.intervals.size().wrapping_add(other.intervals.size()));
        for interval in rt::values(other.intervals.begin_mut(), other.intervals.end_mut()) {
            let insert_it = lower_bound(self.intervals.begin_mut(), self.intervals.end_mut(), interval.p());
            // Since the intervals didn't intersect, they should also be unique.
            // DCHECK_IMPLIES(insert_it != intervals.end(), *insert_it != interval);
            self.intervals.insert_ptr(insert_it, 1, interval.p());
        }
        other.intervals.clear();
        // Merge vectors of `TopLevelLiveRange`s.
        for range in rt::values(other.ranges.begin_mut(), other.ranges.end_mut()) {
            rt::dcheck!(range.get_spill_range() == other);
            range.set_spill_range(self.p());
        }
        self.ranges.insert(self.ranges.end_mut(), other.ranges.begin_mut(), other.ranges.end_mut());
        other.ranges.clear();
        true
    }

    pub unsafe fn print(&self) {
        rt::object!(os = StdoutStream::construct());
        print_str(os.cast(), c"{".p()).shl(Some(endl_plain));
        for at_1 in rt::each(self.ranges.begin(), self.ranges.end()) {
            let range = *at_1;
            print_str(os.cast::<ostream>().shl_i32(range.vreg()), c" ".p());
        }
        os.cast::<ostream>().shl(Some(endl_plain));
        for interval in rt::each(self.intervals.begin(), self.intervals.end()) {
            interval.pretty_print(os.cast());
            os.cast::<ostream>().shl(Some(endl_plain));
        }
        print_str(os.cast(), c"}".p()).shl(Some(endl_plain));
    }
}

impl PhiMapValue {
    pub unsafe fn construct(&self, phi: Ptr<PhiInstruction>, block: Ptr<InstructionBlock>, zone: Ptr<Zone>) {
        self.m().phi = phi;
        self.m().block = block;
        self.m().incoming_operands = ZoneVector::<Ptr<InstructionOperand>>::new(zone);
        self.m().assigned_register = UNASSIGNED_REGISTER;
        self.incoming_operands.reserve(phi.operands().size());
    }

    pub unsafe fn add_operand(&self, operand: Ptr<InstructionOperand>) {
        self.incoming_operands.push_back_copy(operand.p());
    }

    pub unsafe fn commit_assignment(&self, assigned: Ptr<InstructionOperand>) {
        for operand in rt::values(self.incoming_operands.begin_mut(), self.incoming_operands.end_mut()) {
            InstructionOperand::replace_with(operand, assigned);
        }
    }
}

impl RegisterAllocationData {
    pub unsafe fn construct(
        &self,
        config: Ptr<RegisterConfiguration>,
        zone: Ptr<Zone>,
        frame: Ptr<Frame>,
        code: Ptr<InstructionSequence>,
        tick_counter: Ptr<TickCounter>,
        debug_name: Ptr<i8>,
    ) {
        self.m().allocation_zone = zone;
        self.m().frame = frame;
        self.m().code = code;
        self.m().debug_name = debug_name;
        self.m().config = config;
        self.phi_map.construct(self.allocation_zone());
        self.m().live_in_sets = ZoneVector::<Ptr<SparseBitVector>>::with_size_and_def(
            code.instruction_block_count() as usize,
            Ptr::null(),
            self.allocation_zone(),
        );
        self.m().live_out_sets = ZoneVector::<Ptr<SparseBitVector>>::with_size_and_def(
            code.instruction_block_count() as usize,
            Ptr::null(),
            self.allocation_zone(),
        );
        self.m().live_ranges = ZoneVector::<Ptr<TopLevelLiveRange>>::with_size_and_def(
            code.virtual_register_count() as usize,
            Ptr::null(),
            self.allocation_zone(),
        );
        self.m().fixed_live_ranges = ZoneVector::<Ptr<TopLevelLiveRange>>::with_size_and_def(
            Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER.wrapping_mul(self.config().num_general_registers()) as usize,
            Ptr::null(),
            self.allocation_zone(),
        );
        self.m().fixed_float_live_ranges = ZoneVector::<Ptr<TopLevelLiveRange>>::new(self.allocation_zone());
        self.m().fixed_double_live_ranges = ZoneVector::<Ptr<TopLevelLiveRange>>::with_size_and_def(
            Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER.wrapping_mul(self.config().num_double_registers()) as usize,
            Ptr::null(),
            self.allocation_zone(),
        );
        self.m().fixed_simd128_live_ranges = ZoneVector::<Ptr<TopLevelLiveRange>>::new(self.allocation_zone());
        self.m().delayed_references = ZoneVector::<DelayedReference>::new(self.allocation_zone());
        self.m().assigned_registers = Ptr::null();
        self.m().assigned_double_registers = Ptr::null();
        self.m().preassigned_slot_ranges = ZoneVector::<pair<Ptr<TopLevelLiveRange>, i32>>::new(zone);
        self.m().spill_state = ZoneVector::with_size_and_def_usize(
            code.instruction_block_count() as usize,
            Ptr::to(&mut ZoneVector::<Ptr<LiveRange>>::new(zone)),
            zone,
        );
        self.m().tick_counter = tick_counter;
        self.slot_for_const_range.construct(zone);
        if matches!(FP_ALIASING, AliasingKind::Combine) {
            self.fixed_float_live_ranges.resize_with_value(
                Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER.wrapping_mul(self.config().num_float_registers()) as usize,
                Ptr::to(&mut Ptr::null()),
            );
            self.fixed_simd128_live_ranges.resize_with_value(
                Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER.wrapping_mul(self.config().num_simd128_registers()) as usize,
                Ptr::to(&mut Ptr::null()),
            );
        } else if matches!(FP_ALIASING, AliasingKind::Independent) {
            self.fixed_simd128_live_ranges.resize_with_value(
                Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER.wrapping_mul(self.config().num_simd128_registers()) as usize,
                Ptr::to(&mut Ptr::null()),
            );
        }
        // Eagerly initialize live ranges to avoid repeated null checks.
        // DCHECK_EQ(code->virtual_register_count(), live_ranges.size());
        let mut i: i32 = 0;
        while i < code.virtual_register_count() {
            *self.live_ranges.index_mut(i as usize).m() = self.new_live_range(i, self.representation_for(i));
            i += 1;
        }
        self.m().assigned_registers =
            self.code_zone().make_bit_vector(self.config().num_general_registers(), self.code_zone());
        self.m().assigned_double_registers =
            self.code_zone().make_bit_vector(self.config().num_double_registers(), self.code_zone());
        self.m().fixed_register_use =
            self.code_zone().make_bit_vector(self.config().num_general_registers(), self.code_zone());
        self.m().fixed_fp_register_use =
            self.code_zone().make_bit_vector(self.config().num_double_registers(), self.code_zone());
        if matches!(FP_ALIASING, AliasingKind::Independent) {
            self.m().fixed_simd128_register_use =
                self.code_zone().make_bit_vector(self.config().num_simd128_registers(), self.code_zone());
        }
        self.frame().set_allocated_registers(self.assigned_registers);
        self.frame().set_allocated_double_registers(self.assigned_double_registers);
    }

    pub unsafe fn add_gap_move(
        &self,
        index: i32,
        position: GapPosition,
        from: Ptr<InstructionOperand>,
        to: Ptr<InstructionOperand>,
    ) -> Ptr<MoveOperands> {
        let instr = self.code().instruction_at(index);
        let moves = instr.get_or_create_parallel_move(position, self.code_zone());
        moves.add_move(from, to)
    }

    // DCHECK_LT(virtual_register, code()->virtual_register_count());
    pub unsafe fn representation_for(&self, virtual_register: i32) -> MachineRepresentation {
        self.code().get_representation(virtual_register)
    }

    pub unsafe fn get_live_range_for(&self, index: i32) -> Ptr<TopLevelLiveRange> {
        let result = *self.live_ranges_mut().index_mut(index as usize);
        rt::dcheck!(!result.is_null());
        rt::dcheck!(result.vreg() == index);
        result
    }

    /// Creates a new live range.
    pub unsafe fn new_live_range(&self, index: i32, rep: MachineRepresentation) -> Ptr<TopLevelLiveRange> {
        self.allocation_zone().make_top_level_live_range(index, rep, self.allocation_zone())
    }

    pub unsafe fn initialize_phi_map(
        &self,
        block: Ptr<InstructionBlock>,
        phi: Ptr<PhiInstruction>,
    ) -> Ptr<PhiMapValue> {
        let map_value = self.allocation_zone().make_phi_map_value(phi, block, self.allocation_zone());
        self.phi_map.insert(Ptr::to(&mut make_pair::<i32, Ptr<Ptr<PhiMapValue>>, _, _, i32, Ptr<PhiMapValue>>(
            phi.virtual_register(),
            map_value,
        )));
        // DCHECK(res.second);
        map_value
    }

    pub unsafe fn get_phi_map_value_for(&self, virtual_register: i32) -> Ptr<PhiMapValue> {
        let it = self.phi_map.find_mut(virtual_register.p());
        // DCHECK(it != phi_map.end());
        it.arrow().second
    }

    pub unsafe fn get_phi_map_value_for_top_level_live_range(
        &self,
        top_range: Ptr<TopLevelLiveRange>,
    ) -> Ptr<PhiMapValue> {
        self.get_phi_map_value_for(top_range.vreg())
    }

    pub unsafe fn exists_use_without_definition(&self) -> bool {
        let mut found = false;
        let range_2 = *self.live_in_sets().index_mut(0);
        let begin = range_2.begin();
        let end = range_2.end();
        while begin.ne(end) {
            let operand_index = begin.deref();
            found = true;
            printf(c"Register allocator error: live v%d reached first block.\n".p(), rt::va!(operand_index));
            let range = self.get_live_range_for(operand_index).cast::<LiveRange>();
            printf(
                c"  (first use is at position %d in instruction %d)\n".p(),
                rt::va!(
                    (*range.positions().front()).pos().value(),
                    (*range.positions().front()).pos().to_instruction_index()
                ),
            );
            if self.debug_name().is_null() {
                printf(c"\n".p(), rt::va!());
            } else {
                printf(c"  (function: %s)\n".p(), rt::va!(self.debug_name()));
            }
            begin.inc();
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
    pub unsafe fn ranges_defined_in_deferred_stay_in_deferred(&self) -> bool {
        let live_ranges_size = self.live_ranges_mut().size();
        let range_2 = self.live_ranges_mut();
        for at_1 in rt::each(range_2.begin_mut(), range_2.end_mut()) {
            let range = *at_1;
            // TODO(neis): crbug.com/831822
            let _cmp = live_ranges_size == self.live_ranges_mut().size();
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == live_ranges().size()");
            rt::dcheck!(!range.is_null());
            if range.is_empty()
                || !self.code().get_instruction_block(range.start().to_instruction_index()).is_deferred()
            {
                continue;
            }
            let range_3 = range.intervals();
            for interval in rt::each(range_3.begin(), range_3.end()) {
                let first = interval.first_gap_index();
                let last = interval.last_gap_index();
                let mut instr = first;
                while instr <= last {
                    let block = self.code().get_instruction_block(instr);
                    if !block.is_deferred() {
                        return false;
                    }
                    instr = block.last_instruction_index().wrapping_add(1);
                }
            }
        }
        true
    }

    // DCHECK(range->has_no_spill_type());
    pub unsafe fn assign_spill_range_to_live_range(&self, range: Ptr<TopLevelLiveRange>) -> Ptr<SpillRange> {
        self.allocation_zone().make_spill_range(range, self.allocation_zone())
    }

    pub unsafe fn mark_fixed_use(&self, rep: MachineRepresentation, index: i32) {
        match rep {
            MachineRepresentation::Float16
            | MachineRepresentation::Float32
            | MachineRepresentation::Simd128
            | MachineRepresentation::Simd256 => {
                if matches!(FP_ALIASING, AliasingKind::Overlap) {
                    (*self.fixed_fp_register_use).add(index);
                } else if matches!(FP_ALIASING, AliasingKind::Independent) {
                    if matches!(rep, MachineRepresentation::Float16 | MachineRepresentation::Float32) {
                        (*self.fixed_fp_register_use).add(index);
                    } else {
                        (*self.fixed_simd128_register_use).add(index);
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases =
                        self.config().get_aliases(rep, index, MachineRepresentation::Float64, alias_base_index.p());
                    rt::dcheck!(aliases > 0 || (aliases == 0 && alias_base_index == -1));
                    while {
                        let v = aliases;
                        aliases = v.wrapping_sub(1);
                        v
                    } != 0
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        (*self.fixed_fp_register_use).add(aliased_reg);
                    }
                }
            }
            MachineRepresentation::Float64 => {
                (*self.fixed_fp_register_use).add(index);
            }
            _ => {
                rt::dcheck!(!is_floating_point(rep));
                (*self.fixed_register_use).add(index);
            }
        }
    }

    pub unsafe fn has_fixed_use(&self, rep: MachineRepresentation, index: i32) -> bool {
        match rep {
            MachineRepresentation::Float16
            | MachineRepresentation::Float32
            | MachineRepresentation::Simd128
            | MachineRepresentation::Simd256 => {
                if matches!(FP_ALIASING, AliasingKind::Overlap) {
                    self.fixed_fp_register_use.contains(index)
                } else if matches!(FP_ALIASING, AliasingKind::Independent) {
                    if matches!(rep, MachineRepresentation::Float16 | MachineRepresentation::Float32) {
                        self.fixed_fp_register_use.contains(index)
                    } else {
                        self.fixed_simd128_register_use.contains(index)
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases =
                        self.config().get_aliases(rep, index, MachineRepresentation::Float64, alias_base_index.p());
                    rt::dcheck!(aliases > 0 || (aliases == 0 && alias_base_index == -1));
                    let mut result = false;
                    while {
                        let v = aliases;
                        aliases = v.wrapping_sub(1);
                        v
                    } != 0
                        && !result
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        result |= self.fixed_fp_register_use.contains(aliased_reg);
                    }
                    result
                }
            }
            MachineRepresentation::Float64 => self.fixed_fp_register_use.contains(index),
            // DCHECK(!is_floating_point(rep));
            _ => self.fixed_register_use.contains(index),
        }
    }

    pub unsafe fn mark_allocated(&self, rep: MachineRepresentation, index: i32) {
        match rep {
            MachineRepresentation::Float16
            | MachineRepresentation::Float32
            | MachineRepresentation::Simd128
            | MachineRepresentation::Simd256 => {
                if matches!(FP_ALIASING, AliasingKind::Overlap) {
                    (*self.assigned_double_registers).add(index);
                } else if matches!(FP_ALIASING, AliasingKind::Independent) {
                    if matches!(rep, MachineRepresentation::Float16 | MachineRepresentation::Float32) {
                        (*self.assigned_double_registers).add(index);
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases =
                        self.config().get_aliases(rep, index, MachineRepresentation::Float64, alias_base_index.p());
                    rt::dcheck!(aliases > 0 || (aliases == 0 && alias_base_index == -1));
                    while {
                        let v = aliases;
                        aliases = v.wrapping_sub(1);
                        v
                    } != 0
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        (*self.assigned_double_registers).add(aliased_reg);
                    }
                }
            }
            MachineRepresentation::Float64 => {
                (*self.assigned_double_registers).add(index);
            }
            _ => {
                rt::dcheck!(!is_floating_point(rep));
                (*self.assigned_registers).add(index);
            }
        }
    }

    pub unsafe fn is_block_boundary(&self, pos: LifetimePosition) -> bool {
        pos.is_full_start()
            && (pos.to_instruction_index() as usize == self.code().instructions().size()
                || self.code().get_instruction_block(pos.to_instruction_index()).code_start()
                    == pos.to_instruction_index())
    }
}

impl ConstraintBuilder {
    pub unsafe fn construct(&self, data: Ptr<RegisterAllocationData>) { self.m().data = data; }

    pub unsafe fn allocate_fixed(
        &self,
        operand: Ptr<UnallocatedOperand>,
        pos: i32,
        is_tagged: bool,
        is_input: bool,
        is_output: bool,
    ) {
        trace!(c"Allocating fixed reg for op %d\n".p(), operand.virtual_register());
        rt::dcheck!(operand.has_fixed_policy());
        let mut rep = InstructionSequence::default_representation();
        let virtual_register = operand.virtual_register();
        if virtual_register != InstructionOperand::INVALID_VIRTUAL_REGISTER {
            rep = self.data().representation_for(virtual_register);
        }
        let mut allocated: InstructionOperand = if operand.has_fixed_slot_policy() {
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
            AllocatedOperand::new(LocationKind::STACK_SLOT, rep, operand.fixed_slot_index()).base.base
        } else if operand.has_fixed_register_policy() {
            AllocatedOperand::new(LocationKind::REGISTER, rep, operand.fixed_register_index()).base.base
        } else if operand.has_fixed_fp_register_policy() {
            if !matches!(rep, MachineRepresentation::Float16 | MachineRepresentation::Float32) {
                if !matches!(rep, MachineRepresentation::Float64) {
                    if matches!(rep, MachineRepresentation::Simd128) {
                        // DCHECK_IMPLIES(is_input || is_output,
                        //     data()->config()->IsAllocatableSimd128Code(operand->fixed_register_index()));
                        // The ExtractF128 node with lane 0 to Simd128 maybe elided as alias to
                        // the corresponding Simd256 ymm register on x64.
                    } else if !matches!(rep, MachineRepresentation::Simd256) {
                        unreachable!();
                    }
                }
            }
            AllocatedOperand::new(LocationKind::REGISTER, rep, operand.fixed_register_index()).base.base
        } else {
            unreachable!()
        };
        if is_input && allocated.is_any_register() {
            self.data().mark_fixed_use(rep, operand.fixed_register_index());
        }
        InstructionOperand::replace_with(operand.cast(), allocated.p());
        if is_tagged {
            trace!(c"Fixed reg is tagged at %d\n".p(), pos);
            let instr = self.code().instruction_at(pos);
            if instr.has_reference_map() {
                instr.reference_map().record_reference(AllocatedOperand::cast_mut(operand.cast()));
            }
        }
    }

    /// Phase 1 : insert moves to account for fixed register operands.
    pub unsafe fn meet_register_constraints(&self) {
        let range = self.code().instruction_blocks();
        for block in rt::values(range.begin(), range.end()) {
            self.data.tick_counter().tick_and_maybe_enter_safepoint();
            self.meet_register_constraints_with_block(block);
        }
    }

    pub unsafe fn meet_register_constraints_with_block(&self, block: Ptr<InstructionBlock>) {
        let start = block.first_instruction_index();
        let end = block.last_instruction_index();
        rt::dcheck!(-1 != start);
        let mut i = start;
        while i <= end {
            self.meet_constraints_before(i);
            if i != end {
                self.meet_constraints_after(i);
            }
            i = i.wrapping_add(1);
        }
        // Meet register constraints for the instruction in the end.
        self.meet_register_constraints_for_last_instruction_in_block(block);
    }

    pub unsafe fn meet_register_constraints_for_last_instruction_in_block(&self, block: Ptr<InstructionBlock>) {
        let end = block.last_instruction_index();
        let last_instruction = self.code().instruction_at(end);
        let mut i: usize = 0;
        while i < last_instruction.output_count() {
            let output_operand = last_instruction.output_at_mut(i);
            rt::dcheck!(!output_operand.is_constant());
            let output = UnallocatedOperand::cast_mut(output_operand);
            let output_vreg = output.virtual_register();
            let range = self.data().get_live_range_for(output_vreg);
            let mut assigned = false;
            if output.has_fixed_policy() {
                self.allocate_fixed(output, -1, false, false, true);
                // This value is produced on the stack, we never need to spill it.
                if output.is_stack_slot() {
                    rt::dcheck!(
                        LocationOperand::cast_mut(output.cast()).index() < self.data().frame().get_spill_slot_count()
                    );
                    range.set_spill_operand(LocationOperand::cast_mut(output.cast()).cast());
                    range.set_spill_start_index(end);
                    assigned = true;
                }
                let range_2 = block.successors();
                for succ in rt::each(range_2.begin(), range_2.end()) {
                    let successor = self.code().instruction_block_at_mut(*succ);
                    rt::dcheck!(1 == successor.predecessor_count());
                    let gap_index = successor.first_instruction_index();
                    // Create an unconstrained operand for the same virtual register
                    // and insert a gap move from the fixed output to the operand.
                    let output_copy = UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, output_vreg);
                    self.data().add_gap_move(gap_index, GapPosition::START, output.cast(), output_copy.base.p());
                }
            }
            if !assigned {
                let range_2 = block.successors();
                for succ in rt::each(range_2.begin(), range_2.end()) {
                    let successor = self.code().instruction_block_at_mut(*succ);
                    rt::dcheck!(1 == successor.predecessor_count());
                    let gap_index = successor.first_instruction_index();
                    range.record_spill_location(self.allocation_zone(), gap_index, output.cast());
                    range.set_spill_start_index(gap_index);
                }
            }
            i += 1;
        }
    }

    pub unsafe fn meet_constraints_after(&self, instr_index: i32) {
        let first = self.code().instruction_at(instr_index);
        // Handle fixed temporaries.
        let mut i: usize = 0;
        while i < first.temp_count() {
            let temp = UnallocatedOperand::cast_mut(first.temp_at_mut(i));
            if temp.has_fixed_policy() {
                self.allocate_fixed(temp, instr_index, false, false, false);
            }
            i += 1;
        }
        // Handle constant/fixed output operands.
        let mut i: usize = 0;
        while i < first.output_count() {
            'next: {
                let output = first.output_at_mut(i);
                if output.is_constant() {
                    let output_vreg = ConstantOperand::cast_mut(output).virtual_register();
                    let range = self.data().get_live_range_for(output_vreg);
                    range.set_spill_start_index(instr_index.wrapping_add(1));
                    range.set_spill_operand(output);
                    break 'next;
                }
                let first_output = UnallocatedOperand::cast_mut(output);
                let range = self.data().get_live_range_for(first_output.virtual_register());
                let mut assigned = false;
                if first_output.has_fixed_policy() {
                    let output_vreg = first_output.virtual_register();
                    let output_copy = UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, output_vreg);
                    let is_tagged = self.code().is_reference(output_vreg);
                    if first_output.has_secondary_storage() {
                        range.mark_has_preassigned_slot();
                        self.data().preassigned_slot_ranges().push_back(Ptr::to(&mut make_pair::<
                            Ptr<Ptr<TopLevelLiveRange>>,
                            i32,
                            _,
                            _,
                            Ptr<TopLevelLiveRange>,
                            i32,
                        >(
                            range,
                            first_output.get_secondary_storage(),
                        )));
                    }
                    self.allocate_fixed(first_output, instr_index, is_tagged, false, true);
                    // This value is produced on the stack, we never need to spill it.
                    if first_output.is_stack_slot() {
                        rt::dcheck!(
                            LocationOperand::cast_mut(first_output.cast()).index()
                                < self.data().frame().get_total_frame_slot_count()
                        );
                        range.set_spill_operand(LocationOperand::cast_mut(first_output.cast()).cast());
                        range.set_spill_start_index(instr_index.wrapping_add(1));
                        assigned = true;
                    }
                    self.data().add_gap_move(
                        instr_index.wrapping_add(1),
                        GapPosition::START,
                        first_output.cast(),
                        output_copy.base.p(),
                    );
                }
                // Make sure we add a gap move for spilling (if we have not done
                // so already).
                if !assigned {
                    range.record_spill_location(
                        self.allocation_zone(),
                        instr_index.wrapping_add(1),
                        first_output.cast(),
                    );
                    range.set_spill_start_index(instr_index.wrapping_add(1));
                }
            }
            i += 1;
        }
    }

    pub unsafe fn meet_constraints_before(&self, instr_index: i32) {
        let second = self.code().instruction_at(instr_index);
        // Handle fixed input operands of second instruction.
        let mut spilled_consts: Ptr<ZoneVector<Ptr<TopLevelLiveRange>>> = Ptr::null();
        let mut i: usize = 0;
        while i < second.input_count() {
            'next: {
                let input = second.input_at_mut(i);
                if input.is_immediate() {
                    // Ignore immediates.
                    break 'next;
                }
                let cur_input = UnallocatedOperand::cast_mut(input);
                if cur_input.has_slot_policy() {
                    let mut range = self.data().get_live_range_for(cur_input.virtual_register());
                    if range.has_spill_operand() && range.get_spill_operand().is_constant() {
                        let mut already_spilled = false;
                        if spilled_consts.is_null() {
                            spilled_consts = self
                                .allocation_zone()
                                .make(ZoneVector::<Ptr<TopLevelLiveRange>>::new(self.allocation_zone()));
                        } else {
                            let mut it = find::<_, _, *mut TopLevelLiveRange>(
                                spilled_consts.begin_mut(),
                                spilled_consts.end_mut(),
                                range.p(),
                            );
                            already_spilled = it != spilled_consts.end_mut();
                        }
                        let mut it = self.data().slot_for_const_range().find_mut(range.p());
                        if map::eq(it, self.data().slot_for_const_range().end_mut()) {
                            rt::dcheck!(!already_spilled);
                            let width = byte_width_for_stack_slot(range.representation());
                            let index = self.data().frame().allocate_spill_slot(width, 0, false);
                            let mut slot = AllocatedOperand::make(
                                self.allocation_zone(),
                                LocationKind::STACK_SLOT,
                                range.representation(),
                                index,
                            );
                            it = self.data().slot_for_const_range().emplace_ref(range.p(), slot.p()).first;
                        }
                        if !already_spilled {
                            let mut slot = it.arrow().second;
                            let input_vreg = cur_input.virtual_register();
                            let input_copy =
                                UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, input_vreg);
                            // Spill at every use position for simplicity, this case is very rare.
                            self.data().add_gap_move(
                                instr_index,
                                GapPosition::END,
                                input_copy.base.p(),
                                slot.base.base.p(),
                            );
                            if second.has_reference_map() && self.code().is_reference(input_vreg) {
                                second.reference_map().record_reference(slot);
                            }
                            spilled_consts.push_back_copy(range.p());
                        }
                    }
                }
                if cur_input.has_fixed_policy() {
                    let input_vreg = cur_input.virtual_register();
                    let input_copy = UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, input_vreg);
                    let is_tagged = self.code().is_reference(input_vreg);
                    self.allocate_fixed(cur_input, instr_index, is_tagged, true, false);
                    self.data().add_gap_move(instr_index, GapPosition::END, input_copy.base.p(), cur_input.cast());
                }
            }
            i += 1;
        }
        // Handle "output same as input" for second instruction.
        let mut i: usize = 0;
        while i < second.output_count() {
            'next: {
                let output = second.output_at_mut(i);
                if !output.is_unallocated() {
                    break 'next;
                }
                let second_output = UnallocatedOperand::cast_mut(output);
                if !second_output.has_same_as_input_policy() {
                    break 'next;
                }
                let cur_input = UnallocatedOperand::cast_mut(second.input_at_mut(second_output.input_index() as usize));
                let output_vreg = second_output.virtual_register();
                let input_vreg = cur_input.virtual_register();
                let input_copy = UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, input_vreg);
                *cur_input.m() = UnallocatedOperand::with_other(*cur_input, second_output.virtual_register());
                let gap_move =
                    self.data().add_gap_move(instr_index, GapPosition::END, input_copy.base.p(), cur_input.cast());
                rt::dcheck!(!gap_move.is_null());
                if matches!(FlagsModeField::decode(second.opcode()), FlagsMode::Flags_deoptimize) {
                    // Where the frame state doesn't need the input after the instruction, the
                    // deoptimization exit restores it from the output, in the same place.
                    let mut j = <BitField<i32, 25, 7>>::decode::<
                        { <BitField<i32, 25, 7>>::MASK_I32 },
                        { BIT_FIELD_SHIFT_25 },
                    >(second.opcode()) as usize;
                    while j < second.input_count() {
                        'next2: {
                            if !second.input_at_mut(j).is_unallocated() {
                                break 'next2;
                            }
                            let operand = UnallocatedOperand::cast_mut(second.input_at_mut(j));
                            if operand.virtual_register() == input_vreg && operand.is_used_at_start() {
                                *operand.m() = UnallocatedOperand::with_other(*operand, output_vreg);
                            }
                        }
                        j += 1;
                    }
                }
                if self.code().is_reference(input_vreg) && !self.code().is_reference(output_vreg) {
                    if second.has_reference_map() {
                        let delayed_reference =
                            DelayedReference { map: second.reference_map(), operand: gap_move.source_mut() };
                        self.data().delayed_references().push_back_copy(delayed_reference.p());
                    }
                }
            }
            i += 1;
        }
    }

    /// Phase 2: deconstruct SSA by inserting moves in successors and the headers
    /// of blocks containing phis.
    pub unsafe fn resolve_phis(&self) {
        // Process the blocks in reverse order.
        let range = reversed_instruction_blocks(self.code().instruction_blocks());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let block = *begin.deref();
            self.data.tick_counter().tick_and_maybe_enter_safepoint();
            self.resolve_phis_with_block(block);
            begin.inc();
        }
    }

    pub unsafe fn resolve_phis_with_block(&self, block: Ptr<InstructionBlock>) {
        let range = block.phis();
        for phi in rt::values(range.begin(), range.end()) {
            let phi_vreg = phi.virtual_register();
            let map_value = self.data().initialize_phi_map(block, phi);
            let output = phi.output_mut();
            // Map the destination operands, so the commitment phase can find them.
            let mut i: usize = 0;
            while i < phi.operands().size() {
                let cur_block = self.code().instruction_block_at_mut(*block.predecessors().index(i));
                let input = UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, *phi.operands().index(i));
                let move_ = self.data().add_gap_move(
                    cur_block.last_instruction_index(),
                    GapPosition::END,
                    input.base.p(),
                    output,
                );
                map_value.add_operand(move_.destination_mut());
                rt::dcheck!(!self.code().instruction_at(cur_block.last_instruction_index()).has_reference_map());
                i += 1;
            }
            let live_range = self.data().get_live_range_for(phi_vreg);
            let gap_index = block.first_instruction_index();
            live_range.record_spill_location(self.allocation_zone(), gap_index, output);
            live_range.set_spill_start_index(gap_index);
            // We use the phi-ness of some nodes in some later heuristics.
            live_range.set_is_phi(true);
            live_range.set_is_loop_phi(block.is_loop_header());
        }
    }
}

impl LiveRangeBuilder {
    pub unsafe fn construct(&self, data: Ptr<RegisterAllocationData>, local_zone: Ptr<Zone>) {
        self.m().data = data;
        self.phi_hints.construct(local_zone);
        self.m().clobbers = [ZoneVector::<UseInterval>::new(local_zone), ZoneVector::<UseInterval>::new(local_zone)];
    }

    pub unsafe fn compute_live_out(
        block: Ptr<InstructionBlock>,
        data: Ptr<RegisterAllocationData>,
    ) -> Ptr<SparseBitVector> {
        let block_index = block.rpo_number().to_size();
        let mut live_out = *data.live_out_sets().index_mut(block_index);
        if live_out.is_null() {
            // Compute live out for the given block, except not including backward
            // successor edges.
            let zone = data.allocation_zone();
            let code = data.code();
            live_out = zone.make(SparseBitVector::new(zone));
            // Process all successor blocks.
            let range = block.successors();
            for succ in rt::each(range.begin(), range.end()) {
                // Add values live on entry to the successor.
                if (*succ).le(block.rpo_number()) {
                    continue;
                }
                let live_in = *data.live_in_sets().index_mut(succ.to_size());
                if !live_in.is_null() {
                    live_out.union_(live_in);
                }
                // All phi input operands corresponding to this successor edge are live
                // out from this block.
                let successor = code.instruction_block_at(*succ);
                let index = successor.predecessor_index_of(block.rpo_number());
                rt::dcheck!(index < successor.predecessor_count());
                let range_2 = successor.phis();
                for phi in rt::values(range_2.begin(), range_2.end()) {
                    (*live_out).add(*phi.operands().index(index));
                }
            }
            *data.live_out_sets().index_mut(block_index).m() = live_out;
        }
        live_out
    }

    /// Liveness analysis support.
    pub unsafe fn add_initial_intervals(&self, block: Ptr<InstructionBlock>, live_out: Ptr<SparseBitVector>) {
        // Each live_out value is live for the entire block. The first interval of
        // those that are live at the start of the next block, too, reaches to that
        // position, and grows by this block. Most values live through many blocks,
        // so this isn't written down for each block, but when the value isn't live
        // any more (here), or when an instruction uses or defines it ({Use} and
        // {Define}).
        let start = LifetimePosition::gap_from_instruction_index(block.first_instruction_index());
        let end = LifetimePosition::instruction_from_instruction_index(block.last_instruction_index()).next_start();
        let add_interval = move |vreg: i32| {
            self.data().get_live_range_for(vreg).add_use_interval(start, end, self.allocation_zone());
        };
        let next_block = block.rpo_number().to_size().wrapping_add(1);
        if next_block == self.live_in_sets().size() {
            let begin = live_out.begin();
            let end_2 = live_out.end();
            while begin.ne(end_2) {
                let vreg = begin.deref();
                add_interval(vreg);
                begin.inc();
            }
            return;
        }
        let next_live_in = *self.live_in_sets().index_mut(next_block);
        SparseBitVector::for_each_in_difference(next_live_in, live_out, move |vreg: i32| {
            self.data().get_live_range_for(vreg).set_start(end);
        });
        SparseBitVector::for_each_in_difference(live_out, next_live_in, add_interval);
    }

    /// A call uses all allocatable registers. Their fixed ranges get the calls at
    /// the end, all at once. Most of them have no other intervals.
    pub unsafe fn add_clobbers_to_fixed_ranges(&self) {
        let mut t = rt::room!([bool; 2]);
        *t.p().cast::<bool>().m() = false;
        *t.p().cast::<bool>().add(1).m() = true;
        let range_2 = initializer_list::<bool>::of(t.p().raw());
        for in_deferred in rt::values(range_2.begin(), range_2.end()) {
            if self.clobbers.p().cast::<ZoneVector<UseInterval>>().offset(in_deferred as isize).empty() {
                continue;
            }
            // The calls were found from the last to the first.
            let clobbers = self.allocation_zone().clone_vector::<UseInterval>(vector_of(
                self.clobbers.p().cast::<ZoneVector<UseInterval>>().offset(in_deferred as isize),
            ));
            reverse(clobbers.begin(), clobbers.end());
            let add_to = move |range: Ptr<TopLevelLiveRange>| {
                range.add_use_intervals(clobbers, self.allocation_zone());
            };
            let mut i: i32 = 0;
            while i < self.config().num_allocatable_general_registers() {
                let code = self.config().get_allocatable_general_code(i);
                add_to(self.fixed_live_range_for(code, in_deferred));
                i += 1;
            }
            let mut i: i32 = 0;
            while i < self.config().num_allocatable_double_registers() {
                let code = self.config().get_allocatable_double_code(i);
                add_to(self.fixed_fp_live_range_for(code, MachineRepresentation::Float64, in_deferred));
                i += 1;
            }
            // Clobber fixed float registers on archs with non-simple aliasing.
            let mask = self.data().code().representation_mask();
            if matches!(FP_ALIASING, AliasingKind::Combine) {
                if (mask & FLOAT32_BIT) != 0 {
                    let mut i: i32 = 0;
                    while i < self.config().num_allocatable_float_registers() {
                        let code = self.config().get_allocatable_float_code(i);
                        add_to(self.fixed_fp_live_range_for(code, MachineRepresentation::Float32, in_deferred));
                        i += 1;
                    }
                }
                if (mask & SIMD128_BIT) != 0 {
                    let mut i: i32 = 0;
                    while i < self.config().num_allocatable_simd128_registers() {
                        let code = self.config().get_allocatable_simd128_code(i);
                        add_to(self.fixed_fp_live_range_for(code, MachineRepresentation::Simd128, in_deferred));
                        i += 1;
                    }
                }
            } else if matches!(FP_ALIASING, AliasingKind::Independent) {
                if (mask & SIMD128_BIT) != 0 {
                    let mut i: i32 = 0;
                    while i < self.config().num_allocatable_simd128_registers() {
                        let code = self.config().get_allocatable_simd128_code(i);
                        add_to(self.fixed_simd128_live_range_for(code, in_deferred));
                        i += 1;
                    }
                }
            }
        }
    }

    pub unsafe fn fixed_fp_live_range_id(&self, index: i32, rep: MachineRepresentation) -> i32 {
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
                            result = result.wrapping_sub(
                                Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER
                                    .wrapping_mul(self.config().num_simd128_registers()),
                            );
                        }
                        result = result.wrapping_sub(
                            Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER.wrapping_mul(self.config().num_float_registers()),
                        );
                    }
                    result = result.wrapping_sub(
                        Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER.wrapping_mul(self.config().num_double_registers()),
                    );
                }
                result = result.wrapping_sub(
                    Self::NUMBER_OF_FIXED_RANGES_PER_REGISTER.wrapping_mul(self.config().num_general_registers()),
                );
            }
            _ => {
                unreachable!();
            }
        }
        result
    }

    pub unsafe fn fixed_live_range_for(&self, index: i32, in_deferred: bool) -> Ptr<TopLevelLiveRange> {
        let offset: i32 = if in_deferred { self.config().num_general_registers() } else { 0 };
        rt::dcheck!(index < self.config().num_general_registers());
        let mut result = *self.data().fixed_live_ranges_mut().index_mut(offset.wrapping_add(index) as usize);
        if result.is_null() {
            let rep = InstructionSequence::default_representation();
            result = self.data().new_live_range(Self::fixed_live_range_id(offset.wrapping_add(index)), rep);
            rt::dcheck!(result.is_fixed());
            result.set_assigned_register(index);
            self.data().mark_allocated(rep, index);
            if in_deferred {
                result.set_deferred_fixed();
            }
            *self.data().fixed_live_ranges_mut().index_mut(offset.wrapping_add(index) as usize).m() = result;
        }
        result
    }

    pub unsafe fn fixed_fp_live_range_for(
        &self,
        index: i32,
        rep: MachineRepresentation,
        in_deferred: bool,
    ) -> Ptr<TopLevelLiveRange> {
        let mut num_regs = self.config().num_double_registers();
        let mut live_ranges = self.data().fixed_double_live_ranges_mut();
        if matches!(FP_ALIASING, AliasingKind::Combine) {
            match rep {
                MachineRepresentation::Float16 | MachineRepresentation::Float32 => {
                    num_regs = self.config().num_float_registers();
                    live_ranges = self.data().fixed_float_live_ranges();
                }
                MachineRepresentation::Simd128 => {
                    num_regs = self.config().num_simd128_registers();
                    live_ranges = self.data().fixed_simd128_live_ranges();
                }
                _ => {}
            }
        }
        let offset: i32 = if in_deferred { num_regs } else { 0 };
        rt::dcheck!(index < num_regs);
        let mut result = *live_ranges.index_mut(offset.wrapping_add(index) as usize);
        if result.is_null() {
            result = self.data().new_live_range(self.fixed_fp_live_range_id(offset.wrapping_add(index), rep), rep);
            rt::dcheck!(result.is_fixed());
            result.set_assigned_register(index);
            self.data().mark_allocated(rep, index);
            if in_deferred {
                result.set_deferred_fixed();
            }
            *live_ranges.index_mut(offset.wrapping_add(index) as usize).m() = result;
        }
        result
    }

    pub unsafe fn fixed_simd128_live_range_for(&self, index: i32, in_deferred: bool) -> Ptr<TopLevelLiveRange> {
        rt::dcheck!(matches!(FP_ALIASING, AliasingKind::Independent));
        let num_regs = self.config().num_simd128_registers();
        let live_ranges = self.data().fixed_simd128_live_ranges();
        let offset: i32 = if in_deferred { num_regs } else { 0 };
        rt::dcheck!(index < num_regs);
        let mut result = *live_ranges.index_mut(offset.wrapping_add(index) as usize);
        if result.is_null() {
            result = self.data().new_live_range(
                self.fixed_fp_live_range_id(offset.wrapping_add(index), MachineRepresentation::Simd128),
                MachineRepresentation::Simd128,
            );
            rt::dcheck!(result.is_fixed());
            result.set_assigned_register(index);
            self.data().mark_allocated(MachineRepresentation::Simd128, index);
            if in_deferred {
                result.set_deferred_fixed();
            }
            *live_ranges.index_mut(offset.wrapping_add(index) as usize).m() = result;
        }
        result
    }

    pub unsafe fn live_range_for(&self, operand: Ptr<InstructionOperand>, in_deferred: bool) -> Ptr<TopLevelLiveRange> {
        if operand.is_unallocated() {
            self.data().get_live_range_for(UnallocatedOperand::cast_mut(operand).virtual_register())
        } else if operand.is_constant() {
            self.data().get_live_range_for(ConstantOperand::cast_mut(operand).virtual_register())
        } else if operand.is_register() {
            self.fixed_live_range_for(LocationOperand::cast_mut(operand).get_register().code() as i32, in_deferred)
        } else if operand.is_fp_register() {
            let op = LocationOperand::cast_mut(operand);
            if matches!(FP_ALIASING, AliasingKind::Independent)
                && matches!(op.representation(), MachineRepresentation::Simd128)
            {
                return self.fixed_simd128_live_range_for(op.register_code(), in_deferred);
            }
            self.fixed_fp_live_range_for(op.register_code(), op.representation(), in_deferred)
        } else {
            Ptr::null()
        }
    }

    pub unsafe fn new_use_position_with_operand(
        &self,
        pos: LifetimePosition,
        operand: Ptr<InstructionOperand>,
        hint: Ptr<rt::c_void>,
        hint_type: UsePositionHintType,
    ) -> Ptr<UsePosition> {
        self.allocation_zone().make_use_position(pos, operand, hint, hint_type)
    }

    /// Helper methods for building intervals. {is_live}: whether the value is in
    /// the set of live values at this position, so that its first interval begins
    /// at the start of the block. See {add_initial_intervals}.
    pub unsafe fn define_void(
        &self,
        position: LifetimePosition,
        operand: Ptr<InstructionOperand>,
        hint: Ptr<rt::c_void>,
        hint_type: UsePositionHintType,
        in_deferred: bool,
        is_live: bool,
    ) -> Ptr<UsePosition> {
        let range = self.live_range_for(operand, in_deferred);
        if range.is_null() {
            return Ptr::null();
        }
        if is_live {
            range.set_start(position);
        } else if range.is_empty() || range.start().gt(position) {
            // Can happen if there is a definition without use.
            range.add_use_interval(position, position.next_start(), self.allocation_zone());
            range.add_use_position(self.new_use_position(position.next_start()), self.allocation_zone());
        } else {
            range.shorten_to(position);
        }
        if !operand.is_unallocated() {
            return Ptr::null();
        }
        let unalloc_operand = UnallocatedOperand::cast_mut(operand);
        let use_pos = self.new_use_position_with_operand(position, unalloc_operand.cast(), hint, hint_type);
        range.add_use_position(use_pos, self.allocation_zone());
        use_pos
    }

    pub unsafe fn use_void(
        &self,
        block_start: LifetimePosition,
        position: LifetimePosition,
        operand: Ptr<InstructionOperand>,
        hint: Ptr<rt::c_void>,
        hint_type: UsePositionHintType,
        in_deferred: bool,
        is_live: bool,
    ) -> Ptr<UsePosition> {
        let range = self.live_range_for(operand, in_deferred);
        if range.is_null() {
            return Ptr::null();
        }
        if is_live {
            range.set_start(block_start);
        }
        let mut use_pos: Ptr<UsePosition> = Ptr::null();
        if operand.is_unallocated() {
            let unalloc_operand = UnallocatedOperand::cast_mut(operand);
            use_pos = self.new_use_position_with_operand(position, unalloc_operand.cast(), hint, hint_type);
            range.add_use_position(use_pos, self.allocation_zone());
        }
        range.add_use_interval(block_start, position, self.allocation_zone());
        use_pos
    }

    pub unsafe fn process_instructions(&self, block: Ptr<InstructionBlock>, live: Ptr<SparseBitVector>) {
        let block_start = block.first_instruction_index();
        let block_start_position = LifetimePosition::gap_from_instruction_index(block_start);
        let in_deferred = block.is_deferred();
        let mut index = block.last_instruction_index();
        while index >= block_start {
            let mut curr_position = LifetimePosition::instruction_from_instruction_index(index);
            let instr = self.code().instruction_at(index);
            rt::dcheck!(!instr.is_null());
            rt::dcheck!(curr_position.is_instruction_position());
            // Process output, inputs, and temps of this instruction.
            let mut i: usize = 0;
            while i < instr.output_count() {
                let output = instr.output_at_mut(i);
                let mut is_live = false;
                if output.is_unallocated() {
                    // Unsupported.
                    rt::dcheck!(!UnallocatedOperand::cast_mut(output).has_slot_policy());
                    let out_vreg = UnallocatedOperand::cast_mut(output).virtual_register();
                    is_live = live.remove(out_vreg);
                } else if output.is_constant() {
                    let out_vreg = ConstantOperand::cast_mut(output).virtual_register();
                    is_live = live.remove(out_vreg);
                }
                if block.is_handler()
                    && index == block_start
                    && output.is_allocated()
                    && output.is_register()
                    && AllocatedOperand::cast_mut(output).get_register().eq(RETURN_REGISTER0.base)
                {
                    // The register defined here is blocked from gap start - it is the
                    // exception value.
                    // TODO(mtrofin): should we explore an explicit opcode for
                    // the first instruction in the handler?
                    self.define(LifetimePosition::gap_from_instruction_index(index), output, in_deferred, is_live);
                } else {
                    self.define(curr_position, output, in_deferred, is_live);
                }
                i += 1;
            }
            if instr.clobbers_registers() {
                // All registers are in use here. See {add_clobbers_to_fixed_ranges}.
                // DCHECK(instr->ClobbersDoubleRegisters());
                self.clobbers
                    .p()
                    .cast::<ZoneVector<UseInterval>>()
                    .offset(in_deferred as isize)
                    .emplace_back_4(curr_position.p(), Ptr::to(&mut curr_position.end()));
            }
            let mut i: usize = 0;
            while i < instr.input_count() {
                'next: {
                    let input = instr.input_at_mut(i);
                    if input.is_immediate() {
                        // Ignore immediates.
                        break 'next;
                    }
                    let use_pos: LifetimePosition =
                        if input.is_unallocated() && UnallocatedOperand::cast_mut(input).is_used_at_start() {
                            curr_position
                        } else {
                            curr_position.end()
                        };
                    let mut is_live = false;
                    if input.is_unallocated() {
                        let unalloc = UnallocatedOperand::cast_mut(input);
                        let vreg = unalloc.virtual_register();
                        is_live = !(*live).add(vreg);
                        if unalloc.has_slot_policy() {
                            self.data().get_live_range_for(vreg).register_slot_use(if in_deferred {
                                SlotUseKind::DeferredSlotUse
                            } else {
                                SlotUseKind::GeneralSlotUse
                            });
                        }
                    }
                    self.use_(block_start_position, use_pos, input, in_deferred, is_live);
                }
                i += 1;
            }
            let mut i: usize = 0;
            while i < instr.temp_count() {
                'next: {
                    let temp = instr.temp_at_mut(i);
                    // Unsupported.
                    rt::dcheck!(!temp.is_unallocated() || !UnallocatedOperand::cast_mut(temp).has_slot_policy());
                    if instr.clobbers_temps() {
                        if temp.is_register() {
                            break 'next;
                        }
                        if temp.is_unallocated() {
                            let temp_unalloc = UnallocatedOperand::cast_mut(temp);
                            if temp_unalloc.has_fixed_policy() {
                                break 'next;
                            }
                        }
                    }
                    self.use_(block_start_position, curr_position.end(), temp, in_deferred, false);
                    self.define(curr_position, temp, in_deferred, false);
                }
                i += 1;
            }
            // Process the moves of the instruction's gaps, making their sources live.
            curr_position = curr_position.prev_start();
            rt::dcheck!(curr_position.is_gap_position());
            for position in rt::each_in(PROCESS_INSTRUCTIONS_POSITIONS.p()) {
                let move_ = instr.get_parallel_move_mut(*position);
                if move_.is_null() {
                    continue;
                }
                if matches!(*position, GapPosition::END) {
                    curr_position = curr_position.end();
                } else {
                    curr_position = curr_position.start();
                }
                for cur in rt::values(move_.begin_mut(), move_.end_mut()) {
                    let from = cur.source_mut();
                    let to = cur.destination_mut();
                    let mut hint = to.cast::<rt::c_void>();
                    let mut hint_type = UsePosition::hint_type_for_operand(to);
                    let mut to_use: Ptr<UsePosition> = Ptr::null();
                    let mut phi_vreg: i32 = -1;
                    if to.is_unallocated() {
                        let to_vreg = UnallocatedOperand::cast_instruction_operand(to).virtual_register();
                        let to_range = self.data().get_live_range_for(to_vreg);
                        if to_range.is_phi() {
                            phi_vreg = to_vreg;
                            if to_range.is_loop_phi() {
                                hint_type = UsePositionHintType::Phi;
                                hint = self.data().get_phi_map_value_for(to_vreg).cast();
                            } else {
                                hint_type = UsePositionHintType::None;
                                hint = Ptr::null();
                            }
                        } else if live.remove(to_vreg) {
                            to_use = self.define_void(
                                curr_position,
                                to,
                                from.cast(),
                                UsePosition::hint_type_for_operand(from),
                                in_deferred,
                                true,
                            );
                        } else {
                            cur.eliminate();
                            continue;
                        }
                    } else {
                        self.define(curr_position, to, in_deferred, false);
                    }
                    // Mark range live.
                    let from_is_live = from.is_unallocated()
                        && !(*live).add(UnallocatedOperand::cast_instruction_operand(from).virtual_register());
                    let from_use = self.use_void(
                        block_start_position,
                        curr_position,
                        from,
                        hint,
                        hint_type,
                        in_deferred,
                        from_is_live,
                    );
                    // When the value is moved to a register to meet input constraints,
                    // we should consider this value use similar as a register use in the
                    // backward spilling heuristics, even though this value use is not
                    // register benefical at the allocate_blocked_reg stage.
                    if to.is_any_register()
                        || (to.is_unallocated() && UnallocatedOperand::cast_mut(to).has_register_policy())
                    {
                        from_use.set_spill_detrimental();
                    }
                    // Resolve use position hints just created.
                    if !to_use.is_null() && !from_use.is_null() {
                        to_use.resolve_hint(from_use);
                        from_use.resolve_hint(to_use);
                    }
                    // DCHECK_IMPLIES(to_use != nullptr, to_use->IsResolved());
                    // DCHECK_IMPLIES(from_use != nullptr, from_use->IsResolved());
                    // Potentially resolve phi hint.
                    if phi_vreg != -1 {
                        self.resolve_phi_hint(from, from_use);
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
    pub unsafe fn process_phis(&self, block: Ptr<InstructionBlock>, live: Ptr<SparseBitVector>) {
        let range = block.phis();
        for phi in rt::values(range.begin(), range.end()) {
            // The live range interval already ends at the first instruction of the
            // block.
            let phi_vreg = phi.virtual_register();
            let is_live = live.remove(phi_vreg);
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
            let mut hint: Ptr<InstructionOperand> = Ptr::null();
            let mut hint_preference: i32 = 0;
            // The cost of hinting increases with the number of predecessors. At the
            // same time, the typical benefit decreases, since this hinting only
            // optimises the execution path through one predecessor. A limit of 2 is
            // sufficient to hit the common if/else pattern.
            let mut predecessor_limit: i32 = 2;
            let range_2 = block.predecessors();
            for predecessor in rt::values(range_2.begin(), range_2.end()) {
                let predecessor_block = self.code().instruction_block_at_mut(predecessor);
                rt::dcheck!(predecessor_block.rpo_number().eq(predecessor));
                // Only take hints from earlier rpo numbers.
                if predecessor.ge(block.rpo_number()) {
                    continue;
                }
                // Look up the predecessor instruction.
                let predecessor_instr = get_last_instruction(self.code(), predecessor_block);
                let mut predecessor_hint: Ptr<InstructionOperand> = Ptr::null();
                // Phis are assigned in the END position of the last instruction in each
                // predecessor block.
                let range_3 = predecessor_instr.get_parallel_move(GapPosition::END);
                for move_ in rt::values(range_3.begin(), range_3.end()) {
                    let to = move_.destination_mut();
                    if to.is_unallocated()
                        && UnallocatedOperand::cast_instruction_operand(to).virtual_register() == phi_vreg
                    {
                        predecessor_hint = move_.source_mut();
                        break;
                    }
                }
                rt::dcheck!(!predecessor_hint.is_null());
                // For each predecessor, generate a score according to the priorities
                // described above, and pick the best one. Flags in higher-order bits have
                // a higher priority than those in lower-order bits.
                let mut predecessor_hint_preference: i32 = 0;
                let not_deferred_block_preference: i32 = 1 << 2;
                let move_is_allocated_preference: i32 = 1 << 1;
                let block_is_empty_preference: i32 = 1 << 0;
                // - Avoid hints from deferred blocks.
                if !predecessor_block.is_deferred() {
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
                let moves = predecessor_instr.get_parallel_move(GapPosition::START);
                if !moves.is_null() {
                    for move_ in rt::values(moves.begin(), moves.end()) {
                        let to = move_.destination_mut();
                        if predecessor_hint.equals(to) {
                            if move_.source_mut().is_allocated() {
                                predecessor_hint_preference |= move_is_allocated_preference;
                            }
                            break;
                        }
                    }
                }
                // - Prefer hints from empty blocks.
                if predecessor_block.last_instruction_index() == predecessor_block.first_instruction_index() {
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
            rt::dcheck!(!hint.is_null());
            let block_start = LifetimePosition::gap_from_instruction_index(block.first_instruction_index());
            let use_pos = self.define_void(
                block_start,
                phi.output_mut(),
                hint.cast(),
                UsePosition::hint_type_for_operand(hint),
                block.is_deferred(),
                is_live,
            );
            self.map_phi_hint(hint, use_pos);
        }
    }

    pub unsafe fn process_loop_header(&self, block: Ptr<InstructionBlock>, live: Ptr<SparseBitVector>) {
        rt::dcheck!(block.is_loop_header());
        // Add a live range stretching from the first loop instruction to the last
        // for each value live on entry to the header.
        let start = LifetimePosition::gap_from_instruction_index(block.first_instruction_index());
        let end = LifetimePosition::gap_from_instruction_index(self.code().last_loop_instruction_index(block))
            .next_full_start();
        let begin = live.begin();
        let end_2 = live.end();
        while begin.ne(end_2) {
            let operand_index = begin.deref();
            let range = self.data().get_live_range_for(operand_index);
            range.set_start(start);
            range.ensure_interval(start, end, self.allocation_zone());
            begin.inc();
        }
        // Insert all values into the live in sets of all blocks in the loop.
        let mut i = block.rpo_number().to_int().wrapping_add(1);
        while i < block.loop_end().to_int() {
            (*self.live_in_sets().index_mut(i as usize)).union_(live);
            i += 1;
        }
    }

    /// Phase 3: compute liveness of all virtual register.
    pub unsafe fn build_live_ranges(&self) {
        // Process the blocks in reverse order.
        let mut block_id = self.code().instruction_block_count().wrapping_sub(1);
        while block_id >= 0 {
            self.data.tick_counter().tick_and_maybe_enter_safepoint();
            let block = self.code().instruction_block_at_mut(RpoNumber::from_int(block_id));
            let live = Self::compute_live_out(block, self.data());
            // Initially consider all live_out values live for the entire block. We
            // will shorten these intervals if necessary.
            self.add_initial_intervals(block, live);
            // Process the instructions in reverse order, generating and killing
            // live values.
            self.process_instructions(block, live);
            // All phi output operands are killed by this block.
            self.process_phis(block, live);
            // Now live is live_in for this block except not including values live
            // out on backward successor edges.
            if block.is_loop_header() {
                self.process_loop_header(block, live);
            }
            *self.live_in_sets().index_mut(block_id as usize).m() = live;
            block_id -= 1;
        }
        // Nothing should be live at the start of the function.
        let range_2 = *self.live_in_sets().index_mut(0);
        let begin = range_2.begin();
        let end = range_2.end();
        while begin.ne(end) {
            let vreg = begin.deref();
            self.data().get_live_range_for(vreg).set_start(LifetimePosition::gap_from_instruction_index(0));
            begin.inc();
        }
        self.add_clobbers_to_fixed_ranges();
        // Postprocess the ranges.
        let live_ranges_size = self.data().live_ranges_mut().size();
        let range_3 = self.data().live_ranges_mut();
        for range in rt::values(range_3.begin_mut(), range_3.end_mut()) {
            self.data.tick_counter().tick_and_maybe_enter_safepoint();
            // TODO(neis): crbug.com/831822
            let _cmp = live_ranges_size == self.data().live_ranges_mut().size();
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == data()->live_ranges().size()");
            rt::dcheck!(!range.is_null());
            // Give slots to all ranges with a non fixed slot use.
            if range.has_slot_use() && range.has_no_spill_type() {
                self.data().assign_spill_range_to_live_range(range);
            }
            // TODO(bmeurer): This is a horrible hack to make sure that for constant
            // live ranges, every use requires the constant to be in a register.
            // Without this hack, all uses with "any" policy would get the constant
            // operand assigned.
            if range.has_spill_operand() && range.get_spill_operand().is_constant() {
                let range_4 = range.positions();
                for pos in rt::values(range_4.begin(), range_4.end()) {
                    if matches!(pos.type_(), UsePositionType::RequiresSlot)
                        || matches!(pos.type_(), UsePositionType::RegisterOrSlotOrConstant)
                    {
                        continue;
                    }
                    let mut new_type = UsePositionType::RegisterOrSlot;
                    // Can't mark phis as needing a register.
                    if !pos.pos().is_gap_position() {
                        new_type = UsePositionType::RequiresRegister;
                    }
                    pos.set_register_beneficial(new_type);
                }
            }
        }
        let range_4 = self.data().preassigned_slot_ranges();
        for preassigned in rt::values(range_4.begin_mut(), range_4.end_mut()) {
            let range = preassigned.first;
            let slot_id = preassigned.second;
            let spill: Ptr<SpillRange> = if range.has_spill_range() {
                range.get_spill_range()
            } else {
                self.data().assign_spill_range_to_live_range(range)
            };
            spill.set_assigned_slot(slot_id);
        }
    }

    pub unsafe fn map_phi_hint(&self, operand: Ptr<InstructionOperand>, use_pos: Ptr<UsePosition>) {
        // DCHECK(!use_pos->IsResolved());
        self.phi_hints.insert(Ptr::to(&mut make_pair::<
            Ptr<Ptr<InstructionOperand>>,
            Ptr<Ptr<UsePosition>>,
            _,
            _,
            Ptr<InstructionOperand>,
            Ptr<UsePosition>,
        >(operand, use_pos)));
        // DCHECK(res.second);
    }

    pub unsafe fn resolve_phi_hint(&self, operand: Ptr<InstructionOperand>, use_pos: Ptr<UsePosition>) {
        let it = self.phi_hints.find_mut(operand.p());
        if map::eq(it, self.phi_hints.end_mut()) {
            return;
        }
        // DCHECK(!it->second->IsResolved());
        it.arrow().second.resolve_hint(use_pos);
    }
}

impl BundleBuilder {
    pub unsafe fn build_bundles(&self) {
        trace!(c"Build bundles\n".p());
        // Process the blocks in reverse order.
        let mut block_id = self.code().instruction_block_count().wrapping_sub(1);
        while block_id >= 0 {
            let block = self.code().instruction_block_at_mut(RpoNumber::from_int(block_id));
            trace!(c"Block B%d\n".p(), block_id);
            let range = block.phis();
            for phi in rt::values(range.begin(), range.end()) {
                let out_range = self.data().get_live_range_for(phi.virtual_register());
                let mut out = out_range.get_bundle();
                if out.is_null() {
                    out = self.data().allocation_zone().make(LiveRangeBundle::new(self.data().allocation_zone(), {
                        let v = self.next_bundle_id;
                        self.m().next_bundle_id = v.wrapping_add(1);
                        v
                    }));
                    out.try_add_range(out_range);
                }
                trace!(
                    c"Processing phi for v%d with %d:%d\n".p(),
                    phi.virtual_register(),
                    out_range.top_level_mut().vreg(),
                    out_range.relative_id()
                );
                let mut phi_interferes_with_backedge_input = false;
                let range_2 = phi.operands();
                for input in rt::values(range_2.begin(), range_2.end()) {
                    let input_range = self.data().get_live_range_for(input);
                    trace!(
                        c"Input value v%d with range %d:%d\n".p(),
                        input,
                        input_range.top_level_mut().vreg(),
                        input_range.relative_id()
                    );
                    let input_bundle = input_range.get_bundle();
                    if !input_bundle.is_null() {
                        trace!(c"Merge\n".p());
                        let merged = LiveRangeBundle::try_merge(out, input_bundle);
                        if !merged.is_null() {
                            rt::dcheck!(out_range.get_bundle() == merged);
                            rt::dcheck!(input_range.get_bundle() == merged);
                            out = merged;
                            trace!(c"Merged %d and %d to %d\n".p(), phi.virtual_register(), input, out.id());
                        } else if input_range.start().gt(out_range.start()) {
                            // We are only interested in values defined after the phi, because
                            // those are values that will go over a back-edge.
                            phi_interferes_with_backedge_input = true;
                        }
                    } else {
                        trace!(c"Add\n".p());
                        if out.try_add_range(input_range) {
                            trace!(c"Added %d and %d to %d\n".p(), phi.virtual_register(), input, out.id());
                        } else if input_range.start().gt(out_range.start()) {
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
                    out_range.top_level_mut().set_spilling_at_loop_header_not_beneficial();
                }
            }
            trace!(c"Done block B%d\n".p(), block_id);
            block_id -= 1;
        }
    }
}

impl LiveRangeBundle {
    pub unsafe fn try_add_range(&self, range: Ptr<TopLevelLiveRange>) -> bool {
        rt::dcheck!(range.get_bundle().is_null());
        // We may only add a new live range if its use intervals do not
        // overlap with existing intervals in the bundle.
        if are_use_intervals_intersecting_use_interval_vector(self.intervals.p(), range.intervals()).to_bool() {
            return false;
        }
        self.add_range(range);
        true
    }

    pub unsafe fn add_range(&self, range: Ptr<TopLevelLiveRange>) {
        let range_insert_it = lower_bound_with_comp::<_, _, LiveRangeOrdering>(
            self.ranges.begin_mut(),
            self.ranges.end_mut(),
            range.p(),
            rt::zeroed!(LiveRangeOrdering),
        );
        // DCHECK_IMPLIES(range_insert_it != ranges.end(), *range_insert_it != range);
        // TODO(dlehmann): We might save some memory by using
        // `DoubleEndedSplitVector::insert<Front>()` here: Since we add ranges
        // mostly backwards, ranges with an earlier `Start()` are inserted mostly
        // at the front.
        self.ranges.insert_ptr(range_insert_it, 1, range.p());
        range.set_bundle(self.p());
        // We also tried `std::merge`ing the sorted vectors of `intervals` directly,
        // but it turns out the (always happening) copies are more expensive
        // than the (apparently seldom) copies due to insertion in the middle.
        let range_2 = range.intervals();
        for interval in rt::values(range_2.begin(), range_2.end()) {
            let interval_insert_it = lower_bound(self.intervals.begin_mut(), self.intervals.end_mut(), interval.p());
            // DCHECK_IMPLIES(interval_insert_it != intervals.end(), *interval_insert_it != interval);
            self.intervals.insert_ptr(interval_insert_it, 1, interval.p());
        }
    }

    /// If merging is possible, merge either {lhs} into {rhs} or {rhs} into
    /// {lhs}, clear the source and return the result. Otherwise return nullptr.
    pub unsafe fn try_merge(mut lhs: Ptr<Self>, mut rhs: Ptr<Self>) -> Ptr<Self> {
        if rhs == lhs {
            return lhs;
        }
        let found = are_use_intervals_intersecting_use_interval(lhs.intervals.p(), rhs.intervals.p());
        if found.to_bool() {
            let pair { first: interval1, second: interval2 } = *found.deref_mut_2();
            if FlagValues::TRACE_TURBO_ALLOC.to_value() {
                printf(
                    c"No merge %d:%d %d:%d\n".p(),
                    rt::va!(
                        interval1.start().value(),
                        interval1.end().value(),
                        interval2.start().value(),
                        interval2.end().value()
                    ),
                );
            }
            return Ptr::null();
        }
        // Uses are disjoint, merging is possible.

        // Merge the smaller bundle into the bigger.
        if lhs.intervals.size() < rhs.intervals.size() {
            swap_mut(lhs.p(), rhs.p());
        }
        for range in rt::values(rhs.ranges.begin_mut(), rhs.ranges.end_mut()) {
            lhs.add_range(range);
        }
        rhs.ranges.clear();
        rhs.intervals.clear();
        lhs
    }

    pub unsafe fn merge_spill_ranges_and_clear(&self) {
        // DCHECK_IMPLIES(ranges.empty(), intervals.empty());
        let mut target: Ptr<SpillRange> = Ptr::null();
        for range in rt::values(self.ranges.begin_mut(), self.ranges.end_mut()) {
            if range.top_level_mut().has_spill_range() {
                let current = range.top_level_mut().get_spill_range();
                if target.is_null() {
                    target = current;
                } else if target != current {
                    target.try_merge(current);
                }
            }
        }
        // Clear the fields so that we don't try to merge the spill ranges again when
        // we hit the same bundle from a different LiveRange in assign_spill_slots.
        // LiveRangeBundles are not used after this.
        self.ranges.clear();
        self.intervals.clear();
    }
}

impl RegisterAllocator {
    pub unsafe fn construct(&self, data: Ptr<RegisterAllocationData>, kind: RegisterKind) {
        self.m().data = data;
        self.m().mode = kind;
        self.m().num_registers = get_register_count(data.config(), kind);
        self.m().num_allocatable_registers = get_allocatable_register_count(data.config(), kind);
        self.m().allocatable_register_codes = get_allocatable_register_codes(data.config(), kind);
        self.m().check_fp_aliasing = false;
        if matches!(FP_ALIASING, AliasingKind::Combine) && matches!(kind, RegisterKind::Double) {
            self.m().check_fp_aliasing = (data.code().representation_mask() & (FLOAT32_BIT | SIMD128_BIT)) != 0;
        }
    }

    /// TODO(mtrofin): explain why splitting in gap START is always OK.
    pub unsafe fn get_split_position_for_instruction(
        &self,
        range: Ptr<LiveRange>,
        instruction_index: i32,
    ) -> LifetimePosition {
        let ret_ = LifetimePosition::gap_from_instruction_index(instruction_index);
        if range.start().ge(ret_) || ret_.ge(range.end()) {
            return LifetimePosition::invalid();
        }
        ret_
    }

    /// Find the optimal split for ranges defined by a memory operand, e.g.
    /// constants or function parameters passed on the stack.
    pub unsafe fn split_and_spill_ranges_defined_by_memory_operand(&self) {
        let initial_range_count = self.data().live_ranges_mut().size();
        for i in 0..initial_range_count {
            // TODO(neis): crbug.com/831822
            let _cmp = initial_range_count == self.data().live_ranges_mut().size();
            rt::check!(_cmp, v8_fatal, c"initial_range_count == data()->live_ranges().size()");
            let range = *self.data().live_ranges_mut().index_mut(i);
            if !self.can_process_range(range.cast()) {
                continue;
            }
            // Only assume defined by memory operand if we are guaranteed to spill it or
            // it has a spill operand.
            if range.has_no_spill_type() || (range.has_spill_range() && !range.has_non_deferred_slot_use()) {
                continue;
            }
            let start = range.start();
            trace!(
                c"Live range %d:%d is defined by a spill operand.\n".p(),
                range.top_level_mut().vreg(),
                range.relative_id()
            );
            let mut next_pos = start;
            if next_pos.is_gap_position() {
                next_pos = next_pos.next_start();
            }
            let pos = range.next_use_position_register_is_beneficial(next_pos);
            // If the range already has a spill operand and it doesn't need a
            // register immediately, split it and spill the first part of the range.
            if pos.is_null() {
                self.spill(range.cast());
            } else if pos.pos().gt(range.start().next_start()) {
                // Do not spill live range eagerly if use position that can benefit from
                // the register is too close to the start of live range.
                let mut split_pos =
                    self.get_split_position_for_instruction(range.cast(), pos.pos().to_instruction_index());
                // There is no place to split, so we can't split and spill.
                if !split_pos.is_valid() {
                    continue;
                }
                split_pos = self.find_optimal_split_pos(range.start().next_full_start(), split_pos);
                self.split_range_at(range.cast(), split_pos);
                self.spill(range.cast());
            }
        }
    }

    /// Split the given range at the given position.
    /// If range starts at or after the given position then the
    /// original range is returned.
    /// Otherwise returns the live range that starts at pos and contains
    /// all uses from the original range that follow pos. Uses at pos will
    /// still be owned by the original range after splitting.
    pub unsafe fn split_range_at(&self, range: Ptr<LiveRange>, pos: LifetimePosition) -> Ptr<LiveRange> {
        rt::dcheck!(!range.top_level_mut().is_fixed());
        trace!(
            c"Splitting live range %d:%d at %d\n".p(),
            range.top_level_mut().vreg(),
            range.relative_id(),
            pos.value()
        );
        if pos.le(range.start()) {
            return range;
        }
        // We can't properly connect liveranges if splitting occurred at the end
        // a block.
        rt::dcheck!(
            pos.is_start()
                || pos.is_gap_position()
                || get_instruction_block(self.code(), pos).last_instruction_index() != pos.to_instruction_index()
        );
        let result = range.split_at(pos, self.allocation_zone());
        result
    }

    /// Split the given range in a position from the interval [start, end].
    pub unsafe fn split_between(
        &self,
        range: Ptr<LiveRange>,
        start: LifetimePosition,
        end: LifetimePosition,
    ) -> Ptr<LiveRange> {
        rt::dcheck!(!range.top_level_mut().is_fixed());
        if FlagValues::TRACE_TURBO_ALLOC.to_value() {
            printf(
                c"Splitting live range %d:%d in position between [%d, %d]\n".p(),
                rt::va!(range.top_level_mut().vreg(), range.relative_id(), start.value(), end.value()),
            );
        }
        let split_pos = self.find_optimal_split_pos(start, end);
        rt::dcheck!(split_pos.ge(start));
        self.split_range_at(range, split_pos)
    }

    /// Find a lifetime position in the interval [start, end] which
    /// is optimal for splitting: it is either header of the outermost
    /// loop covered by this interval or the latest possible position.
    pub unsafe fn find_optimal_split_pos(&self, start: LifetimePosition, end: LifetimePosition) -> LifetimePosition {
        let start_instr = start.to_instruction_index();
        let end_instr = end.to_instruction_index();
        rt::dcheck!(start_instr <= end_instr);
        // We have no choice
        if start_instr == end_instr {
            return end;
        }
        let start_block = get_instruction_block(self.code(), start);
        let end_block = get_instruction_block(self.code(), end);
        if end_block == start_block {
            // The interval is split in the same basic block. Split at the latest
            // possible position.
            return end;
        }
        let mut block = end_block;
        // Find header of outermost loop.
        loop {
            let loop_ = get_containing_loop(self.code(), block);
            if loop_.is_null() || loop_.rpo_number().to_int() <= start_block.rpo_number().to_int() {
                // No more loops or loop starts before the lifetime start.
                break;
            }
            block = loop_;
        }
        // We did not find any suitable outer loop. Split at the latest possible
        // position unless end_block is a loop header itself.
        if block == end_block && !end_block.is_loop_header() {
            return end;
        }
        LifetimePosition::gap_from_instruction_index(block.first_instruction_index())
    }

    /// If we are trying to spill a range inside the loop try to
    /// hoist spill position out to the point just before the loop.
    pub unsafe fn find_optimal_spilling_pos(
        &self,
        range: Ptr<LiveRange>,
        mut pos: LifetimePosition,
        begin_spill_out: Ptr<Ptr<LiveRange>>,
    ) -> LifetimePosition {
        *begin_spill_out.m() = range;
        let block = get_instruction_block(self.code(), pos.start());
        // TODO(herhut): Be more clever here as long as we do not move pos out of
        // deferred code.
        if block.is_deferred() {
            return pos;
        }
        let mut loop_header: Ptr<InstructionBlock> =
            if block.is_loop_header() { block } else { get_containing_loop(self.code(), block) };
        if loop_header.is_null() {
            return pos;
        }
        while !loop_header.is_null() {
            // We are going to spill live range inside the loop.
            // If possible try to move spilling position backwards to loop header.
            // This will reduce number of memory moves on the back edge.
            let loop_start = LifetimePosition::gap_from_instruction_index(loop_header.first_instruction_index());
            // Stop if we moved to a loop header before the value is defined or
            // at the define position that is not beneficial to spill.
            if range.top_level_mut().start().gt(loop_start)
                || (range.top_level_mut().start().eq(loop_start)
                    && range.top_level_mut().spill_at_loop_header_not_beneficial())
            {
                return pos;
            }
            let live_at_header = range.top_level_mut().get_child_covers(loop_start);
            if !live_at_header.is_null() && !live_at_header.spilled() {
                let mut check_use = live_at_header;
                while !check_use.is_null() && check_use.start().lt(pos) {
                    // If we find a use for which spilling is detrimental, don't spill
                    // at the loop header
                    let next_use = check_use.next_use_position_spill_detrimental(loop_start);
                    // UsePosition at the end of a UseInterval may
                    // have the same value as the start of next range.
                    if !next_use.is_null() && next_use.pos().le(pos) {
                        return pos;
                    }
                    check_use = check_use.next();
                }
                // No register beneficial use inside the loop before the pos.
                *begin_spill_out.m() = live_at_header;
                pos = loop_start;
            }
            // Try hoisting out to an outer loop.
            loop_header = get_containing_loop(self.code(), loop_header);
        }
        pos
    }

    pub unsafe fn spill(&self, range: Ptr<LiveRange>) {
        rt::dcheck!(!range.spilled());
        let first = range.top_level_mut();
        trace!(c"Spilling live range %d:%d\n".p(), first.vreg(), range.relative_id());
        trace!(c"Starting spill type is %d\n".p(), first.spill_type() as i32);
        if first.has_no_spill_type() {
            trace!(c"New spill range needed\n".p());
            self.data().assign_spill_range_to_live_range(first);
        }
        trace!(c"Final spill type is %d\n".p(), first.spill_type() as i32);
        range.spill();
    }

    pub unsafe fn register_name(&self, register_code: i32, kind: RegisterKind) -> Ptr<i8> {
        if register_code == UNASSIGNED_REGISTER {
            return c"unassigned".p();
        }
        match kind {
            RegisterKind::General => register_name(RegisterBase::from_code(register_code as i8)),
            RegisterKind::Double => register_name_xmm_register(RegisterBase::from_code(register_code as i8)),
            RegisterKind::Simd128 => register_name_xmm_register(RegisterBase::from_code(register_code as i8)),
            RegisterKind::Simd256 => register_name_ymm_register(YMMRegister::from_code(register_code)),
        }
    }

    pub unsafe fn register_name_machine_representation(
        &self,
        register_code: i32,
        rep: MachineRepresentation,
    ) -> Ptr<i8> {
        self.register_name(register_code, register_kind_for(rep))
    }
}

impl UnhandledLiveRanges {
    pub unsafe fn add(&self, range: Ptr<LiveRange>) {
        let instruction = range.start().to_instruction_index();
        rt::dcheck!(self.current_instruction <= instruction);
        self.m().size = self.size.wrapping_add(1);
        if instruction == self.current_instruction {
            self.current.insert_ptr(
                upper_bound(
                    self.current.begin_mut(),
                    self.current.end_mut(),
                    range.p(),
                    |a: Ptr<LiveRange>, b: Ptr<LiveRange>| b.should_be_allocated_before(a),
                ),
                1,
                range.p(),
            );
            return;
        }
        range.m().next_unhandled = *self.lists.index_mut(instruction as usize);
        *self.lists.index_mut(instruction as usize).m() = range;
    }

    pub unsafe fn remove(&self, range: Ptr<LiveRange>) {
        let instruction = range.start().to_instruction_index();
        rt::dcheck!(self.current_instruction <= instruction);
        self.m().size = self.size.wrapping_sub(1);
        if instruction == self.current_instruction {
            let it = find::<_, _, *mut LiveRange>(self.current.begin_mut(), self.current.end_mut(), range.p());
            // DCHECK_NE(it, current.end());
            self.current.erase(it);
            return;
        }
        let mut link = self.lists.index_mut(instruction as usize);
        while *link != range {
            rt::dcheck!(!(*link).is_null());
            link = (*link).next_unhandled.p();
        }
        *link.m() = range.next_unhandled;
    }

    pub unsafe fn advance(&self, limit: LifetimePosition) -> bool {
        // DCHECK(current.empty());
        rt::dcheck!(limit.is_full_start());
        if self.size == 0 {
            return false;
        }
        let end = limit.to_instruction_index();
        let mut range: Ptr<LiveRange> = Ptr::null();
        let mut instruction = self.current_instruction.wrapping_add(1);
        while instruction < end {
            range = *self.lists.index_mut(instruction as usize);
            if !range.is_null() {
                break;
            }
            instruction += 1;
        }
        if range.is_null() {
            self.m().current_instruction = end.wrapping_sub(1);
            return false;
        }
        self.m().current_instruction = instruction;
        while !range.is_null() {
            self.current.push_back_copy(range.p());
            range = range.next_unhandled;
        }
        if self.current.size() > 1 {
            sort_with_comp_ptr_2(
                self.current.begin_mut(),
                self.current.end_mut(),
                |a: Ptr<LiveRange>, b: Ptr<LiveRange>| b.should_be_allocated_before(a),
            );
        }
        true
    }
}

impl LinearScanAllocator {
    pub unsafe fn construct(&self, data: Ptr<RegisterAllocationData>, kind: RegisterKind, local_zone: Ptr<Zone>) {
        RegisterAllocator::construct(self, data, kind);
        self.m().unhandled_live_ranges = UnhandledLiveRanges::new(data.code().instructions().size(), local_zone);
        self.m().active_live_ranges = ZoneVector::<ActiveLiveRange>::new(local_zone);
        self.m().inactive_live_ranges = ZoneVector::with_size_and_def_usize(
            self.num_registers() as usize,
            Ptr::to(&mut ZoneVector::<InactiveLiveRange>::new(local_zone)),
            local_zone,
        );
        self.m().fixed_uses = 0;
        self.m().next_active_ranges_change = LifetimePosition::invalid();
        self.m().next_inactive_ranges_change = LifetimePosition::invalid();
        self.active_live_ranges().reserve(self.num_registers() as usize);
        if !self.registers_alias() {
            const { assert!(RegisterConfiguration::MAX_REGISTERS <= 32) };
            let rep: MachineRepresentation = if matches!(kind, RegisterKind::General) {
                MachineType::PointerRepresentation()
            } else if matches!(kind, RegisterKind::Double) {
                MachineRepresentation::Float64
            } else {
                MachineRepresentation::Simd128
            };
            let mut reg: i32 = 0;
            while reg < self.num_registers() {
                if data.has_fixed_use(rep, reg) {
                    self.m().fixed_uses |= 1u32.wrapping_shl(reg as u32);
                }
                reg += 1;
            }
        }
    }

    pub unsafe fn maybe_spill_previous_ranges(
        &self,
        begin_range: Ptr<LiveRange>,
        begin_pos: LifetimePosition,
        end_range: Ptr<LiveRange>,
    ) {
        // Spill begin_range after begin_pos, then spill every live range of this
        // virtual register until but excluding end_range.
        rt::dcheck!(begin_range.covers(begin_pos));
        rt::dcheck!(begin_range.top_level_mut() == end_range.top_level_mut());
        if begin_range != end_range {
            rt::dcheck!(begin_range.end().le(end_range.start()));
            if !begin_range.spilled() {
                self.spill_after(begin_range, begin_pos);
            }
            let mut range = begin_range.next();
            while range != end_range {
                if !range.spilled() {
                    range.spill();
                }
                range = range.next();
            }
        }
    }

    pub unsafe fn maybe_undo_previous_split(&self, range: Ptr<LiveRange>) {
        if !range.next().is_null() && range.next().should_recombine() {
            let to_remove = range.next();
            trace!(
                c"Recombining %d:%d with %d\n".p(),
                range.top_level_mut().vreg(),
                range.relative_id(),
                to_remove.relative_id()
            );
            // Remove the range from unhandled, as attaching it will change its
            // state and hence ordering in the unhandled set.
            self.unhandled_live_ranges().remove(to_remove);
            range.attach_to_next(self.allocation_zone());
        } else if !range.next().is_null() {
            trace!(
                c"No recombine for %d:%d to %d\n".p(),
                range.top_level_mut().vreg(),
                range.relative_id(),
                range.next().relative_id()
            );
        }
    }

    pub unsafe fn spill_not_live_ranges(&self, to_be_live: Ptr<RangeRegisterSmallMap>, position: LifetimePosition) {
        let mut it = self.active_live_ranges().begin_mut();
        while it != self.active_live_ranges().end_mut() {
            let active_range = it.range;
            let toplevel = active_range.top_level_mut();
            let found = SmallMapI32TopLevelLiveRange::find(&*to_be_live, toplevel.p());
            if found
                .eq::<__tree_iterator<__value_type<Ptr<TopLevelLiveRange>, i32>, Ptr<TreeNodeI32TopLevelLiveRange>>>(
                    SmallMapI32TopLevelLiveRange::end_mut(&*to_be_live),
                )
            {
                // Is not contained in {to_be_live}, spill it.
                // Fixed registers are exempt from this. They might have been
                // added from inactive at the block boundary but we know that
                // they cannot conflict as they are built before register
                // allocation starts. It would be algorithmically fine to split
                // them and reschedule but the code does not allow to do this.
                if toplevel.is_fixed() {
                    trace!(
                        c"Keeping reactivated fixed range for %s\n".p(),
                        self.register_name_machine_representation(
                            toplevel.assigned_register(),
                            toplevel.representation()
                        )
                    );
                    it = it.add(1);
                } else {
                    // When spilling a previously spilled/reloaded range, we add back the
                    // tail that we might have split off when we reloaded/spilled it
                    // previously. Otherwise we might keep generating small split-offs.
                    self.maybe_undo_previous_split(active_range);
                    trace!(c"Putting back %d:%d\n".p(), toplevel.vreg(), active_range.relative_id());
                    let split = self.split_range_at(active_range, position);
                    rt::dcheck!(split != active_range);
                    // Make sure we revisit this range once it has a use that requires
                    // a register.
                    let next_use = split.next_register_position(position);
                    if !next_use.is_null() {
                        // Move to the start of the gap before use so that we have a space
                        // to perform the potential reload. Otherwise, do not spill but add
                        // to unhandled for reallocation.
                        let mut revisit_at = next_use.pos().full_start();
                        trace!(c"Next use at %d\n".p(), revisit_at.value());
                        if !self.data().is_block_boundary(revisit_at) {
                            // Leave some space so we have enough gap room.
                            revisit_at = revisit_at.prev_start().full_start();
                        }
                        // If this range became life right at the block boundary that we are
                        // currently processing, we do not need to split it. Instead move it
                        // to unhandled right away.
                        if position.lt(revisit_at) {
                            let third_part = self.split_range_at(split, revisit_at);
                            rt::dcheck!(split != third_part);
                            self.spill(split);
                            trace!(c"Marking %d:%d to recombine\n".p(), toplevel.vreg(), third_part.relative_id());
                            third_part.set_recombine();
                            self.add_to_unhandled(third_part);
                        } else {
                            self.add_to_unhandled(split);
                        }
                    } else {
                        self.spill(split);
                    }
                    it = self.active_to_handled(it);
                }
            } else {
                // This range is contained in {to_be_live}, so we can keep it.
                let expected_register = found.arrow().second;
                SmallMapI32TopLevelLiveRange::erase(&*to_be_live, found.p());
                if expected_register == active_range.assigned_register() {
                    // Was life and in correct register, simply pass through.
                    trace!(
                        c"Keeping %d:%d in %s\n".p(),
                        toplevel.vreg(),
                        active_range.relative_id(),
                        self.register_name_machine_representation(
                            active_range.assigned_register(),
                            active_range.representation()
                        )
                    );
                    it = it.add(1);
                } else {
                    // Was life but wrong register. Split and schedule for
                    // allocation.
                    trace!(c"Scheduling %d:%d\n".p(), toplevel.vreg(), active_range.relative_id());
                    let split = self.split_range_at(active_range, position);
                    split.set_controlflow_hint(expected_register);
                    self.add_to_unhandled(split);
                    it = self.active_to_handled(it);
                }
            }
        }
    }

    pub unsafe fn assign_register_on_reload(&self, range: Ptr<LiveRange>, reg: i32) -> Ptr<LiveRange> {
        // We know the register is currently free but it might be in
        // use by a currently inactive range. So we might not be able
        // to reload for the full distance. In such case, split here.
        // TODO(herhut):
        // It might be better if we could use the normal unhandled queue and
        // give reloading registers pecedence. That way we would compute the
        // intersection for the entire future.
        let mut new_end = range.end();
        if self.registers_alias() {
            let mut cur_reg: i32 = 0;
            while cur_reg < self.num_registers() {
                let range_2 = self.inactive_live_ranges(cur_reg);
                for inactive in rt::each(range_2.begin_mut(), range_2.end_mut()) {
                    if !self.data().config().are_aliases(
                        inactive.range.representation(),
                        cur_reg,
                        range.representation(),
                        reg,
                    ) {
                        continue;
                    }
                    if new_end.le(inactive.next_start) {
                        // Inactive ranges are sorted by their next start, so the remaining
                        // ranges cannot contribute to new_end.
                        break;
                    }
                    let next_intersection = self.first_intersection(inactive, range);
                    if !next_intersection.is_valid() {
                        continue;
                    }
                    new_end = *min(new_end.p(), next_intersection.p());
                }
                cur_reg += 1;
            }
        } else {
            new_end = *min(new_end.p(), Ptr::to(&mut self.free_until(reg, range)));
        }
        if new_end.ne(range.end()) {
            trace!(
                c"Found new end for %d:%d at %d\n".p(),
                range.top_level_mut().vreg(),
                range.relative_id(),
                new_end.value()
            );
            // Shift the split position to the last gap position. This is to ensure that
            // if a connecting move is needed, that move coincides with the start of the
            // range that it defines.
            new_end = if new_end.is_gap_position() { new_end } else { new_end.full_start().end() };
            rt::dcheck!(new_end.gt(range.start()));
            let tail = self.split_range_at(range, new_end);
            self.add_to_unhandled(tail);
        }
        self.set_live_range_assigned_register(range, reg);
        range
    }

    pub unsafe fn reload_live_ranges(&self, to_be_live: Ptr<RangeRegisterSmallMap>, position: LifetimePosition) {
        // Assumption: All ranges in {to_be_live} are currently spilled and there are
        // no conflicting registers in the active ranges.
        // The former is ensured by spill_not_live_ranges, the latter is by construction
        // of the to_be_live set.
        let begin = SmallMapI32TopLevelLiveRange::begin(&*to_be_live);
        let end = SmallMapI32TopLevelLiveRange::end(&*to_be_live);
        while !begin
            .eq::<__tree_const_iterator<__value_type<Ptr<TopLevelLiveRange>, i32>, Ptr<TreeNodeI32TopLevelLiveRange>>>(
                end.p(),
            )
        {
            let pair { first: range, second: reg } = *begin.deref();
            let mut to_resurrect = range.get_child_covers(position);
            if to_resurrect.is_null() {
                // While the range was life until the end of the predecessor block, it is
                // not live in this block. Either there is a lifetime gap or the range
                // died.
                trace!(c"No candidate for %d at %d\n".p(), range.vreg(), position.value());
            } else {
                // We might be resurrecting a range that we spilled until its next use
                // before. In such cases, we have to unsplit it before processing as
                // otherwise we might get register changes from one range to the other
                // in the middle of blocks.
                // If there is a gap between this range and the next, we can just keep
                // it as a register change won't hurt.
                self.maybe_undo_previous_split(to_resurrect);
                if to_resurrect.start().eq(position) {
                    // This range already starts at this block. It might have been spilled,
                    // so we have to unspill it. Otherwise, it is already in the unhandled
                    // queue waiting for processing.
                    rt::dcheck!(!to_resurrect.has_register_assigned());
                    trace!(
                        c"Reload %d:%d starting at %d itself\n".p(),
                        range.vreg(),
                        to_resurrect.relative_id(),
                        position.value()
                    );
                    if to_resurrect.spilled() {
                        to_resurrect.unspill();
                        to_resurrect.set_controlflow_hint(reg);
                        self.add_to_unhandled(to_resurrect);
                    } else {
                        // Assign the preassigned register if we know. Otherwise, nothing to
                        // do as already in unhandeled.
                        if reg != UNASSIGNED_REGISTER {
                            self.unhandled_live_ranges().remove(to_resurrect);
                            // We know that there is no conflict with active ranges, so just
                            // assign the register to the range.
                            to_resurrect = self.assign_register_on_reload(to_resurrect, reg);
                            self.add_to_active(to_resurrect);
                        }
                    }
                } else {
                    // This range was spilled before. We have to split it and schedule the
                    // second part for allocation (or assign the register if we know).
                    rt::dcheck!(to_resurrect.spilled());
                    let mut split = self.split_range_at(to_resurrect, position);
                    if FlagValues::TRACE_TURBO_ALLOC.to_value() {
                        printf(
                            c"Reload %d:%d starting at %d as %d\n".p(),
                            rt::va!(
                                range.vreg(),
                                to_resurrect.relative_id(),
                                split.start().value(),
                                split.relative_id()
                            ),
                        );
                    }
                    rt::dcheck!(split != to_resurrect);
                    if reg != UNASSIGNED_REGISTER {
                        // We know that there is no conflict with active ranges, so just
                        // assign the register to the range.
                        split = self.assign_register_on_reload(split, reg);
                        self.add_to_active(split);
                    } else {
                        // Let normal register assignment find a suitable register.
                        split.set_controlflow_hint(reg);
                        self.add_to_unhandled(split);
                    }
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn choose_one_of_two_predecessor_states(
        &self,
        current_block: Ptr<InstructionBlock>,
        boundary: LifetimePosition,
    ) -> RpoNumber {
        // Pick the state that would generate the least spill/reloads.
        // Compute vectors of ranges with use counts for both sides.
        // We count uses only for live ranges that are unique to either the left or
        // the right predecessor since many live ranges are shared between both.
        // Shared ranges don't influence the decision anyway and this is faster.
        let left = self.data().get_spill_state(*current_block.predecessors_mut().index_mut(0));
        let right = self.data().get_spill_state(*current_block.predecessors_mut().index_mut(1));
        // Build a set of the `TopLevelLiveRange`s in the left predecessor.
        // Usually this set is very small, e.g., for JetStream2 at most 3 ranges in
        // ~72% of the cases and at most 8 ranges in ~93% of the cases. In those cases
        // `SmallMap` is backed by inline storage and uses fast linear search.
        // In some pathological cases the set grows large (e.g. the Wasm binary of
        // v8:9529) and then `SmallMap` gives us O(log n) worst case lookup when
        // intersecting with the right predecessor below. The set is encoded as a
        // `SmallMap` to `Dummy` values, since we don't have an equivalent `SmallSet`.
        rt::object!(left_set = SmallZoneMapTopLevelLiveRange::construct(self.allocation_zone()));
        for range in rt::values(left.begin_mut(), left.end_mut()) {
            let mut parent = range.top_level_mut();
            SmallMapChooseOneOfTwoPredecessorStatesDummy::emplace::<
                ChooseOneOfTwoPredecessorStatesDummy,
                Ptr<TopLevelLiveRange>,
            >(&*left_set, parent.p(), Ptr::to(&mut ChooseOneOfTwoPredecessorStatesDummy { _empty: 0 }));
            // The `LiveRange`s in `left` come from the spill state, which is just the
            // list of active `LiveRange`s at the end of the block (see
            // `RememberSpillState`). Since at most one `LiveRange` out of a
            // `TopLevelLiveRange` can be active at the same time, there should never be
            // the same `TopLevelLiveRange` twice in `left_set`, hence this check.
            // DCHECK(inserted);
        }
        // Now build a list of ranges unique to either the left or right predecessor.
        rt::local!(SmallZoneVector<RangeUseCount, 16>, unique_range_use_counts = SmallZoneVector::<RangeUseCount, 16>::construct::<{ INLINE_SIZE_16 }>(self.allocation_zone()));
        for range in rt::values(right.begin_mut(), right.end_mut()) {
            let mut parent = range.top_level_mut();
            let left_it = SmallMapChooseOneOfTwoPredecessorStatesDummy::find(&*left_set, parent.p());
            let range_is_shared_left_and_right =
                !left_it.eq::<__tree_iterator<
                    __value_type<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>,
                    Ptr<TreeNodeChooseOneOfTwoPredecessorStatesDummy>,
                >>(SmallMapChooseOneOfTwoPredecessorStatesDummy::end_mut(&*left_set));
            if range_is_shared_left_and_right {
                SmallMapChooseOneOfTwoPredecessorStatesDummy::erase(&*left_set, left_it.p());
            } else {
                // This range is unique to the right predecessor, so insert into the list.
                let child = parent.get_child_covers(boundary);
                if !child.is_null() {
                    unique_range_use_counts.push_back(RangeUseCount { range: child, use_count_delta: -1 });
                }
            }
        }
        // So far `unique_range_use_counts` contains only the ranges unique in the
        // right predecessor. Now also add the ranges from the left predecessor.
        let begin = SmallMapChooseOneOfTwoPredecessorStatesDummy::begin_mut(&*left_set);
        let end = SmallMapChooseOneOfTwoPredecessorStatesDummy::end_mut(&*left_set);
        while !begin.eq::<__tree_iterator<
            __value_type<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy>,
            Ptr<TreeNodeChooseOneOfTwoPredecessorStatesDummy>,
        >>(end)
        {
            let mut parts = *begin.deref();
            let mut parent = get(parts.p());
            let child = (*parent).get_child_covers(boundary);
            if !child.is_null() {
                unique_range_use_counts.push_back(RangeUseCount { range: child, use_count_delta: 1 });
            }
            begin.inc();
        }
        // Finally, count the uses for each range.
        let mut use_count_difference: i32 = 0;
        for at_4 in rt::each(unique_range_use_counts.begin_mut(), unique_range_use_counts.end_mut()) {
            let RangeUseCount { range, use_count_delta: use_count } = *at_4;
            if !range.next_use_position_register_is_beneficial(boundary).is_null() {
                use_count_difference = use_count_difference.wrapping_add(use_count);
            }
        }
        if use_count_difference == 0 {
            // There is a tie in beneficial register uses. Now, look at any use at all.
            // We do not account for all uses, like flowing into a phi.
            // So we just look at ranges still being live.
            trace!(c"Looking at only uses\n".p());
            for at_5 in rt::each(unique_range_use_counts.begin_mut(), unique_range_use_counts.end_mut()) {
                let RangeUseCount { range, use_count_delta: use_count } = *at_5;
                if range.next_use_position(boundary) != range.positions().end() {
                    use_count_difference = use_count_difference.wrapping_add(use_count);
                }
            }
        }
        trace!(c"Left predecessor has %d more uses than right\n".p(), use_count_difference);
        *if use_count_difference > 0 {
            current_block.predecessors_mut().index_mut(0)
        } else {
            current_block.predecessors_mut().index_mut(1)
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
    pub range: Ptr<LiveRange>,
    /// +1 if used in the left predecessor, -1 if used in the right predecessor.
    pub use_count_delta: i32,
}

impl LinearScanAllocator {
    pub unsafe fn check_conflict(
        &self,
        rep: MachineRepresentation,
        reg: i32,
        to_be_live: Ptr<RangeRegisterSmallMap>,
    ) -> bool {
        let begin = SmallMapI32TopLevelLiveRange::begin(&*to_be_live);
        let end = SmallMapI32TopLevelLiveRange::end(&*to_be_live);
        while !begin
            .eq::<__tree_const_iterator<__value_type<Ptr<TopLevelLiveRange>, i32>, Ptr<TreeNodeI32TopLevelLiveRange>>>(
                end.p(),
            )
        {
            let pair { first: range, second: expected_reg } = *begin.deref();
            if self.data().config().are_aliases(range.representation(), expected_reg, rep, reg) {
                return true;
            }
            begin.inc();
        }
        false
    }

    pub unsafe fn compute_state_from_many_predecessors(
        &self,
        current_block: Ptr<InstructionBlock>,
        to_be_live: Ptr<RangeRegisterSmallMap>,
    ) {
        // Typically this map is very small, e.g., on JetStream2 it has at most 3
        // elements ~80% of the time and at most 8 elements ~94% of the time.
        // Thus use a `SmallZoneMap` to avoid allocations and because linear search
        // in an array is faster than map lookup for such small sizes.
        // We don't want too many inline elements though since `Vote` is pretty large.
        rt::object!(
            SmallZoneMap<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>,
            counts = <SmallZoneMap<
                Ptr<TopLevelLiveRange>,
                ComputeStateFromManyPredecessorsVote,
                TopLevelLiveRangeComparator,
            >>::construct(self.data().allocation_zone())
        );
        let mut deferred_blocks: i32 = 0;
        let range_2 = current_block.predecessors_mut();
        for pred in rt::values(range_2.begin_mut(), range_2.end_mut()) {
            if !self.consider_block_for_control_flow(current_block, pred) {
                // Back edges of a loop count as deferred here too.
                deferred_blocks = deferred_blocks.wrapping_add(1);
                continue;
            }
            let pred_state = self.data().get_spill_state(pred);
            for range in rt::values(pred_state.begin(), pred_state.end()) {
                // We might have spilled the register backwards, so the range we
                // stored might have lost its register. Ignore those.
                if !range.has_register_assigned() {
                    continue;
                }
                let toplevel = range.top_level_mut();
                let pair { first: it, second: inserted } =
                    counts.try_emplace(toplevel.p(), Ptr::to(&mut range.assigned_register()));
                if !inserted {
                    let p = it.arrow().second.count.p();
                    *p.m() = (*p).wrapping_add(1);
                    let p_2 =
                        it.arrow().second.used_registers.p().cast::<i32>().offset(range.assigned_register() as isize);
                    *p_2.m() = (*p_2).wrapping_add(1);
                }
            }
        }
        // Choose the live ranges from the majority.
        let majority = current_block.predecessor_count().wrapping_add(2).wrapping_sub(deferred_blocks as usize) / 2;
        let mut taken_registers: [bool; RegisterConfiguration::MAX_REGISTERS as usize] = [
            false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
            false, false, false, false, false, false, false, false, false, false, false, false, false, false, false,
            false, false,
        ];
        // DCHECK(to_be_live.empty());
        let assign_to_live = move |filter: Ptr<function_2<*mut TopLevelLiveRange>>,
                                   to_be_live: Ptr<RangeRegisterSmallMap>,
                                   taken_registers: Ptr<bool>| {
            let check_aliasing = matches!(FP_ALIASING, AliasingKind::Combine) && self.check_fp_aliasing();
            let begin = counts.begin();
            let end = counts.end();
            while !begin.eq::<__tree_iterator<
                __value_type<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>,
                Ptr<TreeNodeComputeStateFromManyPredecessorsVote>,
            >>(end)
            {
                'next: {
                    let val = begin.deref();
                    if !filter.call_2::<_, bool>(val.first) {
                        break 'next;
                    }
                    if val.second.count >= majority {
                        let mut register_max: i32 = 0;
                        let mut reg = UNASSIGNED_REGISTER;
                        let mut conflict = false;
                        let mut num_regs = self.num_registers();
                        let mut num_codes = self.num_allocatable_registers();
                        let mut codes = self.allocatable_register_codes();
                        let rep = val.first.representation();
                        if check_aliasing
                            && matches!(
                                rep,
                                MachineRepresentation::Float32
                                    | MachineRepresentation::Simd128
                                    | MachineRepresentation::Simd256
                            )
                        {
                            self.get_fp_register_set(rep, num_regs.p(), num_codes.p(), codes.p());
                        }
                        let mut idx: i32 = 0;
                        while idx < num_regs {
                            'next2: {
                                let uses = *val.second.used_registers.p().cast::<i32>().offset(idx as isize);
                                if uses == 0 {
                                    break 'next2;
                                }
                                if uses > register_max || (conflict && uses == register_max) {
                                    reg = idx;
                                    register_max = uses;
                                    conflict = if check_aliasing {
                                        self.check_conflict(rep, reg, to_be_live)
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
                            *taken_registers.offset(reg as isize).m() = true;
                        }
                        trace!(
                            c"Reset %d as live due vote %zu in %s\n".p(),
                            val.first.vreg(),
                            val.second.count,
                            self.register_name_machine_representation(reg, val.first.representation())
                        );
                        SmallMapI32TopLevelLiveRange::emplace::<Ptr<i32>, Ptr<TopLevelLiveRange>>(
                            &*to_be_live,
                            val.first.p(),
                            reg.p(),
                        );
                        // DCHECK(inserted);
                    }
                }
                begin.inc();
            }
        };
        // First round, process fixed registers, as these have precedence.
        // There is only one fixed range per register, so we cannot have
        // conflicts.
        assign_to_live(
            Ptr::to(
                &mut rt::scoped::<function_2<*mut TopLevelLiveRange>>(rt::function!(
                    |r: Ptr<TopLevelLiveRange>| r.is_fixed()
                ))
                .0,
            ),
            to_be_live,
            taken_registers.p().cast(),
        );
        // Second round, process the rest.
        assign_to_live(
            Ptr::to(
                &mut rt::scoped::<function_2<*mut TopLevelLiveRange>>(rt::function!(
                    |r: Ptr<TopLevelLiveRange>| !r.is_fixed()
                ))
                .0,
            ),
            to_be_live,
            taken_registers.p().cast(),
        );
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
    pub unsafe fn construct(&self, reg: i32) {
        self.m().count = 1;
        self.m().used_registers = [0; RegisterConfiguration::MAX_REGISTERS as usize];
        *self.used_registers.p().cast::<i32>().offset(reg as isize).m() = 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopLevelLiveRangeComparator {
    pub _empty: u8,
}

impl TopLevelLiveRangeComparator {
    #[inline]
    pub unsafe fn call(self, lhs: Ptr<TopLevelLiveRange>, rhs: Ptr<TopLevelLiveRange>) -> bool {
        lhs.vreg() < rhs.vreg()
    }
}

impl LinearScanAllocator {
    // Helper methods for choosing state after control flow events.

    pub unsafe fn consider_block_for_control_flow(
        &self,
        current_block: Ptr<InstructionBlock>,
        predecessor: RpoNumber,
    ) -> bool {
        // We ignore predecessors on back edges when looking for control flow effects,
        // as those lie in the future of allocation and we have no data yet. Also,
        // deferred bocks are ignored on deferred to non-deferred boundaries, as we do
        // not want them to influence allocation of non deferred code.
        predecessor.lt(current_block.rpo_number())
            && (current_block.is_deferred() || !self.code().instruction_block_at_mut(predecessor).is_deferred())
    }

    pub unsafe fn update_deferred_fixed_ranges(&self, block: Ptr<InstructionBlock>) {
        if block.is_deferred() {
            let max = LifetimePosition::instruction_from_instruction_index(self.last_deferred_instruction_index(block));
            // Adds range back to inactive, resolving resulting conflicts.
            let add_to_inactive = move |range: Ptr<LiveRange>| {
                self.add_to_inactive(range, range.start());
                let mut reg = range.assigned_register();
                // Splits other if it conflicts with range. Other is placed in unhandled
                // for later reallocation. Returns whether it was split.
                let split_conflicting = move |other: Ptr<LiveRange>| -> bool {
                    if other.top_level_mut().is_fixed() {
                        return false;
                    }
                    if self.registers_alias()
                        && !self.data().config().are_aliases(
                            range.representation(),
                            reg,
                            other.representation(),
                            other.assigned_register(),
                        )
                    {
                        return false;
                    }
                    // The inactive range might conflict, so check whether we need to
                    // split and spill. We can look for the first intersection, as there
                    // cannot be any intersections in the past, as those would have been a
                    // conflict then.
                    let next_start = range.first_intersection(other);
                    if !next_start.is_valid() || next_start.gt(max) {
                        // There is no conflict or the conflict is outside of the current
                        // stretch of deferred code. In either case we can ignore the
                        // inactive range.
                        return false;
                    }
                    // They overlap. So we need to split active and reschedule it
                    // for allocation.
                    trace!(
                        c"Resolving conflict of %d with deferred fixed for register %s\n".p(),
                        other.top_level_mut().vreg(),
                        self.register_name_machine_representation(other.assigned_register(), other.representation())
                    );
                    let split_off = other.split_at(next_start, self.data().allocation_zone());
                    // Try to get the same register after the deferred block.
                    split_off.set_controlflow_hint(other.assigned_register());
                    rt::dcheck!(split_off != other);
                    self.add_to_unhandled(split_off);
                    true
                };
                // Now check for conflicts in active and inactive ranges. We might have
                // conflicts in inactive, as we do not do this check on every block
                // boundary but only on deferred/non-deferred changes but inactive
                // live ranges might become live on any block boundary.
                let range_2 = self.active_live_ranges();
                for active in rt::each(range_2.begin_mut(), range_2.end_mut()) {
                    if !self.registers_alias() && active.assigned_register != reg {
                        continue;
                    }
                    if split_conflicting(active.range) {
                        active.m().next_end = *min(active.next_end.p(), Ptr::to(&mut active.range.end()));
                        self.m().next_active_ranges_change =
                            *min(self.next_active_ranges_change.p(), active.next_end.p());
                    }
                }
                let mut cur_reg: i32 = 0;
                while cur_reg < self.num_registers() {
                    'next: {
                        if !self.registers_alias() && cur_reg != reg {
                            break 'next;
                        }
                        let inactive = self.inactive_live_ranges(cur_reg);
                        let mut it = inactive.begin_mut();
                        while it != inactive.end_mut() && it.next_start.le(max) {
                            if split_conflicting(it.range) && it.range.end().le(it.next_start) {
                                // Nothing is left of it after the current position.
                                it = self.inactive_to_handled(inactive, it);
                            } else {
                                it = it.add(1);
                            }
                        }
                    }
                    cur_reg += 1;
                }
            };
            if matches!(self.mode(), RegisterKind::General) {
                let range_2 = self.data().fixed_live_ranges_mut();
                for current in rt::values(range_2.begin_mut(), range_2.end_mut()) {
                    if !current.is_null() {
                        if current.is_deferred_fixed() {
                            add_to_inactive(current.cast());
                        }
                    }
                }
            } else if matches!(self.mode(), RegisterKind::Double) {
                let range_2 = self.data().fixed_double_live_ranges_mut();
                for current in rt::values(range_2.begin_mut(), range_2.end_mut()) {
                    if !current.is_null() {
                        if current.is_deferred_fixed() {
                            add_to_inactive(current.cast());
                        }
                    }
                }
                if matches!(FP_ALIASING, AliasingKind::Combine) && self.check_fp_aliasing() {
                    let range_3 = self.data().fixed_float_live_ranges();
                    for current in rt::values(range_3.begin_mut(), range_3.end_mut()) {
                        if !current.is_null() {
                            if current.is_deferred_fixed() {
                                add_to_inactive(current.cast());
                            }
                        }
                    }
                    let range_4 = self.data().fixed_simd128_live_ranges();
                    for current in rt::values(range_4.begin_mut(), range_4.end_mut()) {
                        if !current.is_null() {
                            if current.is_deferred_fixed() {
                                add_to_inactive(current.cast());
                            }
                        }
                    }
                }
            } else {
                rt::dcheck!(matches!(RegisterAllocator::mode(self), RegisterKind::Simd128));
                let range_2 = self.data().fixed_simd128_live_ranges();
                for current in rt::values(range_2.begin_mut(), range_2.end_mut()) {
                    if !current.is_null() {
                        if current.is_deferred_fixed() {
                            add_to_inactive(current.cast());
                        }
                    }
                }
            }
        } else {
            // Remove all ranges.
            let mut reg: i32 = 0;
            while reg < self.num_registers() {
                let inactive = self.inactive_live_ranges(reg);
                inactive.erase_with_last(
                    remove_if_inactive_live_range(inactive.begin_mut(), inactive.end_mut(), |it: InactiveLiveRange| {
                        it.range.top_level_mut().is_deferred_fixed()
                    }),
                    inactive.end_mut(),
                );
                reg += 1;
            }
        }
    }

    pub unsafe fn has_non_deferred_predecessor(&self, block: Ptr<InstructionBlock>) -> bool {
        let range = block.predecessors_mut();
        for pred in rt::values(range.begin_mut(), range.end_mut()) {
            let pred_block = self.code().instruction_block_at_mut(pred);
            if !pred_block.is_deferred() {
                return true;
            }
        }
        false
    }

    /// Phase 4: compute register assignments.
    pub unsafe fn allocate_registers(&self) {
        rt::dcheck!(self.unhandled_live_ranges().empty());
        // DCHECK(active_live_ranges().empty());
        self.split_and_spill_ranges_defined_by_memory_operand();
        self.data().reset_spill_state();
        if FlagValues::TRACE_TURBO_ALLOC.to_value() {
            self.print_range_overview();
        }
        let live_ranges_size = self.data().live_ranges_mut().size();
        let range_2 = self.data().live_ranges_mut();
        for range in rt::values(range_2.begin_mut(), range_2.end_mut()) {
            // TODO(neis): crbug.com/831822
            let _cmp = live_ranges_size == self.data().live_ranges_mut().size();
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == data()->live_ranges().size()");
            if !self.can_process_range(range.cast()) {
                continue;
            }
            let mut to_add = range.cast::<LiveRange>();
            while !to_add.is_null() {
                if !to_add.spilled() {
                    self.add_to_unhandled(to_add);
                }
                to_add = to_add.next();
            }
        }
        if matches!(self.mode(), RegisterKind::General) {
            let range = self.data().fixed_live_ranges_mut();
            for current in rt::values(range.begin_mut(), range.end_mut()) {
                if !current.is_null() {
                    if current.is_deferred_fixed() {
                        continue;
                    }
                    self.add_to_inactive(current.cast(), current.start());
                }
            }
        } else if matches!(self.mode(), RegisterKind::Double) {
            let range = self.data().fixed_double_live_ranges_mut();
            for current in rt::values(range.begin_mut(), range.end_mut()) {
                if !current.is_null() {
                    if current.is_deferred_fixed() {
                        continue;
                    }
                    self.add_to_inactive(current.cast(), current.start());
                }
            }
            if matches!(FP_ALIASING, AliasingKind::Combine) && self.check_fp_aliasing() {
                let range_3 = self.data().fixed_float_live_ranges();
                for current in rt::values(range_3.begin_mut(), range_3.end_mut()) {
                    if !current.is_null() {
                        if current.is_deferred_fixed() {
                            continue;
                        }
                        self.add_to_inactive(current.cast(), current.start());
                    }
                }
                let range_4 = self.data().fixed_simd128_live_ranges();
                for current in rt::values(range_4.begin_mut(), range_4.end_mut()) {
                    if !current.is_null() {
                        if current.is_deferred_fixed() {
                            continue;
                        }
                        self.add_to_inactive(current.cast(), current.start());
                    }
                }
            }
        } else {
            rt::dcheck!(matches!(RegisterAllocator::mode(self), RegisterKind::Simd128));
            let range = self.data().fixed_simd128_live_ranges();
            for current in rt::values(range.begin_mut(), range.end_mut()) {
                if !current.is_null() {
                    if current.is_deferred_fixed() {
                        continue;
                    }
                    self.add_to_inactive(current.cast(), current.start());
                }
            }
        }
        let mut last_block = RpoNumber::from_int(0);
        let max_blocks = RpoNumber::from_int(self.code().instruction_block_count().wrapping_sub(1));
        let mut next_block_boundary = LifetimePosition::instruction_from_instruction_index(
            self.data().code().instruction_block_at_mut(last_block).last_instruction_index(),
        )
        .next_full_start();
        let mut in_deferred_block = false;
        // Process all ranges. We also need to ensure that we have seen all block
        // boundaries. Linear scan might have assigned and spilled ranges before
        // reaching the last block and hence we would ignore control flow effects for
        // those. Not only does this produce a potentially bad assignment, it also
        // breaks with the invariant that we undo spills that happen in deferred code
        // when crossing a deferred/non-deferred boundary.
        while !self.unhandled_live_ranges().empty() || last_block.lt(max_blocks) {
            self.data().tick_counter().tick_and_maybe_enter_safepoint();
            let current = self.unhandled_live_ranges().next_before(next_block_boundary);
            let position: LifetimePosition = if !current.is_null() { current.start() } else { next_block_boundary };
            // Check whether we just moved across a block boundary. This will trigger
            // when no range is left that starts before the current boundary.
            if current.is_null() {
                trace!(c"Processing boundary at %d leaving %d\n".p(), next_block_boundary.value(), last_block.to_int());
                // Forward state to before block boundary
                let end_of_block = next_block_boundary.prev_start().end();
                self.forward_state_to(end_of_block);
                // Remember this state.
                let current_block =
                    self.data().code().get_instruction_block(next_block_boundary.to_instruction_index());
                // Store current spill state (as the state at end of block). For
                // simplicity, we store the active ranges, e.g., the live ranges that
                // are not spilled.
                let spill_state = self.data().get_spill_state(last_block);
                // DCHECK(spill_state.empty());
                spill_state.reserve(self.active_live_ranges().size());
                let range_3 = self.active_live_ranges();
                for active in rt::each(range_3.begin_mut(), range_3.end_mut()) {
                    spill_state.push_back_copy(active.range.p());
                }
                // Only reset the state if this was not a direct fallthrough. Otherwise
                // control flow resolution will get confused (it does not expect changes
                // across fallthrough edges.).
                let fallthrough = current_block.predecessor_count() == 1
                    && current_block.predecessors_mut().index_mut(0).is_next(current_block.rpo_number());
                // When crossing a deferred/non-deferred boundary, we have to load or
                // remove the deferred fixed ranges from inactive.
                if in_deferred_block != current_block.is_deferred() {
                    in_deferred_block = current_block.is_deferred();
                    self.forward_state_to(next_block_boundary);
                    self.update_deferred_fixed_ranges(current_block);
                }
                // Allocation relies on the fact that each non-deferred block has at
                // least one non-deferred predecessor. Check this invariant here.
                rt::dcheck!(!!current_block.is_deferred() || self.has_non_deferred_predecessor(current_block));
                if !fallthrough {
                    // We are currently at next_block_boundary - 1. Move the state to the
                    // actual block boundary position. In particular, we have to
                    // reactivate inactive ranges so that they get rescheduled for
                    // allocation if they were not live at the predecessors.
                    self.forward_state_to(next_block_boundary);
                    rt::object!(to_be_live = RangeRegisterSmallMap::construct(self.allocation_zone()));
                    // If we end up deciding to use the state of the immediate
                    // predecessor, it is better not to perform a change. It would lead to
                    // the same outcome anyway.
                    // This may never happen on boundaries between deferred and
                    // non-deferred code, as we rely on explicit respill to ensure we
                    // spill at definition.
                    let mut no_change_required = false;
                    let pick_state_from = move |pred: RpoNumber, to_be_live: Ptr<RangeRegisterSmallMap>| -> bool {
                        trace!(c"Using information from B%d\n".p(), pred.to_int());
                        // If this is a fall-through that is not across a deferred
                        // boundary, there is nothing to do.
                        let is_noop = pred.is_next(current_block.rpo_number());
                        if !is_noop {
                            let spill_state = self.data().get_spill_state(pred);
                            trace!(c"Not a fallthrough. Adding %zu elements...\n".p(), spill_state.size());
                            let pred_end = LifetimePosition::gap_from_instruction_index(
                                self.code().instruction_block_at_mut(pred).code_end(),
                            );
                            // DCHECK(to_be_live.empty());
                            for range in rt::values(spill_state.begin_mut(), spill_state.end_mut()) {
                                // Filter out ranges that were split or had their register
                                // stolen by backwards working spill heuristics. These have
                                // been spilled after the fact, so ignore them.
                                if range.end().lt(pred_end) || !range.has_register_assigned() {
                                    continue;
                                }
                                SmallMapI32TopLevelLiveRange::emplace::<i32, TopLevelLiveRange>(
                                    &*to_be_live,
                                    Ptr::to(&mut range.top_level_mut()),
                                    Ptr::to(&mut range.assigned_register()),
                                );
                                // DCHECK(inserted);
                            }
                        }
                        is_noop
                    };
                    // Multiple cases here:
                    // 1) We have a single predecessor => this is a control flow split, so
                    //     just restore the predecessor state.
                    // 2) We have two predecessors => this is a conditional, so break ties
                    //     based on what to do based on forward uses, trying to benefit
                    //     the same branch if in doubt (make one path fast).
                    // 3) We have many predecessors => this is a switch. Compute union
                    //     based on majority, break ties by looking forward.
                    if current_block.predecessor_count() == 1 {
                        trace!(c"Single predecessor for B%d\n".p(), current_block.rpo_number().to_int());
                        no_change_required =
                            pick_state_from(*current_block.predecessors_mut().index_mut(0), to_be_live);
                    } else if current_block.predecessor_count() == 2 {
                        trace!(c"Two predecessors for B%d\n".p(), current_block.rpo_number().to_int());
                        // If one of the branches does not contribute any information,
                        // e.g. because it is deferred or a back edge, we can short cut
                        // here right away.
                        let chosen_predecessor: RpoNumber = if !self.consider_block_for_control_flow(
                            current_block,
                            *current_block.predecessors_mut().index_mut(0),
                        ) {
                            *current_block.predecessors_mut().index_mut(1)
                        } else if !self.consider_block_for_control_flow(
                            current_block,
                            *current_block.predecessors_mut().index_mut(1),
                        ) {
                            *current_block.predecessors_mut().index_mut(0)
                        } else {
                            self.choose_one_of_two_predecessor_states(current_block, next_block_boundary)
                        };
                        no_change_required = pick_state_from(chosen_predecessor, to_be_live);
                    } else {
                        // Merge at the end of, e.g., a switch.
                        self.compute_state_from_many_predecessors(current_block, to_be_live);
                    }
                    if !no_change_required {
                        self.spill_not_live_ranges(to_be_live, next_block_boundary);
                        self.reload_live_ranges(to_be_live, next_block_boundary);
                    }
                }
                // Update block information
                last_block = current_block.rpo_number();
                next_block_boundary =
                    LifetimePosition::instruction_from_instruction_index(current_block.last_instruction_index())
                        .next_full_start();
                // We might have created new unhandled live ranges, so cycle around the
                // loop to make sure we pick the top most range in unhandled for
                // processing.
                continue;
            }
            rt::dcheck!(!current.is_null());
            trace!(
                c"Processing interval %d:%d start=%d\n".p(),
                current.top_level_mut().vreg(),
                current.relative_id(),
                position.value()
            );
            // Now we can erase current, as we are sure to process it.
            self.unhandled_live_ranges().remove_next();
            if current.is_top_level() && self.try_reuse_spill_for_phi(current.top_level_mut()) {
                continue;
            }
            self.forward_state_to(position);
            rt::dcheck!(!current.has_register_assigned() && !current.spilled());
            self.process_current_range(current);
        }
        if FlagValues::TRACE_TURBO_ALLOC.to_value() {
            self.print_range_overview();
        }
    }

    pub unsafe fn set_live_range_assigned_register(&self, range: Ptr<LiveRange>, reg: i32) {
        self.data().mark_allocated(range.representation(), reg);
        range.set_assigned_register(reg);
        range.set_use_hints(reg);
        range.update_bundle_register(reg);
        if range.is_top_level() && range.top_level_mut().is_loop_phi() {
            self.data().get_phi_map_value_for_top_level_live_range(range.top_level_mut()).set_assigned_register(reg);
        }
    }

    /// Helper methods for updating the life range lists.
    pub unsafe fn add_to_active_with_next_end(&self, range: Ptr<LiveRange>, next_end: LifetimePosition) {
        trace!(
            c"Add live range %d:%d in %s to active\n".p(),
            range.top_level_mut().vreg(),
            range.relative_id(),
            self.register_name_machine_representation(range.assigned_register(), range.representation())
        );
        self.active_live_ranges().push_back(Ptr::to(&mut ActiveLiveRange {
            range,
            assigned_register: range.assigned_register(),
            next_end,
        }));
        self.m().next_active_ranges_change = *min(self.next_active_ranges_change.p(), next_end.p());
    }

    pub unsafe fn add_to_inactive(&self, range: Ptr<LiveRange>, next_start: LifetimePosition) {
        trace!(c"Add live range %d:%d to inactive\n".p(), range.top_level_mut().vreg(), range.relative_id());
        rt::dcheck!(range.has_register_assigned());
        self.m().next_inactive_ranges_change = *min(self.next_inactive_ranges_change.p(), next_start.p());
        // Keep `inactive_live_ranges` sorted.
        let inactive = self.inactive_live_ranges(range.assigned_register());
        let mut it = inactive.end_mut();
        while it != inactive.begin_mut() && next_start.lt(it.sub(1).next_start) {
            it = it.sub(1);
        }
        inactive.insert_ptr(it, 1, Ptr::to(&mut InactiveLiveRange { range, next_start }));
    }

    pub unsafe fn add_to_unhandled(&self, range: Ptr<LiveRange>) {
        if range.is_null() || range.is_empty() {
            return;
        }
        rt::dcheck!(!range.has_register_assigned() && !range.spilled());
        // DCHECK(allocation_finger <= range->Start());
        trace!(c"Add live range %d:%d to unhandled\n".p(), range.top_level_mut().vreg(), range.relative_id());
        (*self.unhandled_live_ranges()).add(range);
    }

    pub unsafe fn active_to_handled(&self, it: Ptr<ActiveLiveRange>) -> Ptr<ActiveLiveRange> {
        trace!(
            c"Moving live range %d:%d from active to handled\n".p(),
            it.range.top_level_mut().vreg(),
            it.range.relative_id()
        );
        self.active_live_ranges().erase(it)
    }

    pub unsafe fn inactive_to_handled(
        &self,
        inactive: Ptr<ZoneVector<InactiveLiveRange>>,
        it: Ptr<InactiveLiveRange>,
    ) -> Ptr<InactiveLiveRange> {
        trace!(
            c"Moving live range %d:%d from inactive to handled\n".p(),
            it.range.top_level_mut().vreg(),
            it.range.relative_id()
        );
        inactive.erase(it)
    }

    pub unsafe fn forward_state_to(&self, position: LifetimePosition) {
        if position.ge(self.next_active_ranges_change) {
            self.m().next_active_ranges_change = LifetimePosition::max_position();
            let active = self.active_live_ranges();
            let mut kept = active.begin_mut();
            for mut it in rt::values(active.begin_mut(), active.end_mut()) {
                if it.next_end.le(position) {
                    if it.range.end().le(position) {
                        trace!(
                            c"Moving live range %d:%d from active to handled\n".p(),
                            it.range.top_level_mut().vreg(),
                            it.range.relative_id()
                        );
                        continue;
                    }
                    let mut next_change = LifetimePosition::new();
                    if !it.range.covers_with_next_change(position, next_change.p()) {
                        trace!(
                            c"Moving live range %d:%d from active to inactive\n".p(),
                            it.range.top_level_mut().vreg(),
                            it.range.relative_id()
                        );
                        self.add_to_inactive(it.range, next_change);
                        continue;
                    }
                    it.next_end = next_change;
                }
                self.m().next_active_ranges_change = *min(self.next_active_ranges_change.p(), it.next_end.p());
                *kept.m() = it;
                kept = kept.add(1);
            }
            active.erase_with_last(kept, active.end_mut());
        }
        if position.ge(self.next_inactive_ranges_change) {
            self.m().next_inactive_ranges_change = LifetimePosition::max_position();
            let mut reg: i32 = 0;
            while reg < self.num_registers() {
                let inactive = self.inactive_live_ranges(reg);
                // The others start after {position}, so nothing changes for them.
                while !inactive.empty() && inactive.front_mut().next_start.le(position) {
                    let range = inactive.front_mut().range;
                    let mut next_change = LifetimePosition::new();
                    if range.end().le(position) {
                        self.inactive_to_handled(inactive, inactive.begin_mut());
                    } else if range.covers_with_next_change(position, next_change.p()) {
                        trace!(
                            c"Moving live range %d:%d from inactive to active\n".p(),
                            range.top_level_mut().vreg(),
                            range.relative_id()
                        );
                        inactive.erase(inactive.begin_mut());
                        self.add_to_active_with_next_end(range, next_change);
                    } else {
                        // Move it behind those that start earlier.
                        let mut it = inactive.begin_mut();
                        while it.add(1) != inactive.end_mut() && it.add(1).next_start.lt(next_change) {
                            it.assign(it.add(1));
                            it = it.add(1);
                        }
                        it.assign_move(Ptr::to(&mut InactiveLiveRange { range, next_start: next_change }));
                    }
                }
                if !inactive.empty() {
                    self.m().next_inactive_ranges_change =
                        *min(self.next_inactive_ranges_change.p(), inactive.front_mut().next_start.p());
                }
                reg += 1;
            }
        }
    }

    pub unsafe fn last_deferred_instruction_index(&self, mut start: Ptr<InstructionBlock>) -> i32 {
        rt::dcheck!(start.is_deferred());
        let last_block = RpoNumber::from_int(self.code().instruction_block_count().wrapping_sub(1));
        while start.rpo_number().lt(last_block) {
            let next = self.code().instruction_block_at_mut(start.rpo_number().next());
            if !next.is_deferred() {
                break;
            }
            start = next;
        }
        start.last_instruction_index()
    }

    pub unsafe fn get_fp_register_set(
        &self,
        rep: MachineRepresentation,
        num_regs: Ptr<i32>,
        num_codes: Ptr<i32>,
        codes: Ptr<Ptr<i32>>,
    ) {
        rt::dcheck!(matches!(FP_ALIASING, AliasingKind::Combine));
        if matches!(rep, MachineRepresentation::Float32) {
            *num_regs.m() = self.data().config().num_float_registers();
            *num_codes.m() = self.data().config().num_allocatable_float_registers();
            *codes.m() = self.data().config().allocatable_float_codes();
        } else if matches!(rep, MachineRepresentation::Simd128) {
            *num_regs.m() = self.data().config().num_simd128_registers();
            *num_codes.m() = self.data().config().num_allocatable_simd128_registers();
            *codes.m() = self.data().config().allocatable_simd128_codes();
        } else if matches!(rep, MachineRepresentation::Simd256) {
            *num_regs.m() = self.data().config().num_simd256_registers();
            *num_codes.m() = self.data().config().num_allocatable_simd256_registers();
            *codes.m() = self.data().config().allocatable_simd256_codes();
        } else {
            unreachable!();
        }
    }

    pub unsafe fn get_simd128_register_set(&self, num_regs: Ptr<i32>, num_codes: Ptr<i32>, codes: Ptr<Ptr<i32>>) {
        rt::dcheck!(matches!(FP_ALIASING, AliasingKind::Independent));
        *num_regs.m() = self.data().config().num_simd128_registers();
        *num_codes.m() = self.data().config().num_allocatable_simd128_registers();
        *codes.m() = self.data().config().allocatable_simd128_codes();
    }

    /// Computes the lifetime position until which each register of range's
    /// representation is free (or `max_position` if it has no conflicts).
    /// Results are populated in `free_until_pos`.
    pub unsafe fn find_free_registers_for_range(&self, range: Ptr<LiveRange>, positions: Vector<LifetimePosition>) {
        let mut num_regs_for_rep = self.num_registers();
        let mut num_codes_unused = self.num_allocatable_registers();
        let mut codes_unused = self.allocatable_register_codes();
        let rep = range.representation();
        if matches!(FP_ALIASING, AliasingKind::Combine)
            && matches!(rep, MachineRepresentation::Float32 | MachineRepresentation::Simd128)
        {
            self.get_fp_register_set(rep, num_regs_for_rep.p(), num_codes_unused.p(), codes_unused.p());
        } else if matches!(FP_ALIASING, AliasingKind::Independent) && matches!(rep, MachineRepresentation::Simd128) {
            self.get_simd128_register_set(num_regs_for_rep.p(), num_codes_unused.p(), codes_unused.p());
        }
        // DCHECK_GE(positions.length(), num_regs_for_rep);
        // All registers are considered free until the end initially, and refined
        // below by checking registers already assigned to active and inactive ranges.
        let mut i: i32 = 0;
        while i < num_regs_for_rep {
            *positions.index(i as usize).m() = LifetimePosition::max_position();
            i += 1;
        }
        if !self.registers_alias() {
            let range_2 = self.active_live_ranges();
            for active in rt::each(range_2.begin_mut(), range_2.end_mut()) {
                *positions.index(active.assigned_register as usize).m() =
                    LifetimePosition::gap_from_instruction_index(0);
                trace!(
                    c"Register %s is free until pos %d (1) due to %d\n".p(),
                    self.register_name_machine_representation(active.assigned_register, active.range.representation()),
                    LifetimePosition::gap_from_instruction_index(0).value(),
                    active.range.top_level_mut().vreg()
                );
            }
            let mut cur_reg: i32 = 0;
            while cur_reg < self.num_registers() {
                'next: {
                    if (*positions.index(cur_reg as usize)).eq(LifetimePosition::gap_from_instruction_index(0)) {
                        break 'next;
                    }
                    *positions.index(cur_reg as usize).m() = self.free_until(cur_reg, range);
                    trace!(
                        c"Register %s is free until pos %d (2)\n".p(),
                        self.register_name_machine_representation(cur_reg, rep),
                        positions.index(cur_reg as usize).value()
                    );
                }
                cur_reg += 1;
            }
            return;
        }
        let range_2 = self.active_live_ranges();
        for active in rt::each(range_2.begin_mut(), range_2.end_mut()) {
            let mut alias_base_index: i32 = -1;
            let mut aliases = self.data().config().get_aliases(
                active.range.representation(),
                active.assigned_register,
                rep,
                alias_base_index.p(),
            );
            rt::dcheck!(aliases > 0 || (aliases == 0 && alias_base_index == -1));
            while {
                let v = aliases;
                aliases = v.wrapping_sub(1);
                v
            } != 0
            {
                let aliased_reg = alias_base_index.wrapping_add(aliases);
                *positions.index(aliased_reg as usize).m() = LifetimePosition::gap_from_instruction_index(0);
                trace!(
                    c"Register %s is free until pos %d (1) due to %d\n".p(),
                    self.register_name_machine_representation(aliased_reg, rep),
                    LifetimePosition::gap_from_instruction_index(0).value(),
                    active.range.top_level_mut().vreg()
                );
            }
        }
        let mut cur_reg: i32 = 0;
        while cur_reg < self.num_registers() {
            let range_3 = self.inactive_live_ranges(cur_reg);
            for inactive in rt::each(range_3.begin_mut(), range_3.end_mut()) {
                rt::dcheck!(inactive.range.end().gt(range.start()));
                rt::dcheck!(inactive.range.assigned_register() == cur_reg);
                let next_intersection = self.first_intersection(inactive, range);
                if !next_intersection.is_valid() {
                    continue;
                }
                let mut alias_base_index: i32 = -1;
                let mut aliases = self.data().config().get_aliases(
                    inactive.range.representation(),
                    cur_reg,
                    rep,
                    alias_base_index.p(),
                );
                rt::dcheck!(aliases > 0 || (aliases == 0 && alias_base_index == -1));
                while {
                    let v = aliases;
                    aliases = v.wrapping_sub(1);
                    v
                } != 0
                {
                    let aliased_reg = alias_base_index.wrapping_add(aliases);
                    *positions.index(aliased_reg as usize).m() =
                        *min(positions.index(aliased_reg as usize), next_intersection.p());
                    trace!(
                        c"Register %s is free until pos %d (2)\n".p(),
                        self.register_name_machine_representation(aliased_reg, rep),
                        positions.index(aliased_reg as usize).value()
                    );
                }
            }
            cur_reg += 1;
        }
    }

    /// The first position that both have, for a range that starts at the current
    /// position.
    pub unsafe fn first_intersection(
        &self,
        inactive: Ptr<InactiveLiveRange>,
        range: Ptr<LiveRange>,
    ) -> LifetimePosition {
        // The inactive range has nothing between the current position, where {range}
        // starts, and its next start. If {range} is live there without a hole, that
        // is where they meet, and neither has to be searched.
        if inactive.next_start.lt(range.intervals().front().end()) {
            rt::dcheck!({
                let a_1 = inactive.range.first_intersection(range);
                inactive.next_start.eq(a_1)
            });
            return inactive.next_start;
        }
        inactive.range.first_intersection(range)
    }

    /// The same for a single register that no active range has, if registers don't
    /// alias.
    pub unsafe fn free_until(&self, reg: i32, range: Ptr<LiveRange>) -> LifetimePosition {
        rt::dcheck!(!self.registers_alias());
        let mut free_until = LifetimePosition::max_position();
        // No need to carry out intersections behind the end of the range.
        let mut limit = range.end();
        let range_2 = self.inactive_live_ranges(reg);
        for inactive in rt::each(range_2.begin_mut(), range_2.end_mut()) {
            rt::dcheck!(inactive.range.end().gt(range.start()));
            rt::dcheck!(inactive.range.assigned_register() == reg);
            if limit.le(inactive.next_start) {
                break;
            }
            let next_intersection = self.first_intersection(inactive, range);
            if !next_intersection.is_valid() {
                continue;
            }
            free_until = *min(free_until.p(), next_intersection.p());
            limit = *min(limit.p(), free_until.p());
        }
        free_until
    }

    /// High-level register allocation summary:
    ///
    /// We attempt to first allocate the preferred (hint) register. If that is not
    /// possible, we find a register that's free, and allocate that. If that's not
    /// possible, we search for a register to steal from a range that was allocated.
    /// The goal is to optimize for throughput by avoiding register-to-memory moves,
    /// which are expensive.
    pub unsafe fn process_current_range(&self, current: Ptr<LiveRange>) {
        if !self.registers_alias() {
            // Mostly the hinted register is free, then the others don't matter.
            let mut hint_reg: i32 = 0;
            if self.register_from_hints(current, hint_reg.p())
                && none_of_ptr(
                    self.active_live_ranges().begin_mut(),
                    self.active_live_ranges().end_mut(),
                    move |active: ActiveLiveRange| active.assigned_register == hint_reg,
                )
                && self.free_until(hint_reg, current).ge(current.end())
            {
                trace!(
                    c"Assigning preferred reg %s to live range %d:%d\n".p(),
                    self.register_name_machine_representation(hint_reg, current.representation()),
                    current.top_level_mut().vreg(),
                    current.relative_id()
                );
                self.set_live_range_assigned_register(current, hint_reg);
                self.add_to_active(current);
                return;
            }
        }
        let mut free_until_pos = array::<LifetimePosition, 32>::new_2();
        self.find_free_registers_for_range(current, Vector::from_array(free_until_pos.p()));
        if !self.try_allocate_preferred_reg(current, Vector::from_array(free_until_pos.p())) {
            if !self.try_allocate_free_reg(current, Vector::from_array(free_until_pos.p())) {
                self.allocate_blocked_reg(current);
            }
        }
        if current.has_register_assigned() {
            self.add_to_active(current);
        }
    }

    pub unsafe fn register_from_hints(&self, range: Ptr<LiveRange>, reg: Ptr<i32>) -> bool {
        range.register_from_control_flow(reg) || range.register_from_first_hint(reg) || range.register_from_bundle(reg)
    }

    pub unsafe fn try_allocate_preferred_reg(
        &self,
        current: Ptr<LiveRange>,
        free_until_pos: Vector<LifetimePosition>,
    ) -> bool {
        let mut hint_register: i32 = 0;
        if self.register_from_hints(current, hint_register.p()) {
            if FlagValues::TRACE_TURBO_ALLOC.to_value() {
                printf(
                    c"Found reg hint %s (free until [%d) for live range %d:%d (end %d[).\n".p(),
                    rt::va!(
                        self.register_name_machine_representation(hint_register, current.representation()),
                        free_until_pos.index(hint_register as usize).value(),
                        current.top_level_mut().vreg(),
                        current.relative_id(),
                        current.end().value()
                    ),
                );
            }
            // The desired register is free until the end of the current live range.
            if (*free_until_pos.index(hint_register as usize)).ge(current.end()) {
                trace!(
                    c"Assigning preferred reg %s to live range %d:%d\n".p(),
                    self.register_name_machine_representation(hint_register, current.representation()),
                    current.top_level_mut().vreg(),
                    current.relative_id()
                );
                self.set_live_range_assigned_register(current, hint_register);
                return true;
            }
        }
        false
    }

    pub unsafe fn pick_register_that_is_available_longest(
        &self,
        current: Ptr<LiveRange>,
        hint_reg: i32,
        free_until_pos: Vector<LifetimePosition>,
    ) -> i32 {
        let mut num_regs: i32 = 0; // used only for the call to get_fp_register_set.
        let mut num_codes = self.num_allocatable_registers();
        let mut codes = self.allocatable_register_codes();
        let rep = current.representation();
        if matches!(FP_ALIASING, AliasingKind::Combine)
            && matches!(rep, MachineRepresentation::Float32 | MachineRepresentation::Simd128)
        {
            self.get_fp_register_set(rep, num_regs.p(), num_codes.p(), codes.p());
        } else if matches!(FP_ALIASING, AliasingKind::Independent) && matches!(rep, MachineRepresentation::Simd128) {
            self.get_simd128_register_set(num_regs.p(), num_codes.p(), codes.p());
        }
        // DCHECK_GE(free_until_pos.length(), num_codes);
        // Find the register which stays free for the longest time. Check for
        // the hinted register first, as we might want to use that one. Only
        // count full instructions for free ranges, as an instruction's internal
        // positions do not help but might shadow a hinted register. This is
        // typically the case for function calls, where all registered are
        // cloberred after the call except for the argument registers, which are
        // set before the call. Hence, the argument registers always get ignored,
        // as their available time is shorter.
        //
        // Of registers that stay free equally long, prefer the hinted one, then those
        // that have no fixed uses, to avoid blocking later hints. We use the first
        // register that has no fixed uses to ensure we use byte addressable registers
        // in ia32 first.
        //
        // All of that goes into one number, since which register is free for longer is
        // different each time and a branch on it is often predicted wrong.
        let rank = move |reg: i32| -> i32 {
            let has_fixed_use = if self.registers_alias() {
                self.data().has_fixed_use(rep, reg) as u32
            } else {
                self.fixed_uses.wrapping_shr(reg as u32) & 1
            } != 0;
            free_until_pos
                .index(reg as usize)
                .to_instruction_index()
                .wrapping_mul(4)
                .wrapping_add(if reg == hint_reg { 2 } else { 0 })
                .wrapping_add(if has_fixed_use { 0 } else { 1 })
        };
        let mut reg: i32 = if hint_reg == UNASSIGNED_REGISTER { *codes.add(0) } else { hint_reg };
        let mut best_rank: i32 = rank(reg);
        let mut i: i32 = 0;
        while i < num_codes {
            let code = *codes.offset(i as isize);
            let code_rank: i32 = rank(code);
            trace!(
                c"Register %s in free until %d\n".p(),
                self.register_name_machine_representation(code, current.representation()),
                free_until_pos.index(code as usize).to_instruction_index()
            );
            reg = if code_rank > best_rank { code } else { reg };
            best_rank = best_rank.max(code_rank);
            i += 1;
        }
        reg
    }

    pub unsafe fn try_allocate_free_reg(
        &self,
        current: Ptr<LiveRange>,
        free_until_pos: Vector<LifetimePosition>,
    ) -> bool {
        // Compute register hint, if such exists.
        let mut hint_reg = UNASSIGNED_REGISTER;
        self.register_from_hints(current, hint_reg.p());
        let reg = self.pick_register_that_is_available_longest(current, hint_reg, free_until_pos);
        let pos = *free_until_pos.index(reg as usize);
        if pos.le(current.start()) {
            // All registers are blocked.
            return false;
        }
        if pos.lt(current.end()) {
            // Register reg is available at the range start but becomes blocked before
            // the range end. Split current before the position where it becomes
            // blocked. Shift the split position to the last gap position. This is to
            // ensure that if a connecting move is needed, that move coincides with the
            // start of the range that it defines. See crbug.com/1182985.
            let gap_pos: LifetimePosition = if pos.is_gap_position() { pos } else { pos.full_start().end() };
            if gap_pos.le(current.start()) {
                return false;
            }
            let tail = self.split_range_at(current, gap_pos);
            self.add_to_unhandled(tail);
            // Try to allocate preferred register once more.
            if self.try_allocate_preferred_reg(current, free_until_pos) {
                return true;
            }
        }
        // Register reg is available at the range start and is free until the range
        // end.
        rt::dcheck!(pos.ge(current.end()));
        trace!(
            c"Assigning free reg %s to live range %d:%d\n".p(),
            self.register_name_machine_representation(reg, current.representation()),
            current.top_level_mut().vreg(),
            current.relative_id()
        );
        self.set_live_range_assigned_register(current, reg);
        true
    }

    pub unsafe fn allocate_blocked_reg(&self, current: Ptr<LiveRange>) {
        let register_use = current.next_register_position(current.start());
        if register_use.is_null() {
            // There is no use in the current live range that requires a register.
            // We can just spill it.
            let mut begin_spill: Ptr<LiveRange> = Ptr::null();
            let spill_pos = self.find_optimal_spilling_pos(current, current.start(), begin_spill.p());
            self.maybe_spill_previous_ranges(begin_spill, spill_pos, current);
            self.spill(current);
            return;
        }
        let rep = current.representation();
        // use_pos keeps track of positions a register/alias is used at.
        // block_pos keeps track of positions where a register/alias is blocked
        // from.
        let mut use_pos = array::<LifetimePosition, 32>::new_2();
        use_pos.fill(Ptr::to(&mut LifetimePosition::max_position()));
        let block_pos = array::<LifetimePosition, 32>::new_2();
        block_pos.fill(Ptr::to(&mut LifetimePosition::max_position()));
        let range_2 = self.active_live_ranges();
        for active in rt::each(range_2.begin_mut(), range_2.end_mut()) {
            let range = active.range;
            let mut cur_reg = active.assigned_register;
            let is_fixed_or_cant_spill = range.top_level_mut().is_fixed() || !range.can_be_spilled(current.start());
            if !matches!(FP_ALIASING, AliasingKind::Combine) || !self.check_fp_aliasing() {
                if is_fixed_or_cant_spill {
                    let from = LifetimePosition::gap_from_instruction_index(0);
                    let to = use_pos.index_mut(cur_reg as usize);
                    *to.m() = from;
                    let to_2 = block_pos.index_mut(cur_reg as usize);
                    *to_2.m() = *to;
                } else {
                    // DCHECK_NE(LifetimePosition::gap_from_instruction_index(0), block_pos[cur_reg]);
                    *use_pos.index_mut(cur_reg as usize).m() =
                        range.next_lifetime_position_register_is_beneficial(Ptr::to(&mut current.start()));
                }
            } else {
                let mut alias_base_index: i32 = -1;
                let mut aliases =
                    self.data().config().get_aliases(range.representation(), cur_reg, rep, alias_base_index.p());
                rt::dcheck!(aliases > 0 || (aliases == 0 && alias_base_index == -1));
                while {
                    let v = aliases;
                    aliases = v.wrapping_sub(1);
                    v
                } != 0
                {
                    let aliased_reg = alias_base_index.wrapping_add(aliases);
                    if is_fixed_or_cant_spill {
                        let from = LifetimePosition::gap_from_instruction_index(0);
                        let to = use_pos.index_mut(aliased_reg as usize);
                        *to.m() = from;
                        let to_2 = block_pos.index_mut(aliased_reg as usize);
                        *to_2.m() = *to;
                    } else {
                        let mut t = rt::room!(LifetimePosition);
                        let mut t_2 = rt::room!(LifetimePosition);
                        let from = min(block_pos.index_mut(aliased_reg as usize), {
                            t_2 = range.next_lifetime_position_register_is_beneficial({
                                t = current.start();
                                t.p()
                            });
                            t_2.p()
                        });
                        let to = use_pos.index_mut(aliased_reg as usize);
                        *to.m() = *from;
                    }
                }
            }
        }
        let mut cur_reg: i32 = 0;
        while cur_reg < self.num_registers() {
            let range_3 = self.inactive_live_ranges(cur_reg);
            for inactive in rt::each(range_3.begin_mut(), range_3.end_mut()) {
                let range = inactive.range;
                rt::dcheck!(range.end().gt(current.start()));
                rt::dcheck!(range.assigned_register() == cur_reg);
                // Don't perform costly intersections if they are guaranteed to not update
                // block_pos or use_pos.
                // TODO(mtrofin): extend to aliased ranges, too.
                if !self.registers_alias() {
                    // DCHECK_LE(use_pos[cur_reg], block_pos[cur_reg]);
                    if (*block_pos.index_mut(cur_reg as usize)).le(inactive.next_start) {
                        break;
                    }
                }
                let is_fixed = range.top_level_mut().is_fixed();
                if !self.registers_alias() {
                    if !is_fixed && (*use_pos.index_mut(cur_reg as usize)).le(inactive.next_start) {
                        continue;
                    }
                }
                let next_intersection = self.first_intersection(inactive, current);
                if !next_intersection.is_valid() {
                    continue;
                }
                if !matches!(FP_ALIASING, AliasingKind::Combine) || !self.check_fp_aliasing() {
                    if is_fixed {
                        *block_pos.index_mut(cur_reg as usize).m() =
                            *min(block_pos.index_mut(cur_reg as usize), next_intersection.p());
                        *use_pos.index_mut(cur_reg as usize).m() =
                            *min(block_pos.index_mut(cur_reg as usize), use_pos.index_mut(cur_reg as usize));
                    } else {
                        *use_pos.index_mut(cur_reg as usize).m() =
                            *min(use_pos.index_mut(cur_reg as usize), next_intersection.p());
                    }
                } else {
                    let mut alias_base_index: i32 = -1;
                    let mut aliases =
                        self.data().config().get_aliases(range.representation(), cur_reg, rep, alias_base_index.p());
                    rt::dcheck!(aliases > 0 || (aliases == 0 && alias_base_index == -1));
                    while {
                        let v = aliases;
                        aliases = v.wrapping_sub(1);
                        v
                    } != 0
                    {
                        let aliased_reg = alias_base_index.wrapping_add(aliases);
                        if is_fixed {
                            *block_pos.index_mut(aliased_reg as usize).m() =
                                *min(block_pos.index_mut(aliased_reg as usize), next_intersection.p());
                            *use_pos.index_mut(aliased_reg as usize).m() = *min(
                                block_pos.index_mut(aliased_reg as usize),
                                use_pos.index_mut(aliased_reg as usize),
                            );
                        } else {
                            *use_pos.index_mut(aliased_reg as usize).m() =
                                *min(use_pos.index_mut(aliased_reg as usize), next_intersection.p());
                        }
                    }
                }
            }
            cur_reg += 1;
        }
        // Compute register hint if it exists.
        let mut hint_reg = UNASSIGNED_REGISTER;
        if !(current.register_from_control_flow(hint_reg.p()) || register_use.hint_register(hint_reg.p())) {
            current.register_from_bundle(hint_reg.p());
        }
        let reg = self.pick_register_that_is_available_longest(current, hint_reg, Vector::from_array(use_pos.p()));
        if (*use_pos.index_mut(reg as usize)).lt(register_use.pos()) {
            // If there is a gap position before the next register use, we can
            // spill until there. The gap position will then fit the fill move.
            if LifetimePosition::exists_gap_position_between(current.start(), register_use.pos()) {
                self.spill_between(current, current.start(), register_use.pos());
                return;
            }
        }
        // When in a deferred block avoid stealing registers beyond the current
        // deferred region. This is required as we otherwise might spill an inactive
        // range with a start outside of deferred code and that would not be reloaded.
        let mut new_end = current.end();
        let block = self.code().get_instruction_block(current.start().to_instruction_index());
        if block.is_deferred() {
            new_end = *min(
                new_end.p(),
                Ptr::to(
                    &mut LifetimePosition::instruction_from_instruction_index(
                        self.last_deferred_instruction_index(block),
                    )
                    .next_full_start(),
                ),
            );
        }
        // We couldn't spill until the next register use. Split before the register
        // is blocked, if applicable.
        if (*block_pos.index_mut(reg as usize)).lt(new_end) {
            // Register becomes blocked before the current range end. Split before that
            // position.
            new_end = block_pos.index_mut(reg as usize).start();
        }
        // If there is no register available at all, we can only spill this range.
        // Happens for instance on entry to deferred code where registers might
        // become blocked yet we aim to reload ranges.
        if new_end.eq(current.start()) {
            self.spill_between(current, new_end, register_use.pos());
            return;
        }
        // Split at the new end if we found one.
        if new_end.ne(current.end()) {
            let tail = self.split_between(current, current.start(), new_end);
            self.add_to_unhandled(tail);
        }
        // Register reg is not blocked for the whole range.
        // DCHECK(block_pos[reg] >= current->End());
        trace!(
            c"Assigning blocked reg %s to live range %d:%d\n".p(),
            self.register_name_machine_representation(reg, current.representation()),
            current.top_level_mut().vreg(),
            current.relative_id()
        );
        self.set_live_range_assigned_register(current, reg);
        // This register was not free. Thus we need to find and spill
        // parts of active and inactive live regions that use the same register
        // at the same lifetime positions as current.
        self.split_and_spill_intersecting(current);
    }

    pub unsafe fn split_and_spill_intersecting(&self, current: Ptr<LiveRange>) {
        rt::dcheck!(current.has_register_assigned());
        let reg = current.assigned_register();
        let split_pos = current.start();
        let mut it = self.active_live_ranges().begin_mut();
        while it != self.active_live_ranges().end_mut() {
            let range = it.range;
            if !self.registers_alias() {
                if it.assigned_register != reg {
                    it = it.add(1);
                    continue;
                }
            } else if !self.data().config().are_aliases(
                current.representation(),
                reg,
                range.representation(),
                range.assigned_register(),
            ) {
                it = it.add(1);
                continue;
            }
            let next_pos = range.next_register_position(current.start());
            let mut begin_spill: Ptr<LiveRange> = Ptr::null();
            let spill_pos = self.find_optimal_spilling_pos(range, split_pos, begin_spill.p());
            self.maybe_spill_previous_ranges(begin_spill, spill_pos, range);
            if next_pos.is_null() {
                self.spill_after(range, spill_pos);
            } else {
                // When spilling between spill_pos and next_pos ensure that the range
                // remains spilled at least until the start of the current live range.
                // This guarantees that we will not introduce new unhandled ranges that
                // start before the current range as this violates allocation invariants
                // and will lead to an inconsistent state of active and inactive
                // live-ranges: ranges are allocated in order of their start positions,
                // ranges are retired from active/inactive when the start of the
                // current live-range is larger than their end.
                rt::dcheck!(LifetimePosition::exists_gap_position_between(current.start(), next_pos.pos()));
                self.spill_between_until(range, spill_pos, current.start(), next_pos.pos());
            }
            it = self.active_to_handled(it);
        }
        let mut cur_reg: i32 = 0;
        while cur_reg < self.num_registers() {
            'next: {
                if !self.registers_alias() && cur_reg != reg {
                    break 'next;
                }
                let inactive = self.inactive_live_ranges(cur_reg);
                let mut it = inactive.begin_mut();
                while it != inactive.end_mut() {
                    let range = it.range;
                    if self.registers_alias()
                        && !self.data().config().are_aliases(
                            current.representation(),
                            reg,
                            range.representation(),
                            cur_reg,
                        )
                    {
                        it = it.add(1);
                        continue;
                    }
                    rt::dcheck!(range.end().gt(current.start()));
                    if range.top_level_mut().is_fixed() {
                        it = it.add(1);
                        continue;
                    }
                    let mut next_intersection = self.first_intersection(it, current);
                    if next_intersection.is_valid() {
                        let next_pos = range.next_register_position(current.start());
                        if next_pos.is_null() {
                            self.spill_after(range, split_pos);
                        } else {
                            next_intersection = *min(next_intersection.p(), Ptr::to(&mut next_pos.pos()));
                            self.spill_between(range, split_pos, next_intersection);
                        }
                        it = self.inactive_to_handled(inactive, it);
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
    pub unsafe fn try_reuse_spill_for_phi(&self, range: Ptr<TopLevelLiveRange>) -> bool {
        if !range.is_phi() {
            return false;
        }
        rt::dcheck!(!range.has_spill_operand());
        // Check how many operands belong to the same bundle as the output.
        let out_bundle = range.get_bundle();
        let phi_map_value = self.data().get_phi_map_value_for_top_level_live_range(range);
        let phi = phi_map_value.phi();
        let block = phi_map_value.block();
        // Count the number of spilled operands.
        let mut spilled_count: usize = 0;
        let mut i: usize = 0;
        while i < phi.operands().size() {
            'next: {
                let op = *phi.operands().index(i);
                let op_range = self.data().get_live_range_for(op);
                if !op_range.has_spill_range() || op_range.get_bundle() != out_bundle {
                    break 'next;
                }
                let pred = self.code().instruction_block_at_mut(*block.predecessors().index(i));
                let pred_end = LifetimePosition::instruction_from_instruction_index(pred.last_instruction_index());
                let op_range_child = op_range.get_child_covers(pred_end);
                if !op_range_child.is_null() && op_range_child.spilled() {
                    spilled_count = spilled_count.wrapping_add(1);
                }
            }
            i += 1;
        }
        // Only continue if more than half of the operands are spilled to the same
        // slot (because part of same bundle).
        if spilled_count.wrapping_mul(2) <= phi.operands().size() {
            return false;
        }
        // If the range does not need register soon, spill it to the merged
        // spill range.
        let mut next_pos = range.start();
        if next_pos.is_gap_position() {
            next_pos = next_pos.next_start();
        }
        let pos = range.next_use_position_register_is_beneficial(next_pos);
        if pos.is_null() {
            self.spill(range.cast());
            return true;
        } else if pos.pos().gt(range.start().next_start()) {
            self.spill_between(range.cast(), range.start(), pos.pos());
            return true;
        }
        false
    }

    /// Spill the given life range after position pos.
    pub unsafe fn spill_after(&self, range: Ptr<LiveRange>, pos: LifetimePosition) {
        let second_part = self.split_range_at(range, pos);
        self.spill(second_part);
    }

    /// Spill the given life range after position [start] and up to position [end].
    pub unsafe fn spill_between(&self, range: Ptr<LiveRange>, start: LifetimePosition, end: LifetimePosition) {
        self.spill_between_until(range, start, start, end);
    }

    /// Spill the given life range after position [start] and up to position [end].
    /// Range is guaranteed to be spilled at least until position [until].
    pub unsafe fn spill_between_until(
        &self,
        range: Ptr<LiveRange>,
        start: LifetimePosition,
        until: LifetimePosition,
        end: LifetimePosition,
    ) {
        check!(start.lt(end), c"start < end");
        let second_part = self.split_range_at(range, start);
        if second_part.start().lt(end) {
            // The split result intersects with [start, end[.
            // Split it at position between ]start+1, end[, spill the middle part
            // and put the rest to unhandled.

            // Make sure that the third part always starts after the start of the
            // second part, as that likely is the current position of the register
            // allocator and we cannot add ranges to unhandled that start before
            // the current position.
            let split_start = *max(Ptr::to(&mut second_part.start().end()), until.p());
            // If end is an actual use (which it typically is) we have to split
            // so that there is a gap before so that we have space for moving the
            // value into its position.
            // However, if we have no choice, split right where asked.
            let mut third_part_end = *max(split_start.p(), Ptr::to(&mut end.prev_start().end()));
            // Instead of spliting right after or even before the block boundary,
            // split on the boumndary to avoid extra moves.
            if self.data().is_block_boundary(end.start()) {
                third_part_end = *max(split_start.p(), Ptr::to(&mut end.start()));
            }
            let third_part = self.split_between(second_part, split_start, third_part_end);
            if get_instruction_block(self.data().code(), second_part.start()).is_deferred() {
                // Try to use the same register as before.
                trace!(
                    c"Setting control flow hint for %d:%d to %s\n".p(),
                    third_part.top_level_mut().vreg(),
                    third_part.relative_id(),
                    self.register_name_machine_representation(range.controlflow_hint(), range.representation())
                );
                third_part.set_controlflow_hint(range.controlflow_hint());
            }
            self.add_to_unhandled(third_part);
            // This can happen, even if we checked for start < end above, as we fiddle
            // with the end location. However, we are guaranteed to be after or at
            // until, so this is fine.
            if third_part != second_part {
                self.spill(second_part);
            }
        } else {
            // The split result does not intersect with [start, end[.
            // Nothing to spill. Just put it to unhandled as whole.
            self.add_to_unhandled(second_part);
        }
    }
}

impl OperandAssigner {
    pub unsafe fn construct(&self, data: Ptr<RegisterAllocationData>) { self.m().data = data; }

    /// Phase 5: assign spill slots.
    pub unsafe fn assign_spill_slots(&self) {
        let spill_ranges = ZoneVector::<Ptr<SpillRange>>::new(self.data().allocation_zone());
        let range_2 = self.data().live_ranges_mut();
        for at_1 in rt::each(range_2.begin_mut(), range_2.end_mut()) {
            let range = *at_1;
            rt::dcheck!(!range.is_null());
            if range.has_spill_range() {
                rt::dcheck!(!range.get_spill_range().is_null());
                spill_ranges.push_back(Ptr::to(&mut range.get_spill_range()));
            }
        }
        // At this point, the `SpillRange`s for all `TopLevelLiveRange`s should be
        // unique, since none have been merged yet.
        // DCHECK_EQ(spill_ranges.size(), std::set(spill_ranges.begin(), spill_ranges.end()).size());
        // Merge all `SpillRange`s that belong to the same `LiveRangeBundle`.
        let range_3 = self.data().live_ranges_mut();
        for at_2 in rt::each(range_3.begin_mut(), range_3.end_mut()) {
            let range = *at_2;
            self.data().tick_counter().tick_and_maybe_enter_safepoint();
            rt::dcheck!(!range.is_null());
            if !range.get_bundle().is_null() {
                range.get_bundle().merge_spill_ranges_and_clear();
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
        let mut end_nonempty =
            remove_if_ptr(spill_ranges.begin_mut(), spill_ranges.end_mut(), |range: Ptr<SpillRange>| range.is_empty());
        let mut range_it = spill_ranges.begin_mut();
        while range_it < end_nonempty {
            self.data().tick_counter().tick_and_maybe_enter_safepoint();
            let range = *range_it;
            rt::dcheck!(!range.is_empty());
            let max_retries: usize = 1000;
            let mut retries = max_retries;
            let mut stride: usize = 1;
            let mut other_it = range_it.add(1);
            while other_it < end_nonempty {
                let other = *other_it;
                rt::dcheck!(!other.is_empty());
                if range.try_merge(other) {
                    rt::dcheck!(other.is_empty());
                    end_nonempty = end_nonempty.sub(1);
                    iter_swap(other_it, end_nonempty);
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
        spill_ranges.erase_with_last(end_nonempty, spill_ranges.end_mut());
        // Allocate slots for the merged spill ranges.
        for range in rt::values(spill_ranges.begin_mut(), spill_ranges.end_mut()) {
            self.data().tick_counter().tick_and_maybe_enter_safepoint();
            rt::dcheck!(!range.is_empty());
            if !range.has_slot() {
                // Allocate a new operand referring to the spill slot, aligned to the
                // operand size.
                let width = range.byte_width();
                let index = self.data().frame().allocate_spill_slot(width, width, false);
                range.set_assigned_slot(index);
            }
        }
    }

    /// Phase 6: commit assignment.
    pub unsafe fn commit_assignment(&self) {
        let live_ranges_size = self.data().live_ranges_mut().size();
        let range_2 = self.data().live_ranges_mut();
        for top_range in rt::values(range_2.begin_mut(), range_2.end_mut()) {
            self.data().tick_counter().tick_and_maybe_enter_safepoint();
            // TODO(neis): crbug.com/831822
            let _cmp = live_ranges_size == self.data().live_ranges_mut().size();
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == data()->live_ranges().size()");
            rt::dcheck!(!top_range.is_null());
            if top_range.is_empty() {
                continue;
            }
            let mut spill_operand = InstructionOperand::new();
            if top_range.has_spill_operand() {
                let it = self.data().slot_for_const_range().find_mut(top_range.p());
                if map::ne(it, self.data().slot_for_const_range().end_mut()) {
                    spill_operand = it.arrow().second.base.base;
                } else {
                    spill_operand = *top_range.get_spill_operand();
                }
            } else if top_range.has_spill_range() {
                spill_operand = top_range.get_spill_range_operand().base.base;
            }
            if top_range.is_phi() {
                self.data()
                    .get_phi_map_value_for_top_level_live_range(top_range)
                    .commit_assignment(Ptr::to(&mut top_range.get_assigned_operand()));
            }
            let mut range = top_range.cast::<LiveRange>();
            while !range.is_null() {
                let assigned = range.get_assigned_operand();
                rt::dcheck!(!assigned.is_unallocated());
                range.convert_uses_to_operand(assigned.p(), spill_operand.p());
                range = range.next();
            }
            rt::dcheck!(!top_range.has_spill_operand() || !top_range.has_spill_move_insertion_locations());
        }
    }
}

impl ReferenceMapPopulator {
    pub unsafe fn construct(&self, data: Ptr<RegisterAllocationData>) { self.m().data = data; }

    pub unsafe fn safe_points_are_in_order(&self) -> bool {
        let mut safe_point: i32 = 0;
        let range = self.data().code().reference_maps();
        for map in rt::values(range.begin(), range.end()) {
            if safe_point > map.instruction_position() {
                return false;
            }
            safe_point = map.instruction_position();
        }
        true
    }

    /// Phase 9: compute values for pointer maps.
    pub unsafe fn populate_reference_maps(&self) {
        rt::dcheck!(self.safe_points_are_in_order());
        // Map all delayed references.
        let range_2 = self.data().delayed_references();
        for delayed_reference in rt::each(range_2.begin_mut(), range_2.end_mut()) {
            delayed_reference
                .map
                .record_reference(Ptr::to(&mut AllocatedOperand::cast_instruction_operand(delayed_reference.operand)));
        }
        // Iterate over all safe point positions and record a pointer
        // for all spilled live ranges at this point.
        let mut last_range_start: i32 = 0;
        let reference_maps = self.data().code().reference_maps();
        let mut first_it = reference_maps.begin();
        let live_ranges_size = self.data().live_ranges_mut().size();
        // Select subset of `TopLevelLiveRange`s to process, sort them by their start.
        let candidate_ranges = ZoneVector::<Ptr<TopLevelLiveRange>>::new(self.data().allocation_zone());
        candidate_ranges.reserve(self.data().live_ranges_mut().size());
        let range_3 = self.data().live_ranges_mut();
        for range in rt::values(range_3.begin_mut(), range_3.end_mut()) {
            // TODO(neis): crbug.com/831822
            let _cmp = live_ranges_size == self.data().live_ranges_mut().size();
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == data()->live_ranges().size()");
            rt::dcheck!(!range.is_null());
            // Skip non-reference values.
            if !self.data().code().is_reference(range.vreg()) {
                continue;
            }
            // Skip empty live ranges.
            if range.is_empty() {
                continue;
            }
            if range.has_preassigned_slot() {
                continue;
            }
            candidate_ranges.push_back_copy(range.p());
        }
        sort_with_comp_ptr::<LiveRangeOrdering, _>(
            candidate_ranges.begin_mut(),
            candidate_ranges.end_mut(),
            rt::zeroed!(LiveRangeOrdering),
        );
        for range in rt::values(candidate_ranges.begin_mut(), candidate_ranges.end_mut()) {
            // Find the extent of the range and its children.
            let start = range.start().to_instruction_index();
            let end = (*range.children().back()).end().to_instruction_index();
            // Ranges should be sorted, so that the first reference map in the current
            // live range has to be after {first_it}.
            rt::dcheck!(last_range_start <= start);
            last_range_start = start;
            // Step across all the safe points that are before the start of this range,
            // recording how far we step in order to save doing this for the next range.
            while first_it != reference_maps.end() {
                let map = *first_it;
                if map.instruction_position() >= start {
                    break;
                }
                first_it = first_it.add(1);
            }
            let mut spill_operand = InstructionOperand::new();
            if range.has_spill_operand() && !range.get_spill_operand().is_constant() {
                spill_operand = *range.get_spill_operand();
            } else if range.has_spill_range() {
                spill_operand = range.get_spill_range_operand().base.base;
            }
            // DCHECK(spill_operand.is_stack_slot());
            // DCHECK(can_be_tagged_or_compressed_pointer(AllocatedOperand::cast(spill_operand).representation()));
            if !spill_operand.is_invalid() {}
            let mut cur: Ptr<LiveRange> = Ptr::null();
            // Step through the safe points to see whether they are in the range.
            let mut it = first_it;
            'outer: while it != reference_maps.end() {
                'next: {
                    let map = *it;
                    let safe_point = map.instruction_position();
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
                        cur = range.get_child_covers(safe_point_pos);
                        found = !cur.is_null();
                    } else {
                        while !found {
                            if cur.covers(safe_point_pos) {
                                found = true;
                            } else {
                                let next = cur.next();
                                if next.is_null() || next.start().gt(safe_point_pos) {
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
                    let spill_index = range.spill_start_index();
                    if !spill_operand.is_invalid() && safe_point >= spill_index {
                        trace!(
                            c"Pointer for range %d (spilled at %d) at safe point %d\n".p(),
                            range.vreg(),
                            spill_index,
                            safe_point
                        );
                        map.record_reference(Ptr::to(&mut AllocatedOperand::cast_instruction_operand(
                            spill_operand.p(),
                        )));
                    }
                    if !cur.spilled() {
                        if FlagValues::TRACE_TURBO_ALLOC.to_value() {
                            printf(
                                c"Pointer in register for range %d:%d (start at %d) at safe point %d\n".p(),
                                rt::va!(range.vreg(), cur.relative_id(), cur.start().value(), safe_point),
                            );
                        }
                        let operand = cur.get_assigned_operand();
                        rt::dcheck!(!operand.is_stack_slot());
                        rt::dcheck!(can_be_tagged_or_compressed_pointer(
                            AllocatedOperand::cast_instruction_operand(operand.p()).base.representation()
                        ));
                        map.record_reference(Ptr::to(&mut AllocatedOperand::cast_instruction_operand(operand.p())));
                    }
                }
                it = it.add(1);
            }
        }
    }
}

impl LiveRangeConnector {
    pub unsafe fn construct(&self, data: Ptr<RegisterAllocationData>) { self.m().data = data; }

    pub unsafe fn can_eagerly_resolve_control_flow(&self, block: Ptr<InstructionBlock>) -> bool {
        if block.predecessor_count() != 1 {
            return false;
        }
        block.predecessors().index(0).is_next(block.rpo_number())
    }

    /// Phase 8: insert moves to connect ranges across basic blocks, when the
    /// control flow between them cannot be trivially resolved, such as joining
    /// branches. Also determines whether to spill at the definition or later, and
    /// adds spill moves to the gaps in the schedule.
    pub unsafe fn resolve_control_flow(&self, local_zone: Ptr<Zone>) {
        // A value needs a move on the edge to a block if it is in a register at the
        // start of the block, and somewhere else at the end of the predecessor. So
        // only live ranges that were split matter, and of these only the parts in a
        // register. There are far fewer of them than there are values live at the
        // start of all blocks.
        let block_starts = ZoneVector::<BlockStart>::new(local_zone);
        let range_2 = self.code().instruction_blocks();
        for at_1 in rt::each(range_2.begin(), range_2.end()) {
            let block = *at_1;
            if block.predecessor_count() == 0 {
                continue;
            }
            if self.can_eagerly_resolve_control_flow(block) {
                continue;
            }
            block_starts.push_back(Ptr::to(&mut BlockStart {
                position: LifetimePosition::gap_from_instruction_index(block.first_instruction_index()),
                block,
            }));
        }
        if !block_starts.empty() {
            // An end that is behind all live ranges.
            block_starts
                .push_back(Ptr::to(&mut BlockStart { position: LifetimePosition::max_position(), block: Ptr::null() }));
            let range_3 = self.data().live_ranges_mut();
            for top in rt::values(range_3.begin_mut(), range_3.end_mut()) {
                if top.next().is_null() {
                    continue;
                }
                self.data().tick_counter().tick_and_maybe_enter_safepoint();
                let mut block_start = block_starts.begin_mut();
                let mut range = top.cast::<LiveRange>();
                while !range.is_null() {
                    'next: {
                        if range.spilled() {
                            break 'next;
                        }
                        if range.end().le(block_start.position) {
                            break 'next;
                        }
                        let range_4 = range.intervals();
                        for interval in rt::each(range_4.begin(), range_4.end()) {
                            block_start =
                                Self::first_block_start_from(block_start, block_starts.end_mut(), interval.start());
                            while block_start.position.lt(interval.end()) {
                                self.connect_with_predecessors(top, range, block_start);
                                block_start = block_start.add(1);
                            }
                        }
                    }
                    range = range.next();
                }
            }
        }
        let live_ranges_size = self.data().live_ranges_mut().size();
        rt::object!(spill_placer = SpillPlacer::construct(self.data(), local_zone));
        let mut range = self.data().live_ranges_mut();
        for top in rt::values(range.begin_mut(), range.end_mut()) {
            // TODO(neis): crbug.com/831822
            let _cmp = live_ranges_size == self.data().live_ranges_mut().size();
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == data()->live_ranges().size()");
            rt::dcheck!(!top.is_null());
            if top.is_empty() {
                continue;
            }
            if top.has_spill_range() {
                (*spill_placer).add(top);
            }
        }
    }

    /// The first of the sorted block starts that isn't before {position}.
    pub unsafe fn first_block_start_from(
        mut from: Ptr<BlockStart>,
        end: Ptr<BlockStart>,
        position: LifetimePosition,
    ) -> Ptr<BlockStart> {
        // Mostly it is one of the next.
        let mut i: i32 = 0;
        while i < 4 {
            if position.le(from.position) {
                return from;
            }
            i += 1;
            from = from.add(1);
        }
        lower_bound_with_comp_2(from, end, position.p(), |start: BlockStart, pos: LifetimePosition| {
            start.position.lt(pos)
        })
    }

    /// Connects {cur_range}, a part of {top} that is in a register at the start of
    /// the block, with the parts that are live at the ends of the predecessors.
    pub unsafe fn connect_with_predecessors(
        &self,
        top: Ptr<TopLevelLiveRange>,
        cur_range: Ptr<LiveRange>,
        start: Ptr<BlockStart>,
    ) {
        let block = start.block;
        let cur_start = start.position;
        let live_in = *self.data().live_in_sets().index_mut(block.rpo_number().to_int() as usize);
        // Phis, and values defined by a move at the start of the block, are covered
        // here, but don't come from a predecessor.
        if top.start().eq(cur_start) && !live_in.contains(top.vreg()) {
            return;
        }
        rt::dcheck!(live_in.contains(top.vreg()));
        let range = block.predecessors();
        for pred in rt::each(range.begin(), range.end()) {
            // Find ranges that may need to be connected.
            let pred_block = self.code().instruction_block_at_mut(*pred);
            let pred_end = LifetimePosition::instruction_from_instruction_index(pred_block.last_instruction_index());
            // We don't need to perform the O(log n) search if we already know it
            // will be the same range.
            if cur_range.can_cover(pred_end) {
                continue;
            }
            let pred_range = top.get_child_covers(pred_end);
            // This search should always succeed because the `vreg` associated to
            // this `live_range` must be live out in all predecessor blocks.
            rt::dcheck!(!pred_range.is_null());
            // Since the `cur_range` did not cover `pred_end` earlier, the found
            // `pred_range` must be different.
            rt::dcheck!(cur_range != pred_range);
            let pred_op = pred_range.get_assigned_operand();
            let cur_op = cur_range.get_assigned_operand();
            if pred_op.equals(cur_op.p()) {
                continue;
            }
            if !pred_op.is_any_register() && cur_op.is_any_register() {
                // We're doing a reload.
                // We don't need to, if:
                // 1) there's no register use in this block, and
                // 2) the range ends before the block does, and
                // 3) we don't have a successor, or the successor is spilled.
                let block_start = LifetimePosition::gap_from_instruction_index(block.code_start());
                let block_end = LifetimePosition::gap_from_instruction_index(block.code_end());
                // Note that this is not the successor if we have control flow!
                // However, in the following condition, we only refer to it if it
                // begins in the current block, in which case we can safely declare it
                // to be the successor.
                let successor = cur_range.next();
                if cur_range.end().lt(block_end) && (successor.is_null() || successor.spilled()) {
                    // verify point 1: no register use. We can go to the end of the
                    // range, since it's all within the block.

                    let mut uses_reg = false;
                    let mut use_pos_it = cur_range.next_use_position(block_start);
                    while use_pos_it != cur_range.positions().end() {
                        if (*use_pos_it).operand().is_any_register() {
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
            self.resolve_control_flow_instruction_block(block, cur_op.p(), pred_block, pred_op.p());
        }
    }

    pub unsafe fn resolve_control_flow_instruction_block(
        &self,
        block: Ptr<InstructionBlock>,
        cur_op: Ptr<InstructionOperand>,
        pred: Ptr<InstructionBlock>,
        pred_op: Ptr<InstructionOperand>,
    ) {
        rt::dcheck!(!pred_op.equals(cur_op));
        let mut position = GapPosition::START;
        let gap_index: i32;
        if block.predecessor_count() == 1 {
            gap_index = block.first_instruction_index();
            position = GapPosition::START;
        } else {
            let last = self.code().instruction_at(pred.last_instruction_index());
            // The connecting move might invalidate uses of the destination operand in
            // the deoptimization call. See crbug.com/v8/12218. Omitting the move is
            // safe since the deopt call exits the current code.
            if last.is_deoptimize_call() {
                return;
            }
            // In every other case the last instruction should not participate in
            // register allocation, or it could interfere with the connecting move.
            rt::dcheck!(1 == pred.successor_count());
            rt::dcheck!(!self.code().instruction_at(pred.last_instruction_index()).has_reference_map());
            gap_index = pred.last_instruction_index();
            position = GapPosition::END;
        }
        self.data().add_gap_move(gap_index, position, pred_op, cur_op);
    }

    /// Phase 7: reconnect split ranges with moves, when the control flow
    /// between the ranges is trivial (no branches).
    pub unsafe fn connect_ranges(&self, local_zone: Ptr<Zone>) {
        rt::object!(delayed_insertion_map = DelayedInsertionMap::construct(local_zone));
        let live_ranges_size = self.data().live_ranges_mut().size();
        let range = self.data().live_ranges_mut();
        for top_range in rt::values(range.begin_mut(), range.end_mut()) {
            // TODO(neis): crbug.com/831822
            let _cmp = live_ranges_size == self.data().live_ranges_mut().size();
            rt::check!(_cmp, v8_fatal, c"live_ranges_size == data()->live_ranges().size()");
            rt::dcheck!(!top_range.is_null());
            let mut first_range = top_range.cast::<LiveRange>();
            let mut second_range = first_range.next();
            while !second_range.is_null() {
                'next: {
                    let pos = second_range.start();
                    // Add gap move if the two live ranges touch and there is no block
                    // boundary.
                    if second_range.spilled() {
                        break 'next;
                    }
                    if first_range.end().ne(pos) {
                        break 'next;
                    }
                    if self.data().is_block_boundary(pos)
                        && !self.can_eagerly_resolve_control_flow(get_instruction_block(self.code(), pos))
                    {
                        break 'next;
                    }
                    let prev_operand = first_range.get_assigned_operand();
                    let cur_operand = second_range.get_assigned_operand();
                    if prev_operand.equals(cur_operand.p()) {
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
                    let move_ =
                        self.code().instruction_at(gap_index).get_or_create_parallel_move(gap_pos, self.code_zone());
                    if !delay_insertion {
                        move_.add_move(prev_operand.p(), cur_operand.p());
                    } else {
                        MapInstructionOperand::insert_pair(
                            &*delayed_insertion_map,
                            Ptr::to(&mut make_pair::<
                                pair<Ptr<ParallelMove>, InstructionOperand>,
                                Ptr<InstructionOperand>,
                                _,
                                _,
                                pair<Ptr<ParallelMove>, InstructionOperand>,
                                InstructionOperand,
                            >(
                                make_pair::<
                                    Ptr<Ptr<ParallelMove>>,
                                    Ptr<InstructionOperand>,
                                    _,
                                    _,
                                    Ptr<ParallelMove>,
                                    InstructionOperand,
                                >(move_, prev_operand),
                                cur_operand,
                            )),
                        );
                    }
                }
                first_range = second_range;
                second_range = second_range.next();
            }
        }
        if MapInstructionOperand::empty(&*delayed_insertion_map) {
            return;
        }
        // Insert all the moves which should occur after the stored move.
        let to_insert = ZoneVector::<Ptr<MoveOperands>>::new(local_zone);
        let mut to_eliminate = ZoneVector::<Ptr<MoveOperands>>::new(local_zone);
        to_insert.reserve(4);
        to_eliminate.reserve(4);
        let mut moves = MapInstructionOperand::begin_mut(&*delayed_insertion_map).first.first;
        let it = MapInstructionOperand::begin_mut(&*delayed_insertion_map);
        loop {
            let done = map::eq(it, MapInstructionOperand::end_mut(&*delayed_insertion_map));
            if done || it.first.first != moves {
                // Commit the MoveOperands for current ParallelMove.
                for move_ in rt::values(to_eliminate.begin_mut(), to_eliminate.end_mut()) {
                    move_.eliminate();
                }
                for move_ in rt::values(to_insert.begin_mut(), to_insert.end_mut()) {
                    moves.push_back_copy(move_.p());
                }
                if done {
                    break;
                }
                // Reset state.
                to_eliminate.clear();
                to_insert.clear();
                moves = it.first.first;
            }
            // Gather all MoveOperands for a single ParallelMove.
            let move_ = self.code_zone().make(MoveOperands::new(it.first.second, it.second));
            moves.prepare_insert_after(move_, to_eliminate.p());
            to_insert.push_back_copy(move_.p());
            it.inc();
        }
    }
}
